//! Seeded determinism of a `Ga` run that uses a custom local search operator.
//!
//! # Scope (Phase 87, D-10)
//!
//! The local search step is reproducible for any thread count: each call receives
//! its own RNG stream, keyed by seed, generation and offspring index. Since Phase 93
//! a whole seeded `Ga` run is reproducible at any thread count too (its streams are
//! keyed by seed, generation, stage and item; see `tests/test_rng_determinism.rs`).
//! This test checks the local search step as before. The thread-count independence
//! of the step itself is tested in `src/engines/ga/memetic.rs`
//! (`step_identical_on_1_and_4_threads`).
//!
//! # Why a dedicated test binary
//!
//! `src/rng.rs` keeps its seed and counter in process-global atomics, so any other
//! seeded test in the same binary would race with this one. A binary with exactly
//! one test function is the only race-free layout; do not fold this file into an
//! aggregator such as `tests/test_engines.rs`.

#![allow(unused_imports)]

use genetic_algorithms::chromosomes::Range as RangeChromosome;
use genetic_algorithms::configuration::ProblemSolving;
use genetic_algorithms::error::GaError;
use genetic_algorithms::ga::Ga;
use genetic_algorithms::genotypes::Range as RangeGene;
use genetic_algorithms::operations::{
    Crossover, GaussianParams, HillClimbingConfig, LocalSearch, LocalSearchApplicationStrategy,
    LocalSearchContext, LocalSearchMode, Mutation, Selection, Survivor,
};
use genetic_algorithms::traits::{
    ChromosomeLocalSearch, ChromosomeT, ConfigurationT, CrossoverConfig, LinearChromosome,
    LocalSearchConfig, MutationConfig, SelectionConfig, StoppingConfig,
};
use rand::Rng;
use std::sync::Arc;

type Chrom = RangeChromosome<f64>;
type Gene = RangeGene<f64>;

fn sphere(dna: &[Gene]) -> f64 {
    dna.iter().map(|g| g.value * g.value).sum()
}

/// Random hill climbing that draws every number from the context stream.
struct StreamClimb;

impl ChromosomeLocalSearch<Chrom> for StreamClimb {
    fn improve(
        &self,
        individual: &mut Chrom,
        fitness_fn: &(dyn Fn(&[Gene]) -> f64 + Sync),
        ctx: &mut LocalSearchContext<'_>,
    ) -> Result<usize, GaError> {
        let mut improvements = 0;
        for _ in 0..8 {
            let j = ctx.rng.random_range(0..individual.dna().len());
            let delta = (ctx.rng.random::<f64>() - 0.5) * 0.4;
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

/// Bits of every gene and fitness of the final population.
fn run_seeded(seed: u64) -> Vec<u64> {
    let alleles = vec![RangeGene::new(0, vec![(-5.12_f64, 5.12_f64)], 0.0)];
    let mut ga: Ga<Chrom> = Ga::new()
        .with_population_size(30)
        .with_chromosome_length(genetic_algorithms::ChromosomeLength::Fixed(10))
        .with_max_generations(10)
        .with_problem_solving(ProblemSolving::Minimization)
        .with_selection_method(Selection::Tournament)
        .with_crossover_method(Crossover::Uniform)
        .with_mutation_method(Mutation::Gaussian(GaussianParams { sigma: None }))
        .with_survivor_method(Survivor::Fitness)
        .with_alleles(alleles)
        .with_initialization_fn(
            genetic_algorithms::initializers::range_random_initialization::<f64>,
        )
        .with_fitness_fn(sphere)
        .with_rng_seed(seed)
        .with_local_search_operator(Arc::new(StreamClimb))
        .build()
        .expect("GA build should succeed");

    let population = ga.run().expect("GA run should succeed");
    let mut bits = Vec::new();
    for c in &population.chromosomes {
        bits.extend(c.dna().iter().map(|g| g.value.to_bits()));
        bits.push(c.fitness().to_bits());
    }
    bits
}

/// Runs `seed` on one thread, the only layout where a whole run is reproducible.
fn run_on_one_thread(seed: u64) -> Vec<u64> {
    #[cfg(feature = "parallel")]
    {
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(1)
            .build()
            .expect("one-thread pool");
        pool.install(|| run_seeded(seed))
    }
    #[cfg(not(feature = "parallel"))]
    {
        run_seeded(seed)
    }
}

fn bits_for_ga(mut ga: Ga<Chrom>) -> Vec<u64> {
    #[cfg(feature = "parallel")]
    {
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(1)
            .build()
            .expect("one-thread pool");
        let pop = pool.install(|| ga.run().expect("GA run should succeed"));
        pop.chromosomes
            .iter()
            .flat_map(|c| {
                let mut v = c
                    .dna()
                    .iter()
                    .map(|g| g.value().to_bits())
                    .collect::<Vec<_>>();
                v.push(c.fitness().to_bits());
                v
            })
            .collect()
    }
    #[cfg(not(feature = "parallel"))]
    {
        let pop = ga.run().expect("GA run should succeed");
        pop.chromosomes
            .iter()
            .flat_map(|c| {
                let mut v = c
                    .dna()
                    .iter()
                    .map(|g| g.value().to_bits())
                    .collect::<Vec<_>>();
                v.push(c.fitness().to_bits());
                v
            })
            .collect()
    }
}

#[test]
#[allow(unused_imports)]
fn seeded_runs_are_identical_on_one_thread() {
    // Test 1: same seed on one thread gives bit-identical final populations
    let first = run_on_one_thread(42);
    let second = run_on_one_thread(42);
    assert_eq!(first, second, "same seed on one thread must repeat");

    let other = run_on_one_thread(43);
    assert_ne!(first, other, "a different seed must change the result");

    // Test 2: max_iterations: 0 gives bit-identical results to no local search
    let alleles = vec![RangeGene::new(0, vec![(-5.12_f64, 5.12_f64)], 0.0)];

    // With max_iterations: 0
    let ga0: Ga<Chrom> = Ga::new()
        .with_population_size(30)
        .with_chromosome_length(genetic_algorithms::ChromosomeLength::Fixed(10))
        .with_max_generations(10)
        .with_problem_solving(ProblemSolving::Minimization)
        .with_selection_method(Selection::Tournament)
        .with_crossover_method(Crossover::Uniform)
        .with_mutation_method(Mutation::Gaussian(GaussianParams { sigma: None }))
        .with_survivor_method(Survivor::Fitness)
        .with_alleles(alleles.clone())
        .with_initialization_fn(
            genetic_algorithms::initializers::range_random_initialization::<f64>,
        )
        .with_fitness_fn(sphere)
        .with_rng_seed(42)
        .with_local_search(genetic_algorithms::operations::LocalSearch::HillClimbing)
        .with_local_search_configuration(
            genetic_algorithms::configuration::LocalSearchConfiguration {
                application_strategy:
                    genetic_algorithms::operations::LocalSearchApplicationStrategy::AllOffspring,
                mode: genetic_algorithms::operations::LocalSearchMode::Lamarckian,
                method: genetic_algorithms::operations::LocalSearch::HillClimbing,
                hill_climbing: genetic_algorithms::operations::HillClimbingConfig {
                    step_size: 0.1,
                    max_iterations: 0,
                },
            },
        )
        .build()
        .expect("GA build should succeed");

    let bits0 = bits_for_ga(ga0);

    // Without local search
    let ga_none: Ga<Chrom> = Ga::new()
        .with_population_size(30)
        .with_chromosome_length(genetic_algorithms::ChromosomeLength::Fixed(10))
        .with_max_generations(10)
        .with_problem_solving(ProblemSolving::Minimization)
        .with_selection_method(Selection::Tournament)
        .with_crossover_method(Crossover::Uniform)
        .with_mutation_method(Mutation::Gaussian(GaussianParams { sigma: None }))
        .with_survivor_method(Survivor::Fitness)
        .with_alleles(alleles)
        .with_initialization_fn(
            genetic_algorithms::initializers::range_random_initialization::<f64>,
        )
        .with_fitness_fn(sphere)
        .with_rng_seed(42)
        .build()
        .expect("GA build should succeed");

    let bits_none = bits_for_ga(ga_none);

    assert_eq!(
        bits0, bits_none,
        "max_iterations: 0 must be bit-identical to no local search"
    );
}
