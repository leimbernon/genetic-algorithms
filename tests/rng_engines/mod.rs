//! Shared engine fixtures of the determinism and isolation binaries (Phase 94).

use genetic_algorithms::chromosomes::Range as RangeChromosome;
use genetic_algorithms::configuration::{GaConfiguration, ProblemSolving};
use genetic_algorithms::genotypes::Binary as BinaryGene;
use genetic_algorithms::genotypes::Range as RangeGene;
use genetic_algorithms::initializers::{binary_random_initialization, range_random_initialization};
use genetic_algorithms::island::configuration::{IslandConfiguration, MigrationPolicy};
use genetic_algorithms::island::nsga2::IslandNsga2Ga;
use genetic_algorithms::island::topology::MigrationTopology;
use genetic_algorithms::island::IslandGa;
use genetic_algorithms::nsga2::configuration::Nsga2Configuration;
use genetic_algorithms::nsga2::Nsga2Ga;
use genetic_algorithms::operations::{Crossover, GaussianParams, Mutation, Selection, Survivor};
use genetic_algorithms::traits::{
    ChromosomeT, ConfigurationT, CrossoverConfig, LinearChromosome, MutationConfig,
    SelectionConfig, StoppingConfig, VectorFitness,
};
use rand::Rng;
use std::borrow::Cow;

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

// ─── NSGA-II ──────────────────────────────────────────────────────────────────

/// Two-objective binary chromosome: the ones in each DNA half, each plus one draw
/// from `rng::make_rng()`, so a fitness evaluated outside its work item stream
/// changes the front.
#[derive(Debug, Clone, Default)]
pub struct NoisyMoChromosome {
    dna: Vec<BinaryGene>,
    fitness: f64,
    fitness_values: Vec<f64>,
}

impl ChromosomeT for NoisyMoChromosome {
    type Gene = BinaryGene;
    fn fitness(&self) -> f64 {
        self.fitness
    }
    fn set_fitness(&mut self, v: f64) -> &mut Self {
        self.fitness = v;
        self
    }
    fn set_age(&mut self, _: usize) -> &mut Self {
        self
    }
    fn age(&self) -> usize {
        0
    }
    fn calculate_fitness(&mut self) {
        let noise = || 1e-3 * genetic_algorithms::rng::make_rng().random::<f64>();
        let half = self.dna.len() / 2;
        let first = self.dna[..half].iter().filter(|g| g.value).count() as f64 + noise();
        let second = self.dna[half..].iter().filter(|g| g.value).count() as f64 + noise();
        self.fitness_values = vec![first, second];
        self.fitness = first + second;
    }
}
impl LinearChromosome for NoisyMoChromosome {
    fn dna(&self) -> &[Self::Gene] {
        &self.dna
    }
    fn dna_mut(&mut self) -> &mut [Self::Gene] {
        &mut self.dna
    }
    fn set_dna<'a>(&mut self, dna: Cow<'a, [Self::Gene]>) -> &mut Self {
        self.dna = dna.into_owned();
        self
    }
    fn set_fitness_fn<F>(&mut self, _: F) -> &mut Self
    where
        F: Fn(&[Self::Gene]) -> f64 + Send + Sync + 'static,
    {
        self
    }
}
impl VectorFitness for NoisyMoChromosome {
    fn fitness_values(&self) -> &[f64] {
        &self.fitness_values
    }
    fn set_fitness_values(&mut self, v: Vec<f64>) {
        self.fitness_values = v;
    }
}
impl genetic_algorithms::operations::mutation::ValueMutable for NoisyMoChromosome {}
impl genetic_algorithms::traits::OperatorCompat for NoisyMoChromosome {}
impl genetic_algorithms::traits::RealValuedMutation for NoisyMoChromosome {}

fn mo_ga_config(seed: Option<u64>) -> GaConfiguration {
    let config = GaConfiguration::new()
        .with_chromosome_length(genetic_algorithms::ChromosomeLength::Fixed(16))
        .with_crossover_method(Crossover::Uniform)
        .with_mutation_method(Mutation::BitFlip);
    match seed {
        Some(s) => config.with_rng_seed(s),
        None => config,
    }
}

fn mo_config(population: usize) -> Nsga2Configuration {
    Nsga2Configuration::new()
        .with_num_objectives(2)
        .with_population_size(population)
        .with_max_generations(10)
}

pub fn nsga2_engine(population: usize, seed: Option<u64>) -> Nsga2Ga<NoisyMoChromosome> {
    Nsga2Ga::<NoisyMoChromosome>::new(mo_config(population), mo_ga_config(seed))
        .with_initialization_fn(binary_random_initialization)
}

/// Objective bits, then gene values, of every individual in front order.
pub fn front_fingerprint<'a>(
    individuals: impl Iterator<Item = (&'a [f64], &'a NoisyMoChromosome)>,
) -> u64 {
    individuals.fold(FNV_OFFSET, |h, (objectives, chromosome)| {
        let h = objectives.iter().fold(h, |h, o| fnv1a(h, o.to_bits()));
        chromosome
            .dna()
            .iter()
            .fold(h, |h, g| fnv1a(h, u64::from(g.value)))
    })
}

/// Runs and fingerprints the returned front.
pub fn run_nsga2(mut engine: Nsga2Ga<NoisyMoChromosome>) -> u64 {
    let front = engine.run().expect("Nsga2Ga run should succeed");
    front_fingerprint(
        front
            .individuals
            .iter()
            .map(|i| (i.objectives.as_slice(), &i.chromosome)),
    )
}

/// Three islands of 16, migration of 2 individuals every 3 generations.
pub fn island_nsga2_engine(seed: Option<u64>) -> IslandNsga2Ga<NoisyMoChromosome> {
    let island_config = IslandConfiguration::new()
        .with_num_islands(3)
        .with_migration_interval(3)
        .with_migration_count(2);
    IslandNsga2Ga::<NoisyMoChromosome>::new(island_config, mo_config(16), mo_ga_config(seed))
        .with_initialization_fn(binary_random_initialization)
}

/// Objective bits, then gene values, of every individual of every island in order.
pub fn island_nsga2_fingerprint(engine: &IslandNsga2Ga<NoisyMoChromosome>) -> u64 {
    front_fingerprint(
        engine
            .islands
            .iter()
            .flatten()
            .map(|i| (i.objectives.as_slice(), &i.chromosome)),
    )
}

/// Runs and fingerprints every island.
pub fn run_island_nsga2(mut engine: IslandNsga2Ga<NoisyMoChromosome>) -> u64 {
    engine.run().expect("IslandNsga2Ga run should succeed");
    island_nsga2_fingerprint(&engine)
}
