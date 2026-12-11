//! Extracted from src/engines/ga/mod.rs in phase 87-01 — memetic (local search) step shared by both run loops.

use super::*;
use crate::operations::LocalSearchContext;
use crate::traits::ChromosomeLocalSearch;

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
        let operator = match self.local_search_operator.as_deref() {
            Some(custom) => custom,
            None => ls_config.built_in_operator(),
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
