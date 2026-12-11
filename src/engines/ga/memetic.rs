//! Extracted from src/engines/ga/mod.rs in phase 87-01 — memetic (local search) step shared by both run loops.

use super::*;
use crate::operations::LocalSearchContext;
use crate::traits::ChromosomeLocalSearch;

/// Applies local search refinement to the selected offspring before they are merged
/// into the population (Phase 45 step 3a).
///
/// No-op when no `LocalSearchConfiguration` is set, when the application strategy
/// skips this generation, or when `offspring` is empty. `generation` is the absolute
/// generation index of the calling loop.
///
/// # Panics
///
/// Panics when local search is configured but `fitness_fn` is `None`.
pub(crate) fn apply_local_search<U>(
    offspring: &mut [U],
    configuration: &GaConfiguration,
    fitness_fn: Option<&Arc<FitnessFn<U::Gene>>>,
    generation: usize,
) where
    U: LinearChromosome + Send + Sync + 'static + Clone,
{
    if let Some(ref ls_config) = configuration.local_search_configuration {
        let strategy = ls_config.application_strategy;
        let mode = ls_config.mode;

        // Step 1: Should we apply local search this generation?
        let should_apply = match strategy {
            LocalSearchApplicationStrategy::EveryNGenerations { interval } => {
                interval == 0 || (generation + 1) % interval == 0
            }
            _ => true,
        };

        if should_apply && !offspring.is_empty() {
            // Step 2: Select candidates from offspring
            let candidates: Vec<usize> = match strategy {
                LocalSearchApplicationStrategy::AllOffspring => (0..offspring.len()).collect(),
                LocalSearchApplicationStrategy::BestN { n } => {
                    let mut indices: Vec<usize> = (0..offspring.len()).collect();
                    let ps = configuration.limit_configuration.problem_solving;
                    let k = n.min(indices.len());
                    if k > 0 {
                        indices.select_nth_unstable_by(k.saturating_sub(1), |&a, &b| {
                            let (fa, fb) = (offspring[a].fitness(), offspring[b].fitness());
                            match ps {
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
                LocalSearchApplicationStrategy::EveryNGenerations { .. } => {
                    (0..offspring.len()).collect()
                }
            };

            let is_baldwinian = matches!(mode, LocalSearchMode::Baldwinian);

            // Save original DNA for Baldwinian restore if needed
            let original_dnas: Vec<Vec<U::Gene>> = if is_baldwinian {
                candidates
                    .iter()
                    .map(|&idx| offspring[idx].dna().to_vec())
                    .collect()
            } else {
                Vec::new()
            };

            let ff = Arc::clone(
                fitness_fn.expect("Fitness function required when local search is configured"),
            );
            let search_method = ls_config.method;

            #[cfg(all(not(target_arch = "wasm32"), feature = "parallel"))]
            {
                // Extract candidates, process in parallel, reinsert
                let mut selected: Vec<U> = candidates
                    .iter()
                    .map(|&idx| offspring[idx].clone())
                    .collect();
                selected.par_iter_mut().for_each(|individual| {
                    let _ = search_method.improve(individual, ff.as_ref());
                });
                for (&idx, improved) in candidates.iter().zip(selected) {
                    offspring[idx] = improved;
                }
            }
            #[cfg(any(target_arch = "wasm32", not(feature = "parallel")))]
            {
                candidates.iter().for_each(|&idx| {
                    let _ = search_method.improve(&mut offspring[idx], ff.as_ref());
                });
            }

            // Baldwinian restore: restore original DNA, keep improved fitness
            if is_baldwinian {
                for (orig_pos, &idx) in candidates.iter().enumerate() {
                    if let Some(orig_dna) = original_dnas.get(orig_pos) {
                        let improved_fitness = offspring[idx].fitness();
                        offspring[idx].set_dna(std::borrow::Cow::Owned(orig_dna.clone()));
                        offspring[idx].set_fitness(improved_fitness);
                    }
                }
            }
        }
    }
}

/// Per-step values the engine hands to every candidate.
#[derive(Clone, Copy)]
struct StepContext {
    rng_seed: Option<u64>,
    generation: usize,
    problem_solving: ProblemSolving,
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
            if interval == 0 || (generation + 1) % interval == 0 {
                (0..offspring.len()).collect()
            } else {
                Vec::new()
            }
        }
    }
}

/// Refines the `candidates` of `offspring` with `operator`.
///
/// Every candidate is refined on its own clone, with its own RNG stream keyed
/// by seed, generation and offspring index, so the result does not depend on
/// the thread count. Nothing is written back until all candidates have
/// finished: if any of them fails, the error of the smallest offspring index
/// is returned and `offspring` is left unmodified. Lamarckian mode stores the
/// refined clone; Baldwinian mode copies only its fitness onto the original.
fn refine_offspring<U>(
    offspring: &mut [U],
    candidates: &[usize],
    mode: LocalSearchMode,
    operator: &dyn ChromosomeLocalSearch<U>,
    fitness_fn: &(dyn Fn(&[U::Gene]) -> f64 + Sync),
    step: StepContext,
) -> Result<(), GaError>
where
    U: LinearChromosome,
{
    let source: &[U] = offspring;
    let refine = |idx: usize| -> (usize, Result<U, GaError>) {
        let mut individual = source[idx].clone();
        let mut rng =
            crate::rng::make_rng_stream(step.rng_seed, step.generation as u64, idx as u64);
        let mut ctx =
            LocalSearchContext::new(&mut rng, step.generation, None, step.problem_solving);
        let outcome = operator
            .improve(&mut individual, fitness_fn, &mut ctx)
            .map(|_| individual);
        (idx, outcome)
    };

    #[cfg(all(not(target_arch = "wasm32"), feature = "parallel"))]
    let results: Vec<(usize, Result<U, GaError>)> =
        candidates.par_iter().map(|&idx| refine(idx)).collect();
    #[cfg(any(target_arch = "wasm32", not(feature = "parallel")))]
    let results: Vec<(usize, Result<U, GaError>)> =
        candidates.iter().map(|&idx| refine(idx)).collect();

    let mut first_error: Option<(usize, GaError)> = None;
    let mut refined: Vec<(usize, U)> = Vec::with_capacity(results.len());
    for (idx, outcome) in results {
        match outcome {
            Ok(individual) => refined.push((idx, individual)),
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
    Ok(())
}

impl<U> Ga<U>
where
    U: LinearChromosome,
{
    /// Runs the local search step for one generation on the offspring buffer.
    ///
    /// No-op without a `LocalSearchConfiguration` or without offspring.
    pub(crate) fn local_search_step(
        &self,
        offspring: &mut [U],
        generation: usize,
    ) -> Result<(), GaError> {
        let Some(ls_config) = self.configuration.local_search_configuration.as_ref() else {
            return Ok(());
        };
        if offspring.is_empty() {
            return Ok(());
        }
        let Some(operator) = self.local_search_operator.as_deref() else {
            apply_local_search(
                offspring,
                &self.configuration,
                self.fitness_fn.as_ref(),
                generation,
            );
            return Ok(());
        };
        let problem_solving = self.configuration.limit_configuration.problem_solving;
        let candidates = select_candidates(
            offspring,
            ls_config.application_strategy,
            generation,
            problem_solving,
        );
        let fitness_fn = self.fitness_fn.as_ref().ok_or_else(|| {
            GaError::ConfigurationError(
                "Local search requires a fitness function (with_fitness_fn)".to_string(),
            )
        })?;
        let step = StepContext {
            rng_seed: self.configuration.rng_seed,
            generation,
            problem_solving,
        };
        refine_offspring(
            offspring,
            &candidates,
            ls_config.mode,
            operator,
            fitness_fn.as_ref(),
            step,
        )
    }
}
