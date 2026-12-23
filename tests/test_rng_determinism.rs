//! Thread-count independence of seeded `Ga` runs (Phase 93, RNG-01 and RNG-02).
//!
//! A seeded run must give the same final population and best chromosome, bit for
//! bit, on a rayon pool of any size. Every test builds and runs the engine inside a
//! dedicated pool through [`on_pool`], so each rayon call of the run uses that pool.
//!
//! This binary may hold many test functions. Seeded runs no longer share the global
//! seed and counter inside a run, and running them side by side is itself a check of
//! RNG-05. Tests that touch the legacy global seed live in `tests/test_rng_isolation.rs`
//! (Plan 93-04).

use genetic_algorithms::chromosomes::Range as RangeChromosome;
use genetic_algorithms::configuration::ProblemSolving;
use genetic_algorithms::ga::Ga;
use genetic_algorithms::genotypes::Range as RangeGene;
use genetic_algorithms::operations::{Crossover, GaussianParams, Mutation, Selection, Survivor};
use genetic_algorithms::population::Population;
use genetic_algorithms::traits::{
    ConfigurationT, CrossoverConfig, LinearChromosome, MutationConfig, SelectionConfig,
    StoppingConfig,
};

// ─── Helpers ──────────────────────────────────────────────────────────────────

const FNV_OFFSET: u64 = 0xcbf29ce484222325;

fn fnv1a(h: u64, x: u64) -> u64 {
    (h ^ x).wrapping_mul(0x100000001b3)
}

/// Runs `f` on a dedicated rayon pool of `n` threads (or directly when the
/// `parallel` feature is off, where every run is sequential anyway).
#[cfg(feature = "parallel")]
fn on_pool<T: Send>(n: usize, f: impl FnOnce() -> T + Send) -> T {
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(n)
        .build()
        .expect("dedicated pool");
    pool.install(f)
}

#[cfg(not(feature = "parallel"))]
fn on_pool<T: Send>(_n: usize, f: impl FnOnce() -> T + Send) -> T {
    f()
}

/// FNV-1a over every chromosome in order (gene bits, then fitness bits), then over
/// the best chromosome the same way.
fn fingerprint<U: LinearChromosome>(
    pop: &Population<U>,
    gene_bits: impl Fn(&U::Gene) -> u64,
) -> u64 {
    let mut h = FNV_OFFSET;
    for c in &pop.chromosomes {
        for g in c.dna() {
            h = fnv1a(h, gene_bits(g));
        }
        h = fnv1a(h, c.fitness().to_bits());
    }
    for g in pop.best_chromosome.dna() {
        h = fnv1a(h, gene_bits(g));
    }
    fnv1a(h, pop.best_chromosome.fitness().to_bits())
}

fn range_bits(g: &RangeGene<f64>) -> u64 {
    g.value().to_bits()
}

fn sphere(dna: &[RangeGene<f64>]) -> f64 {
    dna.iter().map(|g| g.value() * g.value()).sum()
}

/// The standard-loop configuration of the tracer: sphere, Random selection,
/// Uniform crossover, Gaussian mutation, Fitness survivor.
fn standard_run(seed: u64) -> u64 {
    let alleles = vec![RangeGene::new(0, vec![(-5.0_f64, 5.0_f64)], 0.0)];
    let mut ga: Ga<RangeChromosome<f64>> = Ga::new()
        .with_population_size(40)
        .with_chromosome_length(genetic_algorithms::ChromosomeLength::Fixed(8))
        .with_max_generations(15)
        .with_problem_solving(ProblemSolving::Minimization)
        .with_selection_method(Selection::Random)
        .with_crossover_method(Crossover::Uniform)
        .with_mutation_method(Mutation::Gaussian(GaussianParams { sigma: None }))
        .with_survivor_method(Survivor::Fitness)
        .with_alleles(alleles)
        .with_initialization_fn(
            genetic_algorithms::initializers::range_random_initialization::<f64>,
        )
        .with_fitness_fn(sphere)
        .with_rng_seed(seed)
        .build()
        .expect("GA build should succeed");
    let population = ga.run().expect("GA run should succeed");
    fingerprint(population, range_bits)
}

// ─── Tracer ───────────────────────────────────────────────────────────────────

#[test]
fn tracer_thread_count_independent() {
    let f1 = on_pool(1, || standard_run(42));
    let f4 = on_pool(4, || standard_run(42));
    let f8 = on_pool(8, || standard_run(42));
    assert_eq!(f1, f4, "pool of 1 against pool of 4");
    assert_eq!(f1, f8, "pool of 1 against pool of 8");

    let other = on_pool(4, || standard_run(43));
    assert_ne!(
        f1, other,
        "seed 43 must give a different result than seed 42"
    );
}
