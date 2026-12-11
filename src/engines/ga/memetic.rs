//! Extracted from src/engines/ga/mod.rs in phase 87-01 — memetic (local search) step shared by both run loops.

use super::*;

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
