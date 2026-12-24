//! Shared engine fixtures of the determinism and isolation binaries (Phase 94).

use genetic_algorithms::chromosomes::Range as RangeChromosome;
use genetic_algorithms::configuration::{GaConfiguration, ProblemSolving};
use genetic_algorithms::genotypes::Range as RangeGene;
use genetic_algorithms::initializers::range_random_initialization;
use genetic_algorithms::island::configuration::{IslandConfiguration, MigrationPolicy};
use genetic_algorithms::island::topology::MigrationTopology;
use genetic_algorithms::island::IslandGa;
use genetic_algorithms::operations::{Crossover, GaussianParams, Mutation, Selection, Survivor};
use genetic_algorithms::traits::{
    ChromosomeT, ConfigurationT, CrossoverConfig, LinearChromosome, MutationConfig,
    SelectionConfig, StoppingConfig,
};
use rand::Rng;

const FNV_OFFSET: u64 = 0xcbf29ce484222325;

fn fnv1a(h: u64, x: u64) -> u64 {
    (h ^ x).wrapping_mul(0x100000001b3)
}

/// Gene bits, then fitness bits.
fn hash_chromosome(mut h: u64, c: &RangeChromosome<f64>) -> u64 {
    for g in c.dna() {
        h = fnv1a(h, g.value().to_bits());
    }
    fnv1a(h, c.fitness().to_bits())
}

/// Sphere plus one draw from `rng::make_rng()`, so a fitness evaluated outside its
/// work item stream changes the result.
pub fn noisy_sphere(dna: &[RangeGene<f64>]) -> f64 {
    let sphere: f64 = dna.iter().map(|g| g.value() * g.value()).sum();
    sphere + 1e-3 * genetic_algorithms::rng::make_rng().random::<f64>()
}

pub fn island_ga_config(seed: Option<u64>) -> GaConfiguration {
    let config = GaConfiguration::new()
        .with_population_size(20)
        .with_chromosome_length(genetic_algorithms::ChromosomeLength::Fixed(8))
        .with_number_of_couples(10)
        .with_max_generations(12)
        .with_selection_method(Selection::Tournament)
        .with_crossover_method(Crossover::Uniform)
        .with_mutation_method(Mutation::Gaussian(GaussianParams { sigma: None }))
        .with_survivor_method(Survivor::Fitness)
        .with_problem_solving(ProblemSolving::Minimization);
    match seed {
        Some(s) => config.with_rng_seed(s),
        None => config,
    }
}

/// Four islands, migration of 2 individuals every 3 generations.
pub fn island_setup(policy: MigrationPolicy, topology: MigrationTopology) -> IslandConfiguration {
    IslandConfiguration::new()
        .with_num_islands(4)
        .with_migration_interval(3)
        .with_migration_count(2)
        .with_migration_policy(policy)
        .with_topology(topology)
}

pub fn island_engine(
    island_config: IslandConfiguration,
    configs: Vec<GaConfiguration>,
) -> IslandGa<RangeChromosome<f64>> {
    IslandGa::<RangeChromosome<f64>>::with_heterogeneous_configs(island_config, configs)
        .with_alleles(vec![RangeGene::new(0, vec![(-5.0_f64, 5.0_f64)], 0.0)])
        .with_initialization_fn(range_random_initialization::<f64>)
        .with_fitness_fn(noisy_sphere)
}

/// Every chromosome of every island in order, then the best chromosome.
pub fn island_fingerprint(
    engine: &IslandGa<RangeChromosome<f64>>,
    best: &RangeChromosome<f64>,
) -> u64 {
    let islands = engine
        .islands
        .iter()
        .flat_map(|island| &island.chromosomes)
        .fold(FNV_OFFSET, hash_chromosome);
    hash_chromosome(islands, best)
}

/// One fingerprint per island.
pub fn island_population_fingerprints(engine: &IslandGa<RangeChromosome<f64>>) -> Vec<u64> {
    engine
        .islands
        .iter()
        .map(|island| island.chromosomes.iter().fold(FNV_OFFSET, hash_chromosome))
        .collect()
}

/// Builds, runs and fingerprints.
pub fn run_island(engine: IslandGa<RangeChromosome<f64>>) -> u64 {
    let mut engine = engine.build().expect("IslandGa build should succeed");
    let best = engine.run().expect("IslandGa run should succeed");
    island_fingerprint(&engine, &best)
}
