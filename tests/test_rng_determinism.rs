//! Thread-count independence of seeded `Ga` runs (Phase 93, RNG-01 and RNG-02).
//! The binary also covers seeded `IslandGa` runs (Phase 94, RNG-03).
//! It also covers seeded `Nsga2Ga` and `IslandNsga2Ga` runs (Phase 94, RNG-04).
//!
//! A seeded run must give the same final population and best chromosome, bit for
//! bit, on a rayon pool of any size. Every test builds and runs the engine inside a
//! dedicated pool through [`on_pool`], so each rayon call of the run uses that pool.
//!
//! This binary may hold many test functions. Seeded runs no longer share the global
//! seed and counter inside a run, and running them side by side is itself a check of
//! RNG-05. Tests that touch the legacy global seed live in `tests/test_rng_isolation.rs`.

use genetic_algorithms::chromosomes::Binary as BinaryChromosome;
use genetic_algorithms::chromosomes::Range as RangeChromosome;
use genetic_algorithms::chromosomes::UniqueChromosome;
use genetic_algorithms::configuration::{LocalSearchConfiguration, ProblemSolving};
use genetic_algorithms::error::GaError;
use genetic_algorithms::ga::Ga;
use genetic_algorithms::genotypes::Binary as BinaryGene;
use genetic_algorithms::genotypes::Range as RangeGene;
use genetic_algorithms::genotypes::UniqueGenotype;
use genetic_algorithms::initializers::{
    binary_random_initialization, unique_random_initialization,
};
use genetic_algorithms::operations::{
    AlignmentStrategy, Crossover, Extension, GaussianParams, LocalSearch,
    LocalSearchApplicationStrategy, LocalSearchContext, LocalSearchMode, Mutation,
    PolynomialParams, Selection, Survivor,
};
use genetic_algorithms::population::Population;
use genetic_algorithms::traits::{
    ChromosomeLocalSearch, ChromosomeT, ConfigurationT, CrossoverConfig, ElitismConfig,
    ExtensionConfig, LinearChromosome, LocalSearchConfig, MutationConfig, NichingConfig,
    SelectionConfig, StoppingConfig,
};
use genetic_algorithms::{BatchFitnessEvaluator, SurrogateModel};
use rand::Rng;
use std::sync::Arc;

// The multi-case fixture of the engine tests, for the lexicase loop.
#[allow(dead_code)]
mod structures;
// The fixtures of the island engines, shared with the isolation binary.
#[allow(dead_code)]
mod rng_engines;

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

// ─── Selection families, noisy fitness, variable length, with_threads ────────

const POOLS: [usize; 3] = [1, 4, 8];

/// Runs `run` on pools of 1, 4 and 8 threads and checks that the fingerprints agree.
fn assert_same_on_pools(label: &str, run: impl Fn() -> u64 + Sync) {
    let reference = on_pool(POOLS[0], &run);
    for &n in &POOLS[1..] {
        let got = on_pool(n, &run);
        assert_eq!(reference, got, "{label}: pool of 1 against pool of {n}");
    }
}

fn positive_fitness(dna: &[RangeGene<f64>]) -> f64 {
    1.0 / (1.0 + sphere(dna))
}

/// Maximises `1 / (1 + sphere)` with the given selection method.
fn selection_run(selection: Selection, seed: u64) -> u64 {
    let alleles = vec![RangeGene::new(0, vec![(-5.0_f64, 5.0_f64)], 0.0)];
    let mut ga: Ga<RangeChromosome<f64>> = Ga::new()
        .with_population_size(40)
        .with_chromosome_length(genetic_algorithms::ChromosomeLength::Fixed(8))
        .with_max_generations(12)
        .with_problem_solving(ProblemSolving::Maximization)
        .with_selection_method(selection)
        // Clearing needs a niche radius; the other methods ignore it.
        .with_niche_radius(1.0)
        .with_crossover_method(Crossover::Uniform)
        .with_mutation_method(Mutation::Gaussian(GaussianParams { sigma: None }))
        .with_survivor_method(Survivor::Fitness)
        .with_alleles(alleles)
        .with_initialization_fn(
            genetic_algorithms::initializers::range_random_initialization::<f64>,
        )
        .with_fitness_fn(positive_fitness)
        .with_rng_seed(seed)
        .build()
        .expect("GA build should succeed");
    let population = ga.run().expect("GA run should succeed");
    fingerprint(population, range_bits)
}

#[test]
fn selection_families_thread_count_independent() {
    let methods = [
        (Selection::Tournament, "Tournament"),
        (Selection::RouletteWheel, "RouletteWheel"),
        (
            Selection::StochasticUniversalSampling,
            "StochasticUniversalSampling",
        ),
        (Selection::Rank, "Rank"),
        (Selection::Truncation, "Truncation"),
        (Selection::Boltzmann, "Boltzmann"),
        (Selection::Clearing, "Clearing"),
    ];
    for (method, name) in methods {
        assert_same_on_pools(name, || selection_run(method, 42));
    }
}

/// A fitness that draws from `rng::make_rng()` inside a work item.
fn noisy_run(seed: u64) -> u64 {
    let alleles = vec![RangeGene::new(0, vec![(-5.0_f64, 5.0_f64)], 0.0)];
    let mut ga: Ga<RangeChromosome<f64>> = Ga::new()
        .with_population_size(40)
        .with_chromosome_length(genetic_algorithms::ChromosomeLength::Fixed(8))
        .with_max_generations(12)
        .with_problem_solving(ProblemSolving::Minimization)
        .with_selection_method(Selection::Random)
        .with_crossover_method(Crossover::Uniform)
        .with_mutation_method(Mutation::Gaussian(GaussianParams { sigma: None }))
        .with_survivor_method(Survivor::Fitness)
        .with_alleles(alleles)
        .with_initialization_fn(
            genetic_algorithms::initializers::range_random_initialization::<f64>,
        )
        .with_fitness_fn(|dna: &[RangeGene<f64>]| {
            sphere(dna) + 1e-3 * genetic_algorithms::rng::make_rng().random::<f64>()
        })
        .with_rng_seed(seed)
        .build()
        .expect("GA build should succeed");
    let population = ga.run().expect("GA run should succeed");
    fingerprint(population, range_bits)
}

#[test]
fn noisy_fitness_thread_count_independent() {
    assert_same_on_pools("noisy fitness", || noisy_run(42));
}

/// A variable-length run with the given length mutation.
fn variable_length_run(mutation: Mutation, seed: u64) -> u64 {
    let alleles = vec![RangeGene::new(0, vec![(-5.0_f64, 5.0_f64)], 0.0)];
    let mut ga: Ga<RangeChromosome<f64>> = Ga::new()
        .with_population_size(30)
        .with_chromosome_length(genetic_algorithms::ChromosomeLength::Variable { min: 3, max: 9 })
        .with_max_generations(10)
        .with_problem_solving(ProblemSolving::Minimization)
        .with_selection_method(Selection::Random)
        .with_crossover_method(Crossover::VariableLength(AlignmentStrategy::Trim))
        .with_mutation_method(mutation)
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

#[test]
fn variable_length_thread_count_independent() {
    assert_same_on_pools("variable length / Insertion", || {
        variable_length_run(Mutation::Insertion, 42)
    });
    assert_same_on_pools("variable length / Deletion", || {
        variable_length_run(Mutation::Deletion, 42)
    });
}

/// The standard loop with `with_threads(threads)`.
fn threads_run(threads: usize, seed: u64) -> u64 {
    let alleles = vec![RangeGene::new(0, vec![(-5.0_f64, 5.0_f64)], 0.0)];
    let mut ga: Ga<RangeChromosome<f64>> = Ga::new()
        .with_population_size(40)
        .with_chromosome_length(genetic_algorithms::ChromosomeLength::Fixed(8))
        .with_max_generations(12)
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
        .with_threads(threads)
        .with_rng_seed(seed)
        .build()
        .expect("GA build should succeed");
    let population = ga.run().expect("GA run should succeed");
    fingerprint(population, range_bits)
}

#[test]
fn with_threads_1_vs_4() {
    let on_pool_1_threads_1 = on_pool(1, || threads_run(1, 42));
    let on_pool_4_threads_4 = on_pool(4, || threads_run(4, 42));
    let on_pool_1_threads_4 = on_pool(1, || threads_run(4, 42));
    let on_pool_4_threads_1 = on_pool(4, || threads_run(1, 42));
    let global_threads_1 = threads_run(1, 42);
    let global_threads_4 = threads_run(4, 42);
    assert_eq!(
        on_pool_1_threads_1, on_pool_4_threads_4,
        "(pool 1, 1) vs (pool 4, 4)"
    );
    assert_eq!(
        on_pool_1_threads_1, on_pool_1_threads_4,
        "with_threads on pool 1"
    );
    assert_eq!(
        on_pool_1_threads_1, on_pool_4_threads_1,
        "with_threads on pool 4"
    );
    assert_eq!(
        on_pool_1_threads_1, global_threads_1,
        "global pool, with_threads(1)"
    );
    assert_eq!(
        on_pool_1_threads_1, global_threads_4,
        "global pool, with_threads(4)"
    );
}

// ─── Steps after offspring creation (Plan 93-02) ─────────────────────────────

fn range_alleles() -> Vec<RangeGene<f64>> {
    vec![RangeGene::new(0, vec![(-5.0_f64, 5.0_f64)], 0.0)]
}

/// The standard-loop configuration of the tracer, before `build()`, without a
/// fitness function so that each test picks its own evaluation path.
fn range_base(seed: u64, generations: usize) -> Ga<RangeChromosome<f64>> {
    Ga::new()
        .with_population_size(40)
        .with_chromosome_length(genetic_algorithms::ChromosomeLength::Fixed(8))
        .with_max_generations(generations)
        .with_problem_solving(ProblemSolving::Minimization)
        .with_selection_method(Selection::Random)
        .with_crossover_method(Crossover::Uniform)
        .with_mutation_method(Mutation::Gaussian(GaussianParams { sigma: None }))
        .with_survivor_method(Survivor::Fitness)
        .with_alleles(range_alleles())
        .with_initialization_fn(
            genetic_algorithms::initializers::range_random_initialization::<f64>,
        )
        .with_rng_seed(seed)
}

fn run_range(ga: Ga<RangeChromosome<f64>>) -> u64 {
    let mut ga = ga.build().expect("GA build should succeed");
    let population = ga.run().expect("GA run should succeed");
    fingerprint(population, range_bits)
}

/// Elitism, niching, and a repair operator that draws from `make_rng()`.
fn repair_run(seed: u64) -> u64 {
    let ga = range_base(seed, 12)
        .with_elitism(2)
        .with_niching_enabled(true)
        .with_niching_sigma_share(3.0)
        .with_niching_alpha(1.0)
        .with_fitness_fn(sphere)
        .with_repair_operator(|c: &mut RangeChromosome<f64>| {
            let mut rng = genetic_algorithms::rng::make_rng();
            let len = c.dna().len();
            let j = rng.random_range(0..len);
            c.dna_mut()[j].value = rng.random_range(-5.0..5.0);
            for g in c.dna_mut() {
                g.value = g.value.clamp(-5.0, 5.0);
            }
            Ok(())
        });
    run_range(ga)
}

/// A batch evaluator that draws from `make_rng()`.
struct NoisyBatch;

impl BatchFitnessEvaluator<RangeChromosome<f64>> for NoisyBatch {
    fn evaluate_batch(&self, chromosomes: &[RangeChromosome<f64>]) -> Vec<f64> {
        chromosomes
            .iter()
            .map(|c| sphere(c.dna()) + 1e-3 * genetic_algorithms::rng::make_rng().random::<f64>())
            .collect()
    }
}

fn batch_run(seed: u64) -> u64 {
    run_range(range_base(seed, 12).with_batch_evaluator(Arc::new(NoisyBatch)))
}

/// A surrogate whose prediction carries noise from `make_rng()`.
struct NoisySurrogate;

impl SurrogateModel<RangeChromosome<f64>> for NoisySurrogate {
    fn predict(&self, chromosome: &RangeChromosome<f64>) -> f64 {
        -sphere(chromosome.dna()) + 1e-2 * genetic_algorithms::rng::make_rng().random::<f64>()
    }
}

fn surrogate_run(seed: u64) -> u64 {
    run_range(
        range_base(seed, 12)
            .with_fitness_fn(sphere)
            .with_surrogate(Arc::new(NoisySurrogate), 0.5),
    )
}

#[test]
fn post_offspring_stages_thread_count_independent() {
    assert_same_on_pools("elitism, niching, repair", || repair_run(42));
    assert_same_on_pools("batch evaluator", || batch_run(42));
    assert_same_on_pools("surrogate", || surrogate_run(42));
}

/// Random hill climbing that draws every number from `make_rng()` inside `improve`.
struct MakeRngClimb;

impl ChromosomeLocalSearch<RangeChromosome<f64>> for MakeRngClimb {
    fn improve(
        &self,
        individual: &mut RangeChromosome<f64>,
        fitness_fn: &(dyn Fn(&[RangeGene<f64>]) -> f64 + Sync),
        ctx: &mut LocalSearchContext<'_>,
    ) -> Result<usize, GaError> {
        let mut rng = genetic_algorithms::rng::make_rng();
        let mut improvements = 0;
        for _ in 0..6 {
            let j = rng.random_range(0..individual.dna().len());
            let delta = (rng.random::<f64>() - 0.5) * 0.4;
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

fn local_search_run(custom: bool, seed: u64) -> u64 {
    let mut ga = range_base(seed, 10)
        .with_fitness_fn(sphere)
        .with_local_search(LocalSearch::HillClimbing)
        .with_local_search_configuration(LocalSearchConfiguration {
            application_strategy: LocalSearchApplicationStrategy::Probabilistic {
                probability: 0.5,
            },
            mode: LocalSearchMode::Lamarckian,
            ..Default::default()
        });
    if custom {
        ga = ga.with_local_search_operator(Arc::new(MakeRngClimb));
    }
    run_range(ga)
}

#[test]
fn local_search_thread_count_independent() {
    assert_same_on_pools("HillClimbing, Probabilistic", || {
        local_search_run(false, 42)
    });
    assert_same_on_pools("custom operator drawing from make_rng", || {
        local_search_run(true, 42)
    });
}

/// A variable-length run whose extension fires every generation and regrows the
/// population, with a fitness that draws.
fn extension_run(method: Extension, seed: u64) -> u64 {
    let ga = Ga::<RangeChromosome<f64>>::new()
        .with_population_size(30)
        .with_chromosome_length(genetic_algorithms::ChromosomeLength::Variable { min: 3, max: 9 })
        .with_max_generations(8)
        .with_problem_solving(ProblemSolving::Minimization)
        .with_selection_method(Selection::Random)
        .with_crossover_method(Crossover::VariableLength(AlignmentStrategy::Trim))
        .with_mutation_method(Mutation::Gaussian(GaussianParams { sigma: None }))
        .with_survivor_method(Survivor::Fitness)
        .with_extension_method(method)
        .with_extension_diversity_threshold(1e9)
        .with_extension_survival_rate(0.5)
        .with_alleles(range_alleles())
        .with_initialization_fn(
            genetic_algorithms::initializers::range_random_initialization::<f64>,
        )
        .with_fitness_fn(|dna: &[RangeGene<f64>]| {
            sphere(dna) + 1e-3 * genetic_algorithms::rng::make_rng().random::<f64>()
        })
        .with_rng_seed(seed);
    run_range(ga)
}

#[test]
fn extension_thread_count_independent() {
    assert_same_on_pools("MassExtinction", || {
        extension_run(Extension::MassExtinction, 42)
    });
    assert_same_on_pools("MassDegeneration", || {
        extension_run(Extension::MassDegeneration, 42)
    });
}

fn crossover_run(crossover: Crossover, seed: u64) -> u64 {
    let ga = range_base(seed, 10)
        .with_crossover_method(crossover)
        .with_crossover_number_of_points(2)
        .with_mutation_method(Mutation::Polynomial(PolynomialParams::default()))
        .with_fitness_fn(sphere);
    run_range(ga)
}

fn bitflip_run(crossover: Crossover, seed: u64) -> u64 {
    let mut ga: Ga<BinaryChromosome> = Ga::new()
        .with_population_size(40)
        .with_chromosome_length(genetic_algorithms::ChromosomeLength::Fixed(24))
        .with_max_generations(10)
        .with_problem_solving(ProblemSolving::Maximization)
        .with_selection_method(Selection::Random)
        .with_crossover_method(crossover)
        .with_crossover_number_of_points(2)
        .with_mutation_method(Mutation::BitFlip)
        .with_survivor_method(Survivor::Fitness)
        .with_initialization_fn(binary_random_initialization)
        .with_fitness_fn(|genes: &[BinaryGene]| genes.iter().filter(|g| g.value).count() as f64)
        .with_rng_seed(seed)
        .build()
        .expect("GA build should succeed");
    let population = ga.run().expect("GA run should succeed");
    fingerprint(population, |g| u64::from(g.value))
}

fn swap_run(mutation: Mutation, seed: u64) -> u64 {
    let alphabet: Vec<i32> = (0..10).collect();
    let mut ga: Ga<UniqueChromosome<i32>> = Ga::new()
        .with_population_size(40)
        .with_chromosome_length(genetic_algorithms::ChromosomeLength::Fixed(10))
        .with_max_generations(10)
        .with_problem_solving(ProblemSolving::Maximization)
        .with_selection_method(Selection::Random)
        .with_crossover_method(Crossover::Pmx)
        .with_mutation_method(mutation)
        .with_survivor_method(Survivor::Fitness)
        .with_initialization_fn(move |_n, _| unique_random_initialization(&alphabet))
        .with_fitness_fn(|dna: &[UniqueGenotype<i32>]| {
            dna.iter()
                .enumerate()
                .filter(|(i, g)| *i as i32 == g.value)
                .count() as f64
        })
        .with_rng_seed(seed)
        .build()
        .expect("GA build should succeed");
    let population = ga.run().expect("GA run should succeed");
    fingerprint(population, |g| g.value as u64)
}

#[test]
fn operator_families_thread_count_independent() {
    let range_crossovers = [
        (Crossover::SinglePoint, "SinglePoint"),
        (Crossover::MultiPoint, "MultiPoint"),
        (Crossover::Sbx, "Sbx"),
        (Crossover::BlendAlpha, "BlendAlpha"),
        (Crossover::Undx { num_parents: 3 }, "Undx"),
    ];
    for (crossover, name) in range_crossovers {
        assert_same_on_pools(&format!("{name} + Polynomial"), || {
            crossover_run(crossover, 42)
        });
    }
    assert_same_on_pools("SinglePoint + BitFlip", || {
        bitflip_run(Crossover::SinglePoint, 42)
    });
    assert_same_on_pools("MultiPoint + BitFlip", || {
        bitflip_run(Crossover::MultiPoint, 42)
    });
    assert_same_on_pools("Pmx + Swap on a permutation", || {
        swap_run(Mutation::Swap, 42)
    });
}

// ─── The lexicase loop (Plan 93-02) ───────────────────────────────────────────

fn lexicase_run(selection: Selection, extension: bool, seed: u64) -> u64 {
    use structures::{Gene, MultiCaseChromosome};
    let alleles: Vec<Gene> = (1..=8).map(|id| Gene { id }).collect();
    let mut ga = Ga::<MultiCaseChromosome>::new()
        .with_rng_seed(seed)
        .with_selection_method(selection)
        .with_epsilon_lexicase(0.5)
        .with_number_of_couples(10)
        .with_population_size(20)
        .with_chromosome_length(genetic_algorithms::ChromosomeLength::Fixed(4))
        .with_alleles(alleles)
        .with_max_generations(12)
        .with_fitness_fn(|_dna: &[Gene]| 0.0)
        .with_initialization_fn(
            genetic_algorithms::initializers::generic_random_initialization::<MultiCaseChromosome>,
        );
    if extension {
        ga = ga
            .with_extension_method(Extension::MassExtinction)
            .with_extension_diversity_threshold(1e9)
            .with_extension_survival_rate(0.5);
    }
    let mut ga = ga.build().expect("GA build should succeed");
    let population = ga.run_lexicase().expect("run_lexicase should succeed");
    fingerprint(population, |g| g.id as u64)
}

#[test]
fn lexicase_thread_count_independent() {
    assert_same_on_pools("Lexicase", || lexicase_run(Selection::Lexicase, false, 42));
    assert_same_on_pools("EpsilonLexicase", || {
        lexicase_run(Selection::EpsilonLexicase, false, 42)
    });
    assert_same_on_pools("Lexicase with MassExtinction", || {
        lexicase_run(Selection::Lexicase, true, 42)
    });
}

// ─── Survivor ties and the cross-build pin (D-07) ─────────────────────────────

/// Seeded OneMax over a Binary chromosome: integer fitness, so the population is
/// full of ties and no libm function enters the result. 40 individuals, 20 couples,
/// 32 genes, 20 generations.
fn onemax_survivor_run(survivor: Survivor, seed: u64) -> u64 {
    let mut ga: Ga<BinaryChromosome> = Ga::new()
        .with_population_size(40)
        .with_number_of_couples(20)
        .with_chromosome_length(genetic_algorithms::ChromosomeLength::Fixed(32))
        .with_max_generations(20)
        .with_problem_solving(ProblemSolving::Maximization)
        .with_selection_method(Selection::Tournament)
        .with_crossover_method(Crossover::SinglePoint)
        .with_mutation_method(Mutation::BitFlip)
        .with_survivor_method(survivor)
        .with_initialization_fn(binary_random_initialization)
        .with_fitness_fn(|genes: &[BinaryGene]| genes.iter().filter(|g| g.value).count() as f64)
        .with_rng_seed(seed)
        .build()
        .expect("GA build should succeed");
    let population = ga.run().expect("GA run should succeed");
    fingerprint(population, |g| u64::from(g.value))
}

fn survivor_by_name(name: &str) -> Survivor {
    match name {
        "Fitness" => Survivor::Fitness,
        "Age" => Survivor::Age,
        "MuPlusLambda" => Survivor::MuPlusLambda,
        "MuCommaLambda" => Survivor::MuCommaLambda,
        other => panic!("unknown survivor {other}"),
    }
}

/// The OneMax fingerprints of the four sorting survivors, seed 7. The same values
/// hold with default features and with `--no-default-features`, because every
/// survivor sort is stable (D-07). `Age` and `MuCommaLambda` agree because every couple
/// crosses, so the offspring fill the population and both keep exactly them.
#[cfg(target_pointer_width = "64")]
const CROSS_BUILD_PINS: [(&str, u64); 4] = [
    ("Fitness", 0x268f9b48c7b1c845),
    ("Age", 0x91520a9ef25f3f10),
    ("MuPlusLambda", 0x268f9b48c7b1c845),
    ("MuCommaLambda", 0x91520a9ef25f3f10),
];

#[cfg(target_pointer_width = "64")]
#[test]
fn cross_build_pin() {
    let mut failures = Vec::new();
    for (name, pin) in CROSS_BUILD_PINS {
        for &n in &POOLS {
            let got = on_pool(n, || onemax_survivor_run(survivor_by_name(name), 7));
            if got != pin {
                failures.push(format!(
                    "{name}: pool of {n}: got {got:#018x}, pin {pin:#018x}"
                ));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The fingerprints of a seeded `Ga` over `UniqueChromosome` (no groups) with Pmx and
/// Swap or Inversion, seed 42. They were recorded before `Swap` and `Inversion` became
/// group-aware (Phase 98): a chromosome without groups must make the same draws as
/// before. The run has an integer fitness and no libm function, so the values hold on
/// every platform.
#[cfg(target_pointer_width = "64")]
const GROUPLESS_MUTATION_PINS: [(&str, Mutation, u64); 2] = [
    ("Pmx + Swap", Mutation::Swap, 0xb3b4d4f4513dff88),
    ("Pmx + Inversion", Mutation::Inversion, 0xc47882b2d57bcf84),
];

#[cfg(target_pointer_width = "64")]
#[test]
fn groupless_mutation_pins() {
    let mut failures = Vec::new();
    for (label, mutation, pin) in GROUPLESS_MUTATION_PINS {
        for &n in &POOLS {
            let got = on_pool(n, || swap_run(mutation, 42));
            if got != pin {
                failures.push(format!(
                    "{label}: pool of {n}: got {got:#018x}, pin {pin:#018x}"
                ));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

// ─── The creation sites of Ga (Phase 98) ──────────────────────────────────────

/// A variable-length OneMax run over `Binary` whose MassExtinction fires every
/// generation: the variable-length start and the refill of the standard loop.
fn variable_length_refill_run(seed: u64) -> u64 {
    let mut ga: Ga<BinaryChromosome> = Ga::new()
        .with_population_size(30)
        .with_chromosome_length(genetic_algorithms::ChromosomeLength::Variable { min: 8, max: 16 })
        .with_max_generations(10)
        .with_problem_solving(ProblemSolving::Maximization)
        .with_selection_method(Selection::Random)
        .with_crossover_method(Crossover::VariableLength(AlignmentStrategy::Trim))
        .with_mutation_method(Mutation::BitFlip)
        .with_survivor_method(Survivor::Fitness)
        .with_extension_method(Extension::MassExtinction)
        .with_extension_diversity_threshold(1e9)
        .with_extension_survival_rate(0.5)
        .with_initialization_fn(binary_random_initialization)
        .with_fitness_fn(|genes: &[BinaryGene]| genes.iter().filter(|g| g.value).count() as f64)
        .with_rng_seed(seed)
        .build()
        .expect("GA build should succeed");
    let population = ga.run().expect("GA run should succeed");
    fingerprint(population, |g| u64::from(g.value))
}

/// A fixed-length OneMax run over `Binary` with two evaluated seeds, so that the
/// seed fill creates the other eighteen individuals.
fn seed_fill_run(seed: u64) -> u64 {
    let seeds: Vec<BinaryChromosome> = (0..2)
        .map(|k| {
            let dna: Vec<BinaryGene> = (0..12)
                .map(|i| BinaryGene {
                    id: i,
                    value: (i + k) % 3 == 0,
                })
                .collect();
            let mut c = BinaryChromosome::new();
            c.set_dna(std::borrow::Cow::Owned(dna));
            c.set_fitness(4.0);
            c
        })
        .collect();
    let mut ga: Ga<BinaryChromosome> = Ga::new()
        .with_population_size(20)
        .with_chromosome_length(genetic_algorithms::ChromosomeLength::Fixed(12))
        .with_max_generations(10)
        .with_problem_solving(ProblemSolving::Maximization)
        .with_selection_method(Selection::Random)
        .with_crossover_method(Crossover::SinglePoint)
        .with_mutation_method(Mutation::BitFlip)
        .with_survivor_method(Survivor::Fitness)
        .with_seeds(seeds)
        .with_initialization_fn(binary_random_initialization)
        .with_fitness_fn(|genes: &[BinaryGene]| genes.iter().filter(|g| g.value).count() as f64)
        .with_rng_seed(seed)
        .build()
        .expect("GA build should succeed");
    let population = ga.run().expect("GA run should succeed");
    fingerprint(population, |g| u64::from(g.value))
}

/// Fingerprints of three seeded runs without a template, recorded before the
/// creation sites of `Ga` learned to start from one (Phase 98): the variable-length
/// start with a refill in the standard loop, the seed fill, and the refill in the
/// lexicase loop. A run without a template must give the same numbers as before. The
/// fitness is an integer in all three and no libm function enters the result, so the
/// values hold on every platform and with and without default features.
#[cfg(target_pointer_width = "64")]
const CREATION_SITE_PINS: [(&str, u64); 3] = [
    ("variable-length start and refill", 0xe558697cba0bb547),
    ("seed fill", 0xbaedab9ada174b14),
    ("lexicase refill", 0x5193f85b45a102c5),
];

#[cfg(target_pointer_width = "64")]
#[test]
fn creation_site_pins() {
    let mut failures = Vec::new();
    for (label, pin) in CREATION_SITE_PINS {
        for &n in &POOLS {
            let got = on_pool(n, || match label {
                "variable-length start and refill" => variable_length_refill_run(42),
                "seed fill" => seed_fill_run(42),
                _ => lexicase_run(Selection::Lexicase, true, 42),
            });
            if got != pin {
                failures.push(format!(
                    "{label}: pool of {n}: got {got:#018x}, pin {pin:#018x}"
                ));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn survivor_ties_thread_count_independent() {
    for name in ["Fitness", "Age", "MuPlusLambda", "MuCommaLambda"] {
        assert_same_on_pools(name, || onemax_survivor_run(survivor_by_name(name), 7));
    }
}

// ─── AOS operator choice and reward order (D-08) ──────────────────────────────

/// A crossover portfolio of three and a mutation portfolio of three, a gate that
/// fails for some couples, and a short reward window so the strategy (not only the
/// uniform exploration phase) picks the operators.
fn aos_run(strategy: genetic_algorithms::aos::AosStrategy, seed: u64) -> u64 {
    let ga = range_base(seed, 30)
        .with_crossover_probability_max(0.8)
        .with_crossover_portfolio(vec![
            Crossover::Uniform,
            Crossover::SinglePoint,
            Crossover::Clone,
        ])
        .with_mutation_portfolio(vec![
            Mutation::Gaussian(GaussianParams { sigma: None }),
            Mutation::Polynomial(PolynomialParams::default()),
            Mutation::Swap,
        ])
        .with_aos_strategy(strategy)
        .with_reward_window(10)
        .with_fitness_fn(sphere);
    run_range(ga)
}

#[test]
fn aos_thread_count_independent() {
    use genetic_algorithms::aos::AosStrategy;
    for name in [
        "probability matching",
        "adaptive pursuit",
        "multi-armed bandit",
    ] {
        let strategy = || match name {
            "probability matching" => AosStrategy::pm_default(),
            "adaptive pursuit" => AosStrategy::ap_default(),
            _ => AosStrategy::mab_default(),
        };
        assert_same_on_pools(name, || aos_run(strategy(), 42));
    }
}

// ─── EdgeRecombination tie-break (D-10) ───────────────────────────────────────

/// A seeded permutation run with EdgeRecombination. Tied adjacency lists are common on
/// a small permutation, so the tie-break order reaches the result.
fn erx_run(seed: u64) -> u64 {
    let alphabet: Vec<i32> = (0..12).collect();
    let mut ga: Ga<UniqueChromosome<i32>> = Ga::new()
        .with_population_size(40)
        .with_chromosome_length(genetic_algorithms::ChromosomeLength::Fixed(12))
        .with_max_generations(10)
        .with_problem_solving(ProblemSolving::Maximization)
        .with_selection_method(Selection::Random)
        .with_crossover_method(Crossover::EdgeRecombination)
        .with_mutation_method(Mutation::Swap)
        .with_survivor_method(Survivor::Fitness)
        .with_initialization_fn(move |_n, _| unique_random_initialization(&alphabet))
        .with_fitness_fn(|dna: &[UniqueGenotype<i32>]| {
            dna.iter()
                .enumerate()
                .filter(|(i, g)| *i as i32 == g.value)
                .count() as f64
        })
        .with_rng_seed(seed)
        .build()
        .expect("GA build should succeed");
    let population = ga.run().expect("GA run should succeed");
    fingerprint(population, |g| g.value as u64)
}

#[test]
fn erx_thread_count_independent() {
    assert_same_on_pools("EdgeRecombination", || erx_run(42));
}

// ─── IslandGa (Plan 94-01) ────────────────────────────────────────────────────

use genetic_algorithms::island::configuration::MigrationPolicy;
use genetic_algorithms::island::topology::MigrationTopology;
use rng_engines::{
    island_engine, island_fingerprint, island_ga_config, island_population_fingerprints,
    island_setup, run_island,
};
use std::ops::ControlFlow;

/// The tracer run: Ring, BestReplaceWorst, one shared configuration.
fn island_tracer_run(seed: u64) -> u64 {
    run_island(island_engine(
        island_setup(MigrationPolicy::BestReplaceWorst, MigrationTopology::Ring),
        vec![island_ga_config(Some(seed))],
    ))
}

#[test]
fn island_thread_count_independent() {
    assert_same_on_pools("IslandGa", || island_tracer_run(42));
    assert_ne!(
        on_pool(4, || island_tracer_run(42)),
        on_pool(4, || island_tracer_run(43)),
        "seed 43 must give a different result than seed 42"
    );
}

/// The callback runs on the legacy path and advances the global counter, which
/// migration must not read.
#[test]
fn island_migration_own_streams() {
    let engine = || {
        island_engine(
            island_setup(
                MigrationPolicy::RandomReplaceRandom,
                MigrationTopology::FullyConnected,
            ),
            vec![island_ga_config(Some(42))],
        )
    };
    let plain = run_island(engine());

    let mut with_callback = engine().build().expect("IslandGa build should succeed");
    let best = with_callback
        .run_with_callback(
            Some(|_: &usize, _: &RangeChromosome<f64>| {
                let _: u64 = genetic_algorithms::rng::make_rng().random();
                ControlFlow::Continue(())
            }),
            1,
        )
        .expect("IslandGa run should succeed");
    assert_eq!(
        plain,
        island_fingerprint(&with_callback, &best),
        "a callback that draws changed the run"
    );
}

#[test]
fn island_migration_policies_thread_count_independent() {
    for policy in [
        MigrationPolicy::BestReplaceWorst,
        MigrationPolicy::RandomReplaceWorst,
        MigrationPolicy::RandomReplaceRandom,
        MigrationPolicy::TournamentMigrant,
    ] {
        for topology in [MigrationTopology::Ring, MigrationTopology::FullyConnected] {
            assert_same_on_pools(&format!("{policy:?}, {topology:?}"), || {
                run_island(island_engine(
                    island_setup(policy, topology.clone()),
                    vec![island_ga_config(Some(42))],
                ))
            });
        }
    }
}

#[test]
fn island_identical_islands_diverge() {
    let mut engine = island_engine(
        island_setup(MigrationPolicy::BestReplaceWorst, MigrationTopology::Ring)
            // No migration in the 12 generations of the run.
            .with_migration_interval(100),
        vec![island_ga_config(Some(42))],
    );
    let assert_distinct = |prints: Vec<u64>, when: &str| {
        assert_eq!(prints.len(), 4);
        for i in 0..prints.len() {
            for j in i + 1..prints.len() {
                assert_ne!(prints[i], prints[j], "{when}: islands {i} and {j}");
            }
        }
    };
    engine.initialize().expect("initialize should succeed");
    assert_distinct(
        island_population_fingerprints(&engine),
        "after initialize()",
    );
    engine.run().expect("IslandGa run should succeed");
    assert_distinct(island_population_fingerprints(&engine), "after run()");
}

#[test]
fn island_mixed_threads_thread_count_independent() {
    let run = |threads: &[usize]| {
        run_island(island_engine(
            island_setup(MigrationPolicy::BestReplaceWorst, MigrationTopology::Ring),
            threads
                .iter()
                .map(|&t| island_ga_config(Some(42)).with_threads(t))
                .collect(),
        ))
    };
    let reference = on_pool(1, || run(&[1]));
    assert_eq!(reference, on_pool(4, || run(&[4])), "4 threads on pool 4");
    for pool in [1, 4] {
        assert_eq!(
            reference,
            on_pool(pool, || run(&[1, 4, 2, 8])),
            "mixed threads on pool {pool}"
        );
    }
}

#[test]
fn island_seed_comes_from_island_zero() {
    let run = |seeds: [Option<u64>; 4]| {
        run_island(island_engine(
            island_setup(MigrationPolicy::BestReplaceWorst, MigrationTopology::Ring),
            seeds.into_iter().map(island_ga_config).collect(),
        ))
    };
    assert_eq!(
        run([Some(42), Some(7), Some(8), Some(9)]),
        run([Some(42); 4]),
        "the seeds of islands 1 to 3 must be ignored"
    );
    let unseeded = [None, Some(7), Some(7), Some(7)];
    assert_ne!(
        run(unseeded),
        run(unseeded),
        "with no seed on island 0 the run must be unseeded"
    );
}

// ─── NSGA-II (Plan 94-03) ────────────────────────────────────────────────────

/// Population 60 gives a merged population of 120, where the non-dominated sort
/// runs in parallel.
#[test]
fn nsga2_thread_count_independent() {
    let run = |population: usize, seed: u64| {
        rng_engines::run_nsga2(rng_engines::nsga2_engine(population, Some(seed)))
    };
    for population in [24, 60] {
        assert_same_on_pools(&format!("Nsga2Ga, population {population}"), || {
            run(population, 42)
        });
    }
    assert_ne!(
        on_pool(4, || run(24, 42)),
        on_pool(4, || run(24, 43)),
        "seed 43 must give a different result than seed 42"
    );
}

#[test]
fn island_nsga2_thread_count_independent() {
    let run =
        |seed: u64| rng_engines::run_island_nsga2(rng_engines::island_nsga2_engine(Some(seed)));
    assert_same_on_pools("IslandNsga2Ga", || run(42));
    assert_ne!(
        on_pool(4, || run(42)),
        on_pool(4, || run(43)),
        "seed 43 must give a different result than seed 42"
    );
}
