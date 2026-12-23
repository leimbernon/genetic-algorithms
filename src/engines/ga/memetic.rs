//! Extracted from src/engines/ga/mod.rs in phase 87-01 — memetic (local search) step shared by both run loops.

use super::*;
use crate::operations::LocalSearchContext;
use crate::stats::LocalSearchStats;
use crate::traits::ChromosomeLocalSearch;
use std::sync::atomic::{AtomicU64, Ordering};
#[cfg(not(target_arch = "wasm32"))]
use std::time::{Duration, Instant};

/// Per-step values the engine hands to every candidate.
#[derive(Clone, Copy)]
struct StepContext {
    rng_seed: Option<u64>,
    generation: usize,
    problem_solving: ProblemSolving,
    /// Wall-clock limit of the run; no operator call starts once it has passed.
    deadline: Option<Instant>,
    /// Constraint penalties are active for this step.
    penalised: bool,
}

/// Turns the run's `max_duration_secs` into the instant after which no local
/// search call may start.
///
/// Negative, NaN, infinite and overflowing limits give `None`: the engine's own
/// time-limit check still ends the run, so there is just no early cut-off inside
/// the step. A limit of `0.0` gives `start` itself.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn search_deadline(start: Instant, max_duration_secs: Option<f64>) -> Option<Instant> {
    let limit = Duration::try_from_secs_f64(max_duration_secs?).ok()?;
    start.checked_add(limit)
}

/// Picks the offspring indices that receive local search this generation.
///
/// Returns an empty vector when `EveryNGenerations` skips `generation`. The
/// `Probabilistic` strategy draws once from the global RNG, in index order, so
/// seeded runs keep their draw sequence.
fn select_candidates<U>(
    offspring: &[U],
    strategy: LocalSearchApplicationStrategy,
    generation: usize,
    problem_solving: ProblemSolving,
) -> Vec<usize>
where
    U: LinearChromosome,
{
    match strategy {
        LocalSearchApplicationStrategy::AllOffspring => (0..offspring.len()).collect(),
        LocalSearchApplicationStrategy::BestN { n } => {
            let mut indices: Vec<usize> = (0..offspring.len()).collect();
            let k = n.min(indices.len());
            if k > 0 {
                indices.select_nth_unstable_by(k.saturating_sub(1), |&a, &b| {
                    let (fa, fb) = (offspring[a].fitness(), offspring[b].fitness());
                    match problem_solving {
                        ProblemSolving::Minimization | ProblemSolving::FixedFitness => {
                            fa.partial_cmp(&fb).unwrap_or(std::cmp::Ordering::Equal)
                        }
                        ProblemSolving::Maximization => {
                            fb.partial_cmp(&fa).unwrap_or(std::cmp::Ordering::Equal)
                        }
                    }
                });
            }
            indices.truncate(k);
            indices
        }
        LocalSearchApplicationStrategy::Probabilistic { probability } => {
            let mut rng = crate::rng::make_rng();
            (0..offspring.len())
                .filter(|_| rng.random::<f64>() < probability)
                .collect()
        }
        LocalSearchApplicationStrategy::EveryNGenerations { interval } => {
            if interval == 0 || (generation + 1).is_multiple_of(interval) {
                (0..offspring.len()).collect()
            } else {
                Vec::new()
            }
        }
    }
}

/// Compares two fitness values: equal within 1e-9 relative (absolute floor 1e-9),
/// and two NaNs count as equal. Infinities are equal only to themselves.
fn same_fitness(a: f64, b: f64) -> bool {
    if a.is_nan() && b.is_nan() {
        return true;
    }
    if a == b {
        return true;
    }
    if !a.is_finite() || !b.is_finite() {
        return false;
    }
    (a - b).abs() <= 1e-9 * 1.0_f64.max(a.abs()).max(b.abs())
}

/// Returns `true` when the fitness stored in `refined` belongs to its DNA.
///
/// An operator that left the individual exactly as it was is exempt: its
/// fitness and DNA equal the original's, so the stored value is the engine's
/// own and cannot be stale. That matters for chromosomes that compute their own
/// fitness and ignore the fitness function. Only called from `debug_assert!`,
/// so release builds never evaluate it.
fn fitness_is_current<U>(
    original: &U,
    refined: &U,
    fitness_fn: &(dyn Fn(&[U::Gene]) -> f64 + Sync),
) -> bool
where
    U: LinearChromosome,
    U::Gene: Debug,
{
    let stored = refined.fitness();
    if same_fitness(stored, fitness_fn(refined.dna())) {
        return true;
    }
    original.fitness().to_bits() == stored.to_bits()
        && crate::fitness::cache::hash_dna(original.dna())
            == crate::fitness::cache::hash_dna(refined.dna())
}

/// Refines the `candidates` of `offspring` with `operator`.
///
/// Every candidate is refined on its own clone, with its own RNG stream keyed
/// by seed, generation and offspring index, so the result does not depend on
/// the thread count. Nothing is written back until all candidates have
/// finished: if any of them fails, the error of the smallest offspring index
/// is returned and `offspring` is left unmodified.
///
/// An operator result is first checked for a stale fitness (debug builds only),
/// then reverted when its fitness is not finite or strictly worse than the
/// original's; a reverted candidate keeps its DNA and fitness. Only then does
/// Lamarckian mode store the refined clone and Baldwinian mode copy just its
/// fitness onto the original. (With an active Adaptive penalty
/// `local_search_step` does the Baldwinian write-back itself, D-12.)
///
/// Returns aggregated `LocalSearchStats` with applied, improved, improvements,
/// best_delta, evaluations, delta_evaluations, and elapsed time. `improved`
/// counts only candidates whose fitness strictly improved; an equal-fitness
/// candidate is kept but not counted. `elapsed` is 0.0 on `wasm32`.
fn refine_offspring<U>(
    offspring: &mut [U],
    candidates: &[usize],
    mode: LocalSearchMode,
    operator: &dyn ChromosomeLocalSearch<U>,
    fitness_fn: &(dyn Fn(&[U::Gene]) -> f64 + Sync),
    step: StepContext,
) -> Result<LocalSearchStats, GaError>
where
    U: LinearChromosome,
    U::Gene: Debug,
{
    let source: &[U] = offspring;
    #[cfg(not(target_arch = "wasm32"))]
    let start = Instant::now();

    // One item stream per candidate, keyed by its offspring index. It covers the draws that
    // reach `make_rng()` from inside the operator, the fitness function and the delta hook.
    // `ctx.rng` keeps its own v3.1.0 key below.
    let (items, _fork) = crate::rng::fork();

    let refine = |idx: usize| -> (usize, Result<Option<U>, GaError>, u64, u64, u64, f64, bool) {
        let _item = items.enter(idx);
        let original = &source[idx];
        let mut individual = original.clone();
        let mut rng =
            crate::rng::make_rng_stream(step.rng_seed, step.generation as u64, idx as u64);
        let mut ctx = LocalSearchContext::new(
            &mut rng,
            step.generation,
            step.deadline,
            step.problem_solving,
        )
        .with_penalties_active(step.penalised);
        if ctx.expired() {
            // operator not called — mark applied=false
            return (idx, Ok(None), 0, 0, 0, 0.0, false);
        }

        // Thread-local evaluation counter using AtomicU64 (Sync-compatible, thread-local so no contention)
        let evaluations = AtomicU64::new(0);
        let counting_fn = |dna: &[U::Gene]| {
            evaluations.fetch_add(1, Ordering::Relaxed);
            fitness_fn(dna)
        };

        let original_fitness = original.fitness();
        let operator_result = operator.improve(&mut individual, &counting_fn, &mut ctx);
        let delta_evaluations = ctx.delta_evaluations();
        let operator_improvements = operator_result.as_ref().copied().unwrap_or(0) as u64;
        let outcome = operator_result.map(|_| {
            debug_assert!(
                fitness_is_current(original, &individual, fitness_fn),
                "local search operator returned Ok but the stored fitness does not match its DNA; call set_fitness after changing genes (a non-deterministic fitness function also triggers this)"
            );
            let reverted = !individual.fitness().is_finite()
                || ctx.is_better(original_fitness, individual.fitness());
            if reverted {
                None
            } else {
                Some(individual)
            }
        });

        // Compute best_delta for this candidate (if improved)
        let mut best_delta = 0.0f64;
        if let Ok(Some(ref refined)) = outcome {
            let delta = match step.problem_solving {
                ProblemSolving::Minimization | ProblemSolving::FixedFitness => {
                    original_fitness - refined.fitness() // positive = improvement
                }
                ProblemSolving::Maximization => {
                    refined.fitness() - original_fitness // positive = improvement
                }
            };
            if delta.is_finite() && delta > best_delta {
                best_delta = delta;
            }
        }

        // Use operator's reported improvements count (may be > 1 for multi-step operators)
        let candidate_improvements = if outcome.as_ref().ok().and_then(|o| o.as_ref()).is_some() {
            operator_improvements
        } else {
            0
        };
        (
            idx,
            outcome,
            evaluations.load(Ordering::Relaxed),
            delta_evaluations,
            candidate_improvements,
            best_delta,
            true, // operator was actually called
        )
    };

    // Type alias to reduce complexity
    type RefineResult<U> = (usize, Result<Option<U>, GaError>, u64, u64, u64, f64, bool);

    #[cfg(all(not(target_arch = "wasm32"), feature = "parallel"))]
    let results: Vec<RefineResult<U>> = candidates.par_iter().map(|&idx| refine(idx)).collect();
    #[cfg(any(target_arch = "wasm32", not(feature = "parallel")))]
    let results: Vec<RefineResult<U>> = candidates.iter().map(|&idx| refine(idx)).collect();

    // Sequential reduce — deterministic aggregation
    let mut total_evaluations = 0u64;
    let mut total_delta_evaluations = 0u64;
    let mut total_improvements = 0u64;
    let mut total_improved = 0u64;
    let mut total_applied = 0u64;
    let mut best_delta = 0.0f64;
    let mut first_error: Option<(usize, GaError)> = None;
    let mut refined: Vec<(usize, U)> = Vec::with_capacity(results.len());

    for (idx, outcome, evals, delta_evals, imps, delta, applied) in results {
        total_evaluations += evals;
        total_delta_evaluations = total_delta_evaluations.saturating_add(delta_evals);
        total_improvements += imps;
        if applied {
            total_applied += 1;
        }
        if delta > best_delta {
            best_delta = delta;
        }

        match outcome {
            Ok(Some(individual)) => {
                // Strict improvements only: an equal-fitness candidate is kept
                // but its per-candidate delta is 0.0.
                if delta > 0.0 {
                    total_improved += 1;
                }
                refined.push((idx, individual));
            }
            Ok(None) => {}
            Err(error) => {
                let earlier = match first_error {
                    Some((first, _)) => idx < first,
                    None => true,
                };
                if earlier {
                    first_error = Some((idx, error));
                }
            }
        }
    }

    if let Some((_, error)) = first_error {
        return Err(error);
    }

    for (idx, individual) in refined {
        match mode {
            LocalSearchMode::Lamarckian => offspring[idx] = individual,
            LocalSearchMode::Baldwinian => {
                offspring[idx].set_fitness(individual.fitness());
            }
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    let elapsed = start.elapsed().as_secs_f64() * 1000.0;
    #[cfg(target_arch = "wasm32")]
    let elapsed = 0.0f64;

    Ok(LocalSearchStats {
        applied: total_applied,
        improved: total_improved,
        improvements: total_improvements,
        best_delta,
        evaluations: total_evaluations,
        delta_evaluations: total_delta_evaluations,
        elapsed,
    })
}

impl<U> Ga<U>
where
    U: LinearChromosome,
    U::Gene: Debug,
{
    /// Runs the local search step for one generation on the offspring buffer.
    ///
    /// No-op without a `LocalSearchConfiguration` or without offspring.
    ///
    /// `age` is the loop counter the offspring penalty block uses, so the
    /// operator's fitness function penalises exactly as the engine did.
    ///
    /// `deadline` is the instant after which no operator call starts; candidates
    /// not yet processed then stay as they were.
    ///
    /// In Baldwinian mode with an active Adaptive penalty the individuals learn the
    /// refined raw objective and keep their own penalty (D-12); the statistics
    /// still describe what the operator achieved on the penalised fitness.
    ///
    /// Returns `LocalSearchStats` with aggregated metrics, or a zeroed struct
    /// when local search is disabled or no candidates were selected.
    pub(crate) fn local_search_step(
        &self,
        offspring: &mut [U],
        generation: usize,
        age: usize,
        deadline: Option<Instant>,
    ) -> Result<LocalSearchStats, GaError> {
        let Some(ls_config) = self.configuration.local_search_configuration.as_ref() else {
            return Ok(LocalSearchStats::default());
        };
        if offspring.is_empty() {
            return Ok(LocalSearchStats::default());
        }
        let operator = match self.local_search_operator.as_deref() {
            Some(custom) => custom,
            None => ls_config.built_in_operator(),
        };
        let problem_solving = self.configuration.limit_configuration.problem_solving;
        let candidates = {
            let _g = self.rng_streams().stage(generation, Stage::LsPick);
            select_candidates(
                offspring,
                ls_config.application_strategy,
                generation,
                problem_solving,
            )
        };
        // If no candidates selected (e.g., EveryNGenerations off-cycle), return zeroed stats.
        if candidates.is_empty() {
            return Ok(LocalSearchStats::default());
        }
        // The operator gets the uncached function: a cache would serialise the
        // operators on its mutex.
        let raw_fitness_fn = self
            .raw_fitness_fn
            .as_ref()
            .or(self.fitness_fn.as_ref())
            .ok_or_else(|| {
                GaError::ConfigurationError(
                    "Local search requires a fitness function (with_fitness_fn)".to_string(),
                )
            })?;
        let penalised = match self.constraint_fns.as_ref() {
            Some(constraint_fns) if self.penalty_strategy != PenaltyStrategy::None => {
                Some((constraint_fns, &self.penalty_strategy))
            }
            _ => None,
        };
        let step = StepContext {
            rng_seed: self.configuration.rng_seed,
            generation,
            problem_solving,
            deadline,
            penalised: penalised.is_some(),
        };
        let _g = self.rng_streams().stage(generation, Stage::LocalSearch);
        match penalised {
            Some((constraint_fns, strategy)) => {
                let coefficient = self.penalty_coefficient;
                let penalised_fn = |dna: &[U::Gene]| -> f64 {
                    let total_violation: f64 = constraint_fns.iter().map(|f| f(dna)).sum();
                    crate::constraints::penalize(
                        raw_fitness_fn(dna),
                        total_violation,
                        strategy,
                        age,
                        coefficient,
                        problem_solving,
                    )
                };
                if self.learns_raw_objective() {
                    // Refine a copy, so that the refined DNA is still there to take its
                    // penalty off again (D-12).
                    let mut refined = offspring.to_vec();
                    let stats = refine_offspring(
                        &mut refined,
                        &candidates,
                        LocalSearchMode::Lamarckian,
                        operator,
                        &penalised_fn,
                        step,
                    )?;
                    for idx in candidates {
                        self.learn_from(&mut offspring[idx], &refined[idx]);
                    }
                    return Ok(stats);
                }
                refine_offspring(
                    offspring,
                    &candidates,
                    ls_config.mode,
                    operator,
                    &penalised_fn,
                    step,
                )
            }
            None => refine_offspring(
                offspring,
                &candidates,
                ls_config.mode,
                operator,
                raw_fitness_fn.as_ref(),
                step,
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chromosomes::Range as RangeChromosome;
    use crate::genotypes::Range as RangeGene;
    use crate::traits::ChromosomeT;
    use std::borrow::Cow;

    type Chrom = RangeChromosome<f64>;
    type Gene = RangeGene<f64>;

    fn sphere(dna: &[Gene]) -> f64 {
        dna.iter().map(|g| g.value * g.value).sum()
    }

    fn chromosome(values: &[f64]) -> Chrom {
        let dna: Vec<Gene> = values
            .iter()
            .enumerate()
            .map(|(i, v)| RangeGene::new(i as i32, vec![(-10.0, 10.0)], *v))
            .collect();
        let mut c = Chrom::new();
        c.set_dna(Cow::Owned(dna));
        c.set_fitness(sphere(c.dna()));
        c.set_age(3);
        c.strategy_params = vec![0.5; values.len()];
        c
    }

    fn step(generation: usize) -> StepContext {
        StepContext {
            rng_seed: Some(7),
            generation,
            problem_solving: ProblemSolving::Minimization,
            deadline: None,
            penalised: false,
        }
    }

    /// Bits of every gene value and the fitness, so equality means bit-identical.
    fn bits(c: &Chrom) -> Vec<u64> {
        let mut out: Vec<u64> = c.dna().iter().map(|g| g.value.to_bits()).collect();
        out.push(c.fitness().to_bits());
        out
    }

    /// Halves every gene and also edits age and strategy parameters, so a test can
    /// see what a Baldwinian merge leaves behind.
    struct Halve;

    impl ChromosomeLocalSearch<Chrom> for Halve {
        fn improve(
            &self,
            individual: &mut Chrom,
            fitness_fn: &(dyn Fn(&[Gene]) -> f64 + Sync),
            _ctx: &mut LocalSearchContext<'_>,
        ) -> Result<usize, GaError> {
            for gene in individual.dna_mut() {
                gene.value *= 0.5;
            }
            individual.set_age(99);
            let n = individual.dna().len();
            individual.strategy_params = vec![9.0; n];
            individual.set_fitness(fitness_fn(individual.dna()));
            Ok(1)
        }
    }

    /// Fails when the first gene is 2.0 or 5.0, and halves everything else.
    struct FailOnMarked;

    impl ChromosomeLocalSearch<Chrom> for FailOnMarked {
        fn improve(
            &self,
            individual: &mut Chrom,
            fitness_fn: &(dyn Fn(&[Gene]) -> f64 + Sync),
            ctx: &mut LocalSearchContext<'_>,
        ) -> Result<usize, GaError> {
            let marker = individual.dna()[0].value;
            if marker == 2.0 || marker == 5.0 {
                return Err(GaError::LocalSearchError(format!("offspring {marker}")));
            }
            Halve.improve(individual, fitness_fn, ctx)
        }
    }

    /// D-12 changes the stored fitness only: the statistics compare the operator's
    /// result with the penalised fitness, exactly as for a Static penalty.
    #[test]
    fn step_adaptive_baldwinian_keeps_the_statistics() {
        let run = |strategy: PenaltyStrategy| {
            let mut ga: Ga<Chrom> = Ga::new()
                .with_fitness_fn(sphere)
                .with_problem_solving(ProblemSolving::Minimization)
                .with_constraint_fns(vec![|dna: &[Gene]| dna[0].value])
                .with_penalty_strategy(strategy)
                .with_local_search_configuration(crate::configuration::LocalSearchConfiguration {
                    mode: LocalSearchMode::Baldwinian,
                    ..Default::default()
                })
                .with_local_search_operator(Arc::new(Halve));
            ga.penalty_coefficient = 2.0;
            let mut offspring = vec![chromosome(&[2.0, 4.0]), chromosome(&[1.0, 1.0])];
            ga.penalise(&mut offspring, 1);
            let mut stats = ga.local_search_step(&mut offspring, 0, 1, None).unwrap();
            stats.elapsed = 0.0;
            let fitness: Vec<f64> = offspring.iter().map(|c| c.fitness()).collect();
            (stats, fitness)
        };
        let (adaptive, learned) = run(PenaltyStrategy::Adaptive {
            initial_coefficient: 2.0,
            window_size: 5,
        });
        let (fixed, stored) = run(PenaltyStrategy::Static { coefficient: 2.0 });
        assert_eq!(adaptive, fixed);
        // 20 + 2 * 2 = 24 improves to 5 + 2 * 1 = 7.
        assert_eq!(adaptive.best_delta, 17.0);
        assert_eq!(stored, vec![7.0, 1.5]);
        assert_eq!(learned, vec![9.0, 2.5]);
    }

    /// Several random moves drawn from the context stream.
    struct RandomNudge;

    impl ChromosomeLocalSearch<Chrom> for RandomNudge {
        fn improve(
            &self,
            individual: &mut Chrom,
            fitness_fn: &(dyn Fn(&[Gene]) -> f64 + Sync),
            ctx: &mut LocalSearchContext<'_>,
        ) -> Result<usize, GaError> {
            let mut improvements = 0;
            for _ in 0..6 {
                let j = ctx.rng.random_range(0..individual.dna().len());
                let delta = ctx.rng.random::<f64>() - 0.5;
                let before = individual.fitness();
                individual.dna_mut()[j].value += delta;
                let after = fitness_fn(individual.dna());
                if ctx.is_better(after, before) {
                    individual.set_fitness(after);
                    improvements += 1;
                } else {
                    individual.dna_mut()[j].value -= delta;
                }
            }
            Ok(improvements)
        }
    }

    #[test]
    fn step_lamarckian_keeps_dna_and_fitness() {
        let mut offspring = vec![chromosome(&[2.0, 4.0]), chromosome(&[1.0, 1.0])];
        let untouched = bits(&offspring[1]);

        refine_offspring(
            &mut offspring,
            &[0],
            LocalSearchMode::Lamarckian,
            &Halve,
            &sphere,
            step(0),
        )
        .unwrap();

        let genes: Vec<f64> = offspring[0].dna().iter().map(|g| g.value).collect();
        assert_eq!(genes, vec![1.0, 2.0]);
        assert_eq!(offspring[0].fitness(), 5.0);
        assert_eq!(bits(&offspring[1]), untouched);
    }

    #[test]
    fn step_baldwinian_keeps_original_dna() {
        let mut offspring = vec![chromosome(&[2.0, 4.0])];

        refine_offspring(
            &mut offspring,
            &[0],
            LocalSearchMode::Baldwinian,
            &Halve,
            &sphere,
            step(0),
        )
        .unwrap();

        let genes: Vec<f64> = offspring[0].dna().iter().map(|g| g.value).collect();
        assert_eq!(genes, vec![2.0, 4.0], "genes must stay as they were");
        assert_eq!(offspring[0].fitness(), 5.0, "fitness is the operator's");
        assert_eq!(offspring[0].age(), 3);
        assert_eq!(offspring[0].strategy_params, [0.5, 0.5]);
    }

    #[test]
    fn step_repeated_on_same_input_is_identical() {
        let make = || vec![chromosome(&[2.0, 4.0, 1.0]), chromosome(&[3.0, 3.0, 3.0])];
        let (mut first, mut second) = (make(), make());

        for offspring in [&mut first, &mut second] {
            refine_offspring(
                offspring,
                &[0, 1],
                LocalSearchMode::Lamarckian,
                &RandomNudge,
                &sphere,
                step(5),
            )
            .unwrap();
        }

        let first: Vec<Vec<u64>> = first.iter().map(bits).collect();
        let second: Vec<Vec<u64>> = second.iter().map(bits).collect();
        assert_eq!(first, second);
    }

    #[test]
    fn step_returns_first_error_by_index_and_merges_nothing() {
        // Offspring `i` has first gene `i`, so the operator fails at indices 2 and 5.
        let mut offspring: Vec<Chrom> = (0..8).map(|i| chromosome(&[i as f64, 1.0])).collect();
        let before: Vec<Vec<u64>> = offspring.iter().map(bits).collect();

        let result = refine_offspring(
            &mut offspring,
            &[5, 2, 7],
            LocalSearchMode::Lamarckian,
            &FailOnMarked,
            &sphere,
            step(0),
        );

        match result {
            Err(GaError::LocalSearchError(message)) => assert_eq!(message, "offspring 2"),
            other => panic!("expected the error of offspring 2, got {other:?}"),
        }
        let after: Vec<Vec<u64>> = offspring.iter().map(bits).collect();
        assert_eq!(
            after, before,
            "a failing step must not modify any offspring"
        );
    }

    fn with_fitness(values: &[f64]) -> Vec<Chrom> {
        values
            .iter()
            .map(|f| {
                let mut c = chromosome(&[0.0]);
                c.set_fitness(*f);
                c
            })
            .collect()
    }

    #[test]
    fn select_best_n_follows_direction() {
        let offspring = with_fitness(&[3.0, 1.0, 4.0, 0.0, 2.0]);
        let strategy = LocalSearchApplicationStrategy::BestN { n: 2 };

        let mut lowest = select_candidates(&offspring, strategy, 0, ProblemSolving::Minimization);
        lowest.sort();
        assert_eq!(lowest, vec![1, 3]);

        let mut highest = select_candidates(&offspring, strategy, 0, ProblemSolving::Maximization);
        highest.sort();
        assert_eq!(highest, vec![0, 2]);
    }

    #[test]
    fn select_every_n_and_probabilistic_bounds() {
        let offspring = with_fitness(&[1.0, 2.0, 3.0]);
        let every_3 = LocalSearchApplicationStrategy::EveryNGenerations { interval: 3 };
        let applied: Vec<usize> = (0..7)
            .filter(|&g| {
                !select_candidates(&offspring, every_3, g, ProblemSolving::Minimization).is_empty()
            })
            .collect();
        assert_eq!(applied, vec![2, 5]);

        let never = LocalSearchApplicationStrategy::Probabilistic { probability: 0.0 };
        assert!(select_candidates(&offspring, never, 0, ProblemSolving::Minimization).is_empty());
        let always = LocalSearchApplicationStrategy::Probabilistic { probability: 1.0 };
        assert_eq!(
            select_candidates(&offspring, always, 0, ProblemSolving::Minimization),
            vec![0, 1, 2]
        );
    }

    fn step_for(problem_solving: ProblemSolving) -> StepContext {
        StepContext {
            problem_solving,
            ..step(0)
        }
    }

    /// Doubles every gene and stores the matching fitness: worse under
    /// minimisation of the sphere function.
    struct Double;

    impl ChromosomeLocalSearch<Chrom> for Double {
        fn improve(
            &self,
            individual: &mut Chrom,
            fitness_fn: &(dyn Fn(&[Gene]) -> f64 + Sync),
            _ctx: &mut LocalSearchContext<'_>,
        ) -> Result<usize, GaError> {
            for gene in individual.dna_mut() {
                gene.value *= 2.0;
            }
            individual.set_fitness(fitness_fn(individual.dna()));
            Ok(1)
        }
    }

    /// Negates every gene: a different DNA with the same sphere fitness.
    struct Mirror;

    impl ChromosomeLocalSearch<Chrom> for Mirror {
        fn improve(
            &self,
            individual: &mut Chrom,
            fitness_fn: &(dyn Fn(&[Gene]) -> f64 + Sync),
            _ctx: &mut LocalSearchContext<'_>,
        ) -> Result<usize, GaError> {
            for gene in individual.dna_mut() {
                gene.value = -gene.value;
            }
            individual.set_fitness(fitness_fn(individual.dna()));
            Ok(1)
        }
    }

    /// Changes the DNA and leaves the stored fitness alone, then returns `Ok(improvements)`.
    struct ForgetFitness(usize);

    impl ChromosomeLocalSearch<Chrom> for ForgetFitness {
        fn improve(
            &self,
            individual: &mut Chrom,
            _fitness_fn: &(dyn Fn(&[Gene]) -> f64 + Sync),
            _ctx: &mut LocalSearchContext<'_>,
        ) -> Result<usize, GaError> {
            individual.dna_mut()[0].value = 7.5;
            Ok(self.0)
        }
    }

    /// Returns without touching anything.
    struct Idle;

    impl ChromosomeLocalSearch<Chrom> for Idle {
        fn improve(
            &self,
            _individual: &mut Chrom,
            _fitness_fn: &(dyn Fn(&[Gene]) -> f64 + Sync),
            _ctx: &mut LocalSearchContext<'_>,
        ) -> Result<usize, GaError> {
            Ok(0)
        }
    }

    #[test]
    fn step_reverts_worse_result() {
        let cases = [
            (
                ProblemSolving::Minimization,
                &Double as &dyn ChromosomeLocalSearch<Chrom>,
            ),
            (ProblemSolving::FixedFitness, &Double),
            // Halving lowers the sphere value, which is worse when maximising.
            (ProblemSolving::Maximization, &Halve),
        ];
        for mode in [LocalSearchMode::Lamarckian, LocalSearchMode::Baldwinian] {
            for (problem_solving, operator) in cases {
                let mut offspring = vec![chromosome(&[2.0, 4.0])];
                let before = bits(&offspring[0]);

                refine_offspring(
                    &mut offspring,
                    &[0],
                    mode,
                    operator,
                    &sphere,
                    step_for(problem_solving),
                )
                .unwrap();

                assert_eq!(
                    bits(&offspring[0]),
                    before,
                    "{problem_solving:?}/{mode:?}: a worse result must be reverted"
                );
                assert_eq!(offspring[0].age(), 3);
                assert_eq!(offspring[0].strategy_params, [0.5, 0.5]);
            }
        }
    }

    #[test]
    fn step_reverts_non_finite_result() {
        for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            // The fitness function really returns the non-finite value, so the
            // stale-fitness check passes and only the revert rule can catch it.
            let non_finite = move |_: &[Gene]| value;
            for mode in [LocalSearchMode::Lamarckian, LocalSearchMode::Baldwinian] {
                let mut offspring = vec![chromosome(&[2.0, 4.0])];
                let before = bits(&offspring[0]);

                refine_offspring(&mut offspring, &[0], mode, &Halve, &non_finite, step(0)).unwrap();

                assert_eq!(bits(&offspring[0]), before, "{value}/{mode:?}");
            }
        }
    }

    #[test]
    fn step_keeps_equal_fitness_move() {
        let mut offspring = vec![chromosome(&[2.0, 4.0])];

        refine_offspring(
            &mut offspring,
            &[0],
            LocalSearchMode::Lamarckian,
            &Mirror,
            &sphere,
            step(0),
        )
        .unwrap();

        let genes: Vec<f64> = offspring[0].dna().iter().map(|g| g.value).collect();
        assert_eq!(genes, vec![-2.0, -4.0], "equal fitness is not a regression");
        assert_eq!(offspring[0].fitness(), 20.0);
    }

    #[test]
    fn step_accepts_finite_result_over_nan_baseline() {
        let mut offspring = vec![chromosome(&[2.0, 4.0])];
        offspring[0].set_fitness(f64::NAN);

        refine_offspring(
            &mut offspring,
            &[0],
            LocalSearchMode::Lamarckian,
            &Halve,
            &sphere,
            step(0),
        )
        .unwrap();

        let genes: Vec<f64> = offspring[0].dna().iter().map(|g| g.value).collect();
        assert_eq!(genes, vec![1.0, 2.0]);
        assert_eq!(offspring[0].fitness(), 5.0);
    }

    #[cfg(debug_assertions)]
    #[test]
    #[should_panic(expected = "does not match")]
    fn step_stale_fitness_fails_debug_assert_on_ok_one() {
        let mut offspring = vec![chromosome(&[2.0, 4.0])];
        let _ = refine_offspring(
            &mut offspring,
            &[0],
            LocalSearchMode::Lamarckian,
            &ForgetFitness(1),
            &sphere,
            step(0),
        );
    }

    #[cfg(debug_assertions)]
    #[test]
    #[should_panic(expected = "does not match")]
    fn step_stale_fitness_fails_debug_assert_on_ok_zero() {
        let mut offspring = vec![chromosome(&[2.0, 4.0])];
        let _ = refine_offspring(
            &mut offspring,
            &[0],
            LocalSearchMode::Lamarckian,
            &ForgetFitness(0),
            &sphere,
            step(0),
        );
    }

    #[test]
    fn step_untouched_individual_is_exempt() {
        // The fitness function disagrees with the stored fitness, as it does for a
        // chromosome that computes its own fitness. Nothing changed, so nothing is stale.
        let disagrees = |_: &[Gene]| 123.0;
        for mode in [LocalSearchMode::Lamarckian, LocalSearchMode::Baldwinian] {
            let mut offspring = vec![chromosome(&[2.0, 4.0])];
            let before = bits(&offspring[0]);

            refine_offspring(&mut offspring, &[0], mode, &Idle, &disagrees, step(0)).unwrap();

            assert_eq!(bits(&offspring[0]), before, "{mode:?}");
        }
    }

    /// Counts its calls, sleeps `pause` and leaves the individual alone.
    struct SlowIdle {
        calls: std::sync::atomic::AtomicUsize,
        pause: std::time::Duration,
    }

    impl SlowIdle {
        fn new(pause_ms: u64) -> Self {
            Self {
                calls: std::sync::atomic::AtomicUsize::new(0),
                pause: std::time::Duration::from_millis(pause_ms),
            }
        }

        fn calls(&self) -> usize {
            self.calls.load(std::sync::atomic::Ordering::SeqCst)
        }
    }

    impl ChromosomeLocalSearch<Chrom> for SlowIdle {
        fn improve(
            &self,
            _individual: &mut Chrom,
            _fitness_fn: &(dyn Fn(&[Gene]) -> f64 + Sync),
            _ctx: &mut LocalSearchContext<'_>,
        ) -> Result<usize, GaError> {
            self.calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            std::thread::sleep(self.pause);
            Ok(0)
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn search_deadline_rejects_invalid_values() {
        let start = Instant::now();
        assert_eq!(search_deadline(start, None), None);
        assert_eq!(search_deadline(start, Some(f64::NAN)), None);
        assert_eq!(search_deadline(start, Some(-1.0)), None);
        assert_eq!(search_deadline(start, Some(f64::INFINITY)), None);
        assert_eq!(search_deadline(start, Some(1e300)), None);
        assert_eq!(search_deadline(start, Some(0.0)), Some(start));
        assert_eq!(
            search_deadline(start, Some(2.0)),
            Some(start + std::time::Duration::from_secs(2))
        );
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn step_after_deadline_calls_nothing() {
        let operator = SlowIdle::new(0);
        let mut offspring = vec![chromosome(&[2.0, 4.0]), chromosome(&[1.0, 1.0])];
        let before: Vec<Vec<u64>> = offspring.iter().map(bits).collect();
        let reached = StepContext {
            deadline: Some(Instant::now()),
            ..step(0)
        };

        refine_offspring(
            &mut offspring,
            &[0, 1],
            LocalSearchMode::Lamarckian,
            &operator,
            &sphere,
            reached,
        )
        .unwrap();

        assert_eq!(operator.calls(), 0);
        let after: Vec<Vec<u64>> = offspring.iter().map(bits).collect();
        assert_eq!(after, before);
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn step_stops_starting_calls_mid_step() {
        let operator = SlowIdle::new(40);
        let mut offspring: Vec<Chrom> = (0..5).map(|i| chromosome(&[i as f64, 1.0])).collect();
        let candidates: Vec<usize> = (0..5).collect();
        let ahead = StepContext {
            deadline: Some(Instant::now() + std::time::Duration::from_millis(30)),
            ..step(0)
        };
        let run = |offspring: &mut Vec<Chrom>| {
            refine_offspring(
                offspring,
                &candidates,
                LocalSearchMode::Lamarckian,
                &operator,
                &sphere,
                ahead,
            )
        };

        #[cfg(feature = "parallel")]
        {
            let pool = rayon::ThreadPoolBuilder::new()
                .num_threads(1)
                .build()
                .expect("thread pool");
            pool.install(|| run(&mut offspring)).unwrap();
        }
        #[cfg(not(feature = "parallel"))]
        run(&mut offspring).unwrap();

        assert!(
            operator.calls() <= 1,
            "a call started after the deadline: {} calls",
            operator.calls()
        );
    }

    #[cfg(all(not(target_arch = "wasm32"), feature = "parallel"))]
    #[test]
    fn step_identical_on_1_and_4_threads() {
        let run = |threads: usize, generation: usize| -> Vec<Vec<u64>> {
            #[cfg(all(not(target_arch = "wasm32"), feature = "parallel"))]
            let pool = rayon::ThreadPoolBuilder::new()
                .num_threads(threads)
                .build()
                .expect("thread pool");
            let mut offspring: Vec<Chrom> = (0..64)
                .map(|i| chromosome(&[1.0 + i as f64 * 0.05, -2.0, 3.0 - i as f64 * 0.01]))
                .collect();
            let candidates: Vec<usize> = (0..offspring.len()).collect();
            pool.install(|| {
                refine_offspring(
                    &mut offspring,
                    &candidates,
                    LocalSearchMode::Lamarckian,
                    &RandomNudge,
                    &sphere,
                    step(generation),
                )
            })
            .unwrap();
            offspring.iter().map(bits).collect()
        };

        let one_thread = run(1, 3);
        let four_threads = run(4, 3);
        assert_eq!(
            one_thread, four_threads,
            "the step must not depend on the thread count"
        );

        // Guards against an operator that ignores its stream.
        assert_ne!(
            one_thread,
            run(1, 4),
            "a different generation must give a different result"
        );
    }
}
