//! Extracted from src/engines/ga.rs in phase 69-04 — Per-generation loop body (parent_crossover, extract_elite, reinsert_elite).

use super::*;
use crate::operations::DifferentialParams;
use rand::rngs::SmallRng;

/// AOS and fitness parameters bundled for `parent_crossover` (D-07).
///
/// Groups the Adaptive Operator Selection state, operator portfolios,
/// fitness-context values, and per-offspring age assignment — the args that
/// do not belong to the core population/configuration inputs — so the
/// function signature stays below Clippy's `too_many_arguments` limit (7).
pub(crate) struct ParentCrossoverParams<'a, U: LinearChromosome> {
    /// Age assigned to each produced offspring.
    pub(crate) age: usize,
    /// Population-level maximum fitness (used by AGA crossover probability).
    pub(crate) f_max: f64,
    /// Population-level average fitness (used by AGA probability formulas).
    pub(crate) f_avg: f64,
    /// Dynamic mutation probability override (None → use configured static probability).
    pub(crate) dynamic_mutation_prob: Option<f64>,
    /// Current generation index (used by AOS selection strategy).
    pub(crate) generation: usize,
    /// Current best fitness across the population (used by AOS reward).
    pub(crate) best_fitness: f64,
    /// Whether the problem is a maximization problem (for AOS reward sign).
    pub(crate) is_maximization: bool,
    /// Per-chromosome fitness function (None in batch mode).
    pub(crate) fitness_fn: Option<Arc<FitnessFn<U::Gene>>>,
    /// Optional AOS crossover portfolio.
    pub(crate) crossover_portfolio: Option<&'a Vec<Crossover>>,
    /// Optional AOS mutation portfolio.
    pub(crate) mutation_portfolio: Option<&'a Vec<Mutation>>,
    /// Optional shared AOS crossover state.
    pub(crate) aos_crossover_state: Option<&'a Mutex<AosState>>,
    /// Optional shared AOS mutation state.
    pub(crate) aos_mutation_state: Option<&'a Mutex<AosState>>,
}

/// What the preparation step of one couple decided: its own RNG (already used for the
/// crossover roll and the first mutation roll) and the AOS operators it chose (D-08).
struct PairPlan {
    rng: SmallRng,
    crossover: Option<(usize, Crossover)>,
    mutation: Option<(usize, Mutation)>,
    mutation_probability: f64,
    effective_mutation_prob: f64,
}

/// The state of a couple when its parallel item starts.
enum Prepared {
    /// Without AOS: the item prepares the couple itself.
    Pending,
    /// The crossover roll failed in the AOS pre-pass: no offspring, no AOS pull, no reward.
    Skip,
    /// Prepared in the AOS pre-pass.
    Ready(PairPlan),
}

/// The offspring of one couple and its AOS rewards, returned by value so the caller can
/// record them in couple order.
struct PairOutput<U> {
    children: Vec<U>,
    crossover_reward: Option<(usize, f64)>,
    mutation_reward: Option<(usize, f64)>,
}

impl<U> PairOutput<U> {
    fn empty() -> Self {
        Self {
            children: Vec::new(),
            crossover_reward: None,
            mutation_reward: None,
        }
    }
}

/// Validates a selection group (T-54-01: at least 2 parents, all indices in range) and
/// returns the first two parent indices with their chromosomes.
fn locate_parents<'a, U>(
    group: &[usize],
    chromosomes: &'a [U],
) -> Result<(usize, usize, &'a U, &'a U), GaError> {
    if group.len() < 2 {
        return Err(GaError::SelectionError(format!(
            "Selection group has fewer than 2 parents (got {})",
            group.len()
        )));
    }
    let key = group[0];
    let value = group[1];
    let get = |idx: usize| {
        chromosomes.get(idx).ok_or_else(|| {
            GaError::SelectionError(format!(
                "Selection returned out-of-bounds index {} (population size {})",
                idx,
                chromosomes.len()
            ))
        })
    };
    Ok((key, value, get(key)?, get(value)?))
}

/// Performs parent crossover using the configured crossover and mutation strategies.
///
/// Behavior:
/// - Clears `out` at entry and pushes (crossed_pairs * 2) offspring into it on success.
/// - Splits work among threads considering available parent pairs.
/// - Computes adaptive probabilities when enabled; otherwise uses static ones.
/// - Produces children, mutates them, computes their fitness, and writes them into `out`.
/// - Pairs where the crossover-probability roll fails produce no offspring (D-04/D-05).
pub(crate) fn parent_crossover<U>(
    parents: &[Vec<usize>],
    chromosomes: &[U],
    configuration: &GaConfiguration,
    params: ParentCrossoverParams<'_, U>,
    out: &mut Vec<U>,
) -> Result<(), GaError>
where
    U: LinearChromosome
        + Send
        + Sync
        + 'static
        + Clone
        + mutation::ValueMutable
        + crate::traits::RealValuedMutation,
{
    out.clear();
    // Destructure the population-level and AOS params bundle (D-07)
    let ParentCrossoverParams {
        age,
        f_max,
        f_avg,
        dynamic_mutation_prob,
        generation,
        best_fitness,
        is_maximization,
        fitness_fn,
        crossover_portfolio,
        mutation_portfolio,
        aos_crossover_state,
        aos_mutation_state,
    } = params;

    /*
        Gets the static crossover probability config and the static mutation probability config
        This way we avoid of passing by these conditions at each thread if it's not necessary
    */
    let crossover_probability_config =
        if let Some(p) = configuration.crossover_configuration.probability_max {
            if !configuration.adaptive_ga {
                Some(p)
            } else {
                None
            }
        } else {
            Some(1.0)
        };

    let mutation_probability_config = if let Some(dp) = dynamic_mutation_prob {
        // Dynamic mutation overrides static probability
        Some(dp)
    } else if let Some(p) = configuration.mutation_configuration.probability_max {
        if !configuration.adaptive_ga {
            Some(p)
        } else {
            None
        }
    } else {
        Some(1.0)
    };

    // Preparation step of one couple (D-08): validates the group, makes the crossover roll
    // and the first mutation roll, applies the crossover gate and, only when the gate passes,
    // selects the AOS operators. Returns `None` when the couple produces nothing.
    //
    // With AOS this runs sequentially in couple order, so the operator choice and the AOS
    // state it reads never depend on thread scheduling.
    let prepare_pair = |group: &Vec<usize>,
                        mut rng: SmallRng,
                        crossover_state: Option<&mut AosState>,
                        mutation_state: Option<&mut AosState>|
     -> Result<Option<PairPlan>, GaError> {
        let (_, _, parent_1, parent_2) = locate_parents(group, chromosomes)?;

        // Making the crossover of the parents when the random number is below or equal to the given probability
        let crossover_probability = rng.random_range(0.0..1.0);
        let effective_crossover_prob = if let Some(p) = crossover_probability_config {
            p
        } else {
            crossover::aga_probability(
                parent_1,
                parent_2,
                f_max,
                f_avg,
                configuration
                    .crossover_configuration
                    .probability_max
                    .unwrap_or(1.0),
                configuration
                    .crossover_configuration
                    .probability_min
                    .unwrap_or(0.0),
            )
        };

        // Making the mutation of each child when the random number is below or equal the given probability
        let mutation_probability = rng.random_range(0.0..1.0);
        let effective_mutation_prob = if let Some(p) = mutation_probability_config {
            p
        } else {
            mutation::aga_probability(
                parent_1,
                parent_2,
                f_avg,
                configuration
                    .mutation_configuration
                    .probability_max
                    .unwrap_or(1.0),
                configuration
                    .mutation_configuration
                    .probability_min
                    .unwrap_or(0.0),
            )
        };

        if crossover_probability > effective_crossover_prob {
            // Crossover probability roll failed — produce no offspring for this pair (D-04/D-05).
            // Total offspring this generation = (crossed_pairs * 2), not (all_pairs * 2).
            return Ok(None);
        }

        // Select operators via AOS if portfolios are configured (Phase 43).
        // AOS operator selection is intentionally placed AFTER the crossover probability
        // gate above. Before Phase 75, failed crossover pairs still produced parent clones
        // and reached the reward block, keeping pull counts and rewards in sync. Phase 75's
        // early return means skipped pairs never reach the reward block,
        // so selecting before the gate would inflate pull counts without any reward signal
        // — corrupting UCB1 exploration statistics over time (Phase 75 regression fix).
        let selected_crossover: Option<(usize, Crossover)> =
            if let (Some(portfolio), Some(state)) = (crossover_portfolio, crossover_state) {
                let op_idx = state.select_operator(&mut rng, generation);
                Some((op_idx, portfolio[op_idx]))
            } else {
                None
            };

        let selected_mutation: Option<(usize, Mutation)> =
            if let (Some(portfolio), Some(state)) = (mutation_portfolio, mutation_state) {
                let op_idx = state.select_operator(&mut rng, generation);
                Some((op_idx, portfolio[op_idx]))
            } else {
                None
            };

        Ok(Some(PairPlan {
            rng,
            crossover: selected_crossover,
            mutation: selected_mutation,
            mutation_probability,
            effective_mutation_prob,
        }))
    };

    // Finishing step of one couple: crossover, mutation with the second mutation roll from the
    // carried RNG, and fitness. The AOS rewards come back as values, not through shared state.
    let finish_pair = |group: &Vec<usize>, plan: PairPlan| -> Result<PairOutput<U>, GaError> {
        let PairPlan {
            mut rng,
            crossover: selected_crossover,
            mutation: selected_mutation,
            mutation_probability,
            effective_mutation_prob,
        } = plan;
        let (key, value, parent_1, parent_2) = locate_parents(group, chromosomes)?;

        // Determine the effective crossover method (AOS-selected or user-configured)
        let effective_method = selected_crossover
            .map(|(_, op)| op)
            .unwrap_or(configuration.crossover_configuration.method);

        // Dispatch crossover by group size: groups of 2 use the standard 2-parent path;
        // larger groups use the multi-parent dispatch (UNDX/SPX/PCX via group.len() > 2).
        let mut children = if group.len() > 2 {
            // Multi-parent crossover path: collect all parents from the group
            let mut parent_refs: Vec<&U> = Vec::with_capacity(group.len());
            for &idx in group.iter() {
                let p = chromosomes.get(idx).ok_or_else(|| {
                    GaError::SelectionError(format!(
                        "Selection returned out-of-bounds index {} (population size {})",
                        idx,
                        chromosomes.len()
                    ))
                })?;
                parent_refs.push(p);
            }
            let mut cx_config = configuration.crossover_configuration;
            cx_config.method = effective_method;
            // Returns 1 offspring per D-04 (single-offspring contract)
            crossover::factory_multi_parent_dispatch(&parent_refs, cx_config)?
        } else {
            // Standard 2-parent crossover path — all variants with group.len() == 2
            let mut cx_config = configuration.crossover_configuration;
            cx_config.method = effective_method;
            crossover::factory(parent_1, parent_2, cx_config)?
        };

        // factory_multi_parent_dispatch returns 1 child; factory returns 2.
        // For the 1-child path, child_1 gets the actual offspring; child_2 falls back to
        // parent_2.clone() (D-06). For the 2-child path, both pops succeed.
        let mut child_1 = children
            .pop()
            .ok_or_else(|| GaError::CrossoverError("Crossover returned no children".to_string()))?;
        let mut child_2 = children.pop().unwrap_or_else(|| parent_2.clone());

        // Determine mutation method: AOS-selected or configured single operator
        let selected_mutation_idx = selected_mutation.as_ref().map(|(idx, _)| *idx);
        let mutation_method = selected_mutation
            .map(|(_, op)| op)
            .unwrap_or(configuration.mutation_configuration.method);

        if mutation_probability <= effective_mutation_prob {
            match &mutation_method {
                Mutation::Differential(DifferentialParams { f }) => {
                    let f_val = f.unwrap_or(0.5);
                    crate::operations::mutation::differential::differential_mutation(
                        &mut child_1,
                        chromosomes,
                        key,
                        f_val,
                    )?;
                }
                Mutation::Insertion | Mutation::Deletion => {
                    mutation::factory_with_chromosome_length(
                        mutation_method,
                        &mut child_1,
                        Some(configuration.limit_configuration.chromosome_length),
                    )?;
                }
                _ => {
                    mutation_method.mutate(&mut child_1, &mutation_method)?;
                }
            }
        }

        let mutation_probability = rng.random_range(0.0..1.0);
        if mutation_probability <= effective_mutation_prob {
            match &mutation_method {
                Mutation::Differential(DifferentialParams { f }) => {
                    let f_val = f.unwrap_or(0.5);
                    crate::operations::mutation::differential::differential_mutation(
                        &mut child_2,
                        chromosomes,
                        value,
                        f_val,
                    )?;
                }
                Mutation::Insertion | Mutation::Deletion => {
                    mutation::factory_with_chromosome_length(
                        mutation_method,
                        &mut child_2,
                        Some(configuration.limit_configuration.chromosome_length),
                    )?;
                }
                _ => {
                    mutation_method.mutate(&mut child_2, &mutation_method)?;
                }
            }
        }

        // Inject fitness function into children built via U::new() (which start with the
        // default no-op fitness fn). Children from parent.clone() (the else branch above)
        // already carry the correct fitness fn from their parent.
        if let Some(ref ff) = fitness_fn {
            let ff1 = Arc::clone(ff);
            child_1.set_fitness_fn(move |genes| ff1(genes));
            let ff2 = Arc::clone(ff);
            child_2.set_fitness_fn(move |genes| ff2(genes));
        }

        // Calculate the fitness of both children and set their age
        child_1.calculate_fitness();
        child_2.calculate_fitness();

        child_1.set_age(age);
        child_2.set_age(age);

        // AOS rewards (Phase 43): compare parent vs child fitness. They are returned with the
        // couple and recorded in couple order by the caller (D-08).
        let reward_of = || {
            let (p, c) = if is_maximization {
                (child_1.fitness(), parent_1.fitness())
            } else {
                (parent_1.fitness(), child_1.fitness())
            };
            crate::aos::compute_normalized_reward(p, c, best_fitness)
        };
        let crossover_reward = selected_crossover.map(|(op_idx, _)| (op_idx, reward_of()));
        let mutation_reward = selected_mutation_idx.map(|op_idx| (op_idx, reward_of()));

        Ok(PairOutput {
            children: vec![child_1, child_2],
            crossover_reward,
            mutation_reward,
        })
    };

    // With AOS, every couple's operators are chosen here, sequentially in couple order, under
    // a fork of their own taken before the crossover fork (D-08). The state locks are held for
    // the whole pre-pass and released before the parallel loop. Rewards are only recorded after
    // the loop, so the strategy sees the rewards as of the start of the generation; its pull
    // counters advance in couple order.
    let aos_active = aos_crossover_state.is_some() || aos_mutation_state.is_some();
    let mut prepared: Vec<Prepared> = Vec::with_capacity(parents.len());
    if aos_active {
        let (plan_items, _plan_fork) = crate::rng::fork();
        let poisoned = || GaError::InternalError("AOS state mutex poisoned".to_string());
        let mut crossover_guard = match aos_crossover_state {
            Some(m) => Some(m.lock().map_err(|_| poisoned())?),
            None => None,
        };
        let mut mutation_guard = match aos_mutation_state {
            Some(m) => Some(m.lock().map_err(|_| poisoned())?),
            None => None,
        };
        for (p, group) in parents.iter().enumerate() {
            let _item = plan_items.enter(p);
            let plan = prepare_pair(
                group,
                crate::rng::make_rng(),
                crossover_guard.as_deref_mut(),
                mutation_guard.as_deref_mut(),
            )?;
            prepared.push(match plan {
                Some(plan) => Prepared::Ready(plan),
                None => Prepared::Skip,
            });
        }
    } else {
        prepared.extend((0..parents.len()).map(|_| Prepared::Pending));
    }

    // One stream per couple, keyed by its position in `parents`, so the draws of a couple do
    // not depend on which thread processes it. Outside a seeded run this is a no-op.
    // Without AOS the couple's own RNG is draw 0 of its item stream; with AOS it was drawn in
    // the pre-pass above and the operators draw from this stream from draw 0.
    let (items, _fork) = crate::rng::fork();

    let run_item =
        |p: usize, group: &Vec<usize>, prepared: Prepared| -> Result<PairOutput<U>, GaError> {
            let _item = items.enter(p);
            let plan = match prepared {
                Prepared::Ready(plan) => plan,
                Prepared::Skip => return Ok(PairOutput::empty()),
                Prepared::Pending => match prepare_pair(group, crate::rng::make_rng(), None, None)?
                {
                    Some(plan) => plan,
                    None => return Ok(PairOutput::empty()),
                },
            };
            finish_pair(group, plan)
        };

    // Use rayon to process parent pairs in parallel (sequential fallback on wasm32 or parallel=off)
    #[cfg(all(not(target_arch = "wasm32"), feature = "parallel"))]
    let results: Vec<Result<PairOutput<U>, GaError>> = parents
        .par_iter()
        .zip(prepared)
        .enumerate()
        .map(|(p, (group, prepared))| run_item(p, group, prepared))
        .collect();
    #[cfg(any(target_arch = "wasm32", not(feature = "parallel")))]
    let results: Vec<Result<PairOutput<U>, GaError>> = parents
        .iter()
        .zip(prepared)
        .enumerate()
        .map(|(p, (group, prepared))| run_item(p, group, prepared))
        .collect();

    // Check for any errors, extend the output buffer and collect the AOS rewards, all in
    // couple order (D-08, D-09).
    let mut crossover_rewards: Vec<(usize, f64)> = Vec::new();
    let mut mutation_rewards: Vec<(usize, f64)> = Vec::new();
    for result in results {
        let output = result?;
        out.extend(output.children);
        crossover_rewards.extend(output.crossover_reward);
        mutation_rewards.extend(output.mutation_reward);
    }

    // Apply AOS reward updates after collecting all rewards (Phase 43)
    if !crossover_rewards.is_empty() {
        if let Some(aos_state) = aos_crossover_state {
            let mut state = aos_state
                .lock()
                .map_err(|_| GaError::InternalError("AOS state mutex poisoned".to_string()))?;
            state.record_rewards(&crossover_rewards);
            state.update();
        }
    }
    if !mutation_rewards.is_empty() {
        if let Some(aos_state) = aos_mutation_state {
            let mut state = aos_state
                .lock()
                .map_err(|_| GaError::InternalError("AOS state mutex poisoned".to_string()))?;
            state.record_rewards(&mutation_rewards);
            state.update();
        }
    }

    Ok(())
}

/// Returns the indices of the top `count` individuals from the population by fitness.
///
/// Returns a `Vec<usize>` of indices into `chromosomes` identifying the elite individuals.
/// No chromosome clone is performed — the caller is responsible for cloning from the
/// same (pre-survivor-selection) population snapshot before any reordering occurs.
pub(crate) fn extract_elite<U: LinearChromosome>(
    chromosomes: &[U],
    count: usize,
    problem_solving: ProblemSolving,
) -> Vec<usize> {
    if count == 0 || chromosomes.is_empty() {
        return Vec::new();
    }
    let k = count.min(chromosomes.len());

    // Build index array and partially sort so the best `k` are at the front.
    let mut indices: Vec<usize> = (0..chromosomes.len()).collect();
    let cmp_fn = |a: &usize, b: &usize| {
        let cmp = chromosomes[*a]
            .fitness()
            .partial_cmp(&chromosomes[*b].fitness())
            .unwrap_or(std::cmp::Ordering::Equal);
        match problem_solving {
            ProblemSolving::Maximization => cmp.reverse(),
            _ => cmp,
        }
    };
    indices.select_nth_unstable_by(k - 1, cmp_fn);
    // The first `k` elements are the best (unordered among themselves).
    indices.truncate(k);

    indices
}

/// Reinserts elite individuals into the population, replacing the worst if already at capacity.
pub(crate) fn reinsert_elite<U: LinearChromosome>(
    chromosomes: &mut [U],
    elite: Vec<U>,
    problem_solving: ProblemSolving,
) {
    let k = elite.len().min(chromosomes.len());
    if k == 0 {
        return;
    }

    // Partition so the k worst chromosomes end up at indices 0..k (O(n) instead of O(n log n)).
    // The comparator puts the worst individuals first:
    //   - Maximization: natural order (lower fitness first) = worst first
    //   - Minimization/FixedFitness: reversed order (higher fitness first) = worst first
    chromosomes.select_nth_unstable_by(k - 1, |a, b| {
        let cmp = a
            .fitness()
            .partial_cmp(&b.fitness())
            .unwrap_or(std::cmp::Ordering::Equal);
        match problem_solving {
            ProblemSolving::Maximization => cmp,
            _ => cmp.reverse(),
        }
    });

    // Overwrite the k worst slots with the elite individuals.
    for (i, elite_individual) in elite.into_iter().take(k).enumerate() {
        chromosomes[i] = elite_individual;
    }
}
