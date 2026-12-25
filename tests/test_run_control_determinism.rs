//! Seeded output of the three island and NSGA-II engines, pinned bit for bit.
//!
//! # What is checked
//!
//! For `IslandGa`, `Nsga2Ga` and `IslandNsga2Ga`, run control must not change a seeded
//! result: a callback that always continues, a `run_with_callback(None, 0)` and an
//! unreached time limit must give the same bits as `run()`, and `run()` must give the
//! pinned bits below.
//!
//! # The pins after Phase 94
//!
//! In Phase 94 these engines moved to per-run streams and began to apply their seed
//! before the initial population (`Nsga2Ga` already did). A seeded run of each now gives
//! the same result at any thread count, so a change in any pin that no release announces
//! is a bug.
//!
//! Only `PIN_ISLAND_NSGA2` was re-pinned in Phase 94. `PIN_ISLAND_GA` and `PIN_NSGA2`
//! did not move, because their pin problems end at the optimum: the `IslandGa` best is
//! all ones, and the `Nsga2Ga` front is 12 copies of the all-zeros individual. Those two
//! move only when a change also stops a run from converging. `PIN_ISLAND_GA_NOISY`,
//! `PIN_NSGA2_NOISY` and `PIN_ISLAND_NSGA2_NOISY` cover the draws: their fitness adds a
//! random draw, so the result changes whenever the streams do. `PIN_ISLAND_NSGA2_NOISY`
//! is the one that covers the streams of the initial evaluation of `IslandNsga2Ga`.
//!
//! `PINS_ISLAND_MIGRATION` covers the migration draws: one value for each policy that
//! draws (`RandomReplaceWorst`, `TournamentMigrant` and `RandomReplaceRandom`), from four
//! islands on a fully connected topology, each value hashing every individual of every
//! island. `BestReplaceWorst` never draws, so no pin can show a change in its draws; it is
//! the policy behind the island pins above. `IslandNsga2Ga` migrates without drawing
//! (`migrate_pareto`), so it has no migration pin.
//!
//! All of these `_NOISY` and migration values are pinned on 64-bit targets only, where
//! `SmallRng` is the same generator.
//!
//! # Why a dedicated test binary
//!
//! `src/rng.rs` keeps its global seed and counter in process-global atomics, and every
//! engine run sets them. A binary with exactly one test function keeps any other test
//! from interfering; do not fold this file into an aggregator such as
//! `tests/test_engines.rs`.

use std::borrow::Cow;
use std::ops::ControlFlow;

use genetic_algorithms::chromosomes::Binary as BinaryChromosome;
use genetic_algorithms::configuration::{GaConfiguration, ProblemSolving};
use genetic_algorithms::ga::TerminationCause;
use genetic_algorithms::genotypes::Binary as BinaryGene;
use genetic_algorithms::initializers::binary_random_initialization;
use genetic_algorithms::island::configuration::IslandConfiguration;
#[cfg(target_pointer_width = "64")]
use genetic_algorithms::island::configuration::MigrationPolicy;
use genetic_algorithms::island::nsga2::IslandNsga2Ga;
#[cfg(target_pointer_width = "64")]
use genetic_algorithms::island::topology::MigrationTopology;
use genetic_algorithms::island::IslandGa;
use genetic_algorithms::multi_objective::pareto::ParetoIndividual as MoParetoIndividual;
use genetic_algorithms::nsga2::configuration::Nsga2Configuration;
use genetic_algorithms::nsga2::pareto::ParetoIndividual as IslandParetoIndividual;
use genetic_algorithms::nsga2::Nsga2Ga;
use genetic_algorithms::operations::{Crossover, Mutation, Selection, Survivor};
use genetic_algorithms::traits::{
    ChromosomeT, ConfigurationT, CrossoverConfig, LinearChromosome, MutationConfig,
    SelectionConfig, StoppingConfig, VectorFitness,
};

// The island setup and the noisy NSGA-II fixtures of the determinism binary.
#[cfg(target_pointer_width = "64")]
#[allow(dead_code)]
mod rng_engines;

const SEED: u64 = 42;

/// Seeded `run()` fingerprints. The sequential build (`--no-default-features`) gives the
/// same values. `PIN_ISLAND_GA` and `PIN_NSGA2` date from c886516;
/// `PIN_ISLAND_NSGA2` was re-pinned in Phase 94. See the module comment for what each
/// value can detect. The `_NOISY` values of `IslandGa` and `Nsga2Ga` date from the Phase 94
/// gap closure; `PIN_ISLAND_NSGA2_NOISY` and `PINS_ISLAND_MIGRATION` date from Phase 97 and
/// were captured on the code before the refactor of the same phase.
const PIN_ISLAND_GA: u64 = 0xaad0513c9bbea7d5;
const PIN_NSGA2: u64 = 0x40afc6ef52734a25;
const PIN_ISLAND_NSGA2: u64 = 0xd3f7ec18a0f85725;
#[cfg(target_pointer_width = "64")]
const PIN_ISLAND_GA_NOISY: u64 = 0xcecf62896973d8e2;
#[cfg(target_pointer_width = "64")]
const PIN_NSGA2_NOISY: u64 = 0x8276af788e2e4d9c;
#[cfg(target_pointer_width = "64")]
const PIN_ISLAND_NSGA2_NOISY: u64 = 0xf78560e0a90c8a08;
/// One value per migration policy that draws. `BestReplaceWorst` never draws, and it is
/// the policy behind the island pins above.
#[cfg(target_pointer_width = "64")]
const PINS_ISLAND_MIGRATION: [(MigrationPolicy, u64); 3] = [
    (MigrationPolicy::RandomReplaceWorst, 0x2c24021c327a4f07),
    (MigrationPolicy::TournamentMigrant, 0xaf0f204af66b0415),
    (MigrationPolicy::RandomReplaceRandom, 0xe276aa54b2624dc5),
];
const ISLAND_GENERATIONS: usize = 12;

/// Two-objective binary chromosome: the ones in the first half and the ones in the
/// second half of the DNA, so the population has several fronts.
#[derive(Debug, Clone, Default)]
struct MoBinaryChromosome {
    dna: Vec<BinaryGene>,
    fitness: f64,
    fitness_values: Vec<f64>,
}

impl ChromosomeT for MoBinaryChromosome {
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
        let half = self.dna.len() / 2;
        let first = self.dna[..half].iter().filter(|g| g.value).count() as f64;
        let second = self.dna[half..].iter().filter(|g| g.value).count() as f64;
        self.fitness_values = vec![first, second];
        self.fitness = first + second;
    }
}
impl LinearChromosome for MoBinaryChromosome {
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
impl VectorFitness for MoBinaryChromosome {
    fn fitness_values(&self) -> &[f64] {
        &self.fitness_values
    }
    fn set_fitness_values(&mut self, v: Vec<f64>) {
        self.fitness_values = v;
    }
}
impl genetic_algorithms::operations::mutation::ValueMutable for MoBinaryChromosome {}
impl genetic_algorithms::traits::OperatorCompat for MoBinaryChromosome {}
impl genetic_algorithms::traits::RealValuedMutation for MoBinaryChromosome {}

/// FNV-1a over 64-bit words.
fn fnv(words: impl IntoIterator<Item = u64>) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for w in words {
        for b in w.to_le_bytes() {
            h ^= u64::from(b);
            h = h.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
    h
}

fn island_fingerprint(best: &BinaryChromosome) -> u64 {
    fnv(best
        .dna()
        .iter()
        .map(|g| u64::from(g.value))
        .chain(std::iter::once(best.fitness().to_bits())))
}

/// Objective bits and DNA of every individual, in order. `Nsga2Ga` and
/// `IslandNsga2Ga` return two different `ParetoFront` types, so this takes the pairs.
fn front_fingerprint<'a>(
    individuals: impl Iterator<Item = (&'a [f64], &'a MoBinaryChromosome)>,
) -> u64 {
    fnv(individuals.flat_map(|(objectives, chromosome)| {
        objectives
            .iter()
            .map(|o| o.to_bits())
            .chain(chromosome.dna().iter().map(|g| u64::from(g.value)))
            .collect::<Vec<_>>()
    }))
}

/// Runs `f` on a one-thread pool. The pool is kept only so that the run layout is the same
/// as when the values were first captured; the result no longer depends on it. The same
/// holds for the `rng::set_seed` calls before each run, since every engine here applies
/// the seed of its configuration when a run starts.
fn on_one_thread<R: Send>(f: impl FnOnce() -> R + Send) -> R {
    #[cfg(feature = "parallel")]
    {
        rayon::ThreadPoolBuilder::new()
            .num_threads(1)
            .build()
            .expect("one-thread pool")
            .install(f)
    }
    #[cfg(not(feature = "parallel"))]
    {
        f()
    }
}

fn island_ga_config() -> GaConfiguration {
    GaConfiguration::new()
        .with_population_size(12)
        .with_chromosome_length(genetic_algorithms::ChromosomeLength::Fixed(16))
        .with_number_of_couples(6)
        .with_max_generations(ISLAND_GENERATIONS)
        .with_selection_method(Selection::Tournament)
        .with_crossover_method(Crossover::Uniform)
        .with_mutation_method(Mutation::BitFlip)
        .with_survivor_method(Survivor::Fitness)
        .with_problem_solving(ProblemSolving::Maximization)
        .with_rng_seed(SEED)
}

fn island_engine() -> IslandGa<BinaryChromosome> {
    island_engine_with(island_ga_config())
}

fn island_engine_with(ga_config: GaConfiguration) -> IslandGa<BinaryChromosome> {
    let island_config = IslandConfiguration::new()
        .with_num_islands(2)
        .with_migration_interval(3)
        .with_migration_count(2);
    IslandGa::<BinaryChromosome>::new(island_config, ga_config)
        .with_initialization_fn(binary_random_initialization)
        .with_fitness_fn(|dna: &[BinaryGene]| dna.iter().filter(|g| g.value).count() as f64)
}

/// The ways to run the island engine that must all give the bits of `run()`.
#[derive(Clone, Copy)]
enum IslandVariant {
    /// `run_with_callback(None, 0)`.
    NoCallback,
    /// A callback that always continues, called every `n` generations.
    AlwaysContinue(usize),
    /// `run()` with a time limit that is never reached.
    UnreachedLimit,
}

/// Fingerprint, cause and generation count of one seeded run of `variant`.
fn run_island_variant(variant: IslandVariant) -> (u64, TerminationCause, usize) {
    genetic_algorithms::rng::set_seed(Some(SEED));
    let mut engine = match variant {
        IslandVariant::UnreachedLimit => {
            island_engine_with(island_ga_config().with_max_duration_secs(3600.0))
        }
        _ => island_engine(),
    };
    let best = match variant {
        IslandVariant::NoCallback => {
            engine.run_with_callback(None::<fn(&usize, &BinaryChromosome) -> ControlFlow<()>>, 0)
        }
        IslandVariant::AlwaysContinue(every) => engine.run_with_callback(
            Some(|_: &usize, _: &BinaryChromosome| ControlFlow::Continue(())),
            every,
        ),
        IslandVariant::UnreachedLimit => engine.run(),
    }
    .expect("IslandGa run");
    (
        island_fingerprint(&best),
        engine.termination_cause(),
        engine.generations_evolved(),
    )
}

fn mo_ga_config() -> GaConfiguration {
    GaConfiguration::new()
        .with_chromosome_length(genetic_algorithms::ChromosomeLength::Fixed(16))
        .with_crossover_method(Crossover::Uniform)
        .with_mutation_method(Mutation::BitFlip)
        .with_rng_seed(SEED)
}

fn mo_config() -> Nsga2Configuration {
    Nsga2Configuration::new()
        .with_num_objectives(2)
        .with_population_size(12)
        .with_max_generations(10)
}

fn run_island() -> u64 {
    genetic_algorithms::rng::set_seed(Some(SEED));
    let best = island_engine().run().expect("IslandGa run");
    island_fingerprint(&best)
}

/// The number of ones plus one draw, so the result depends on the streams.
#[cfg(target_pointer_width = "64")]
fn noisy_ones(dna: &[BinaryGene]) -> f64 {
    use rand::Rng;
    let ones = dna.iter().filter(|g| g.value).count() as f64;
    ones + 1e-3 * genetic_algorithms::rng::make_rng().random::<f64>()
}

/// `IslandGa` with a draw in the fitness, so the result depends on the streams.
#[cfg(target_pointer_width = "64")]
fn run_island_noisy() -> u64 {
    let best = island_engine()
        .with_fitness_fn(noisy_ones)
        .run()
        .expect("IslandGa run");
    island_fingerprint(&best)
}

/// One seeded `IslandGa` run of four islands under `policy` and a fully connected
/// topology, with the noisy fitness. The value hashes the DNA and the fitness of every
/// individual of every island, in island order and then individual order, so a change in
/// the migration draws of any source island shows (the other pins hash only the best).
#[cfg(target_pointer_width = "64")]
fn run_island_migration(policy: MigrationPolicy) -> u64 {
    let mut engine = IslandGa::<BinaryChromosome>::new(
        rng_engines::island_setup(policy, MigrationTopology::FullyConnected),
        island_ga_config(),
    )
    .with_initialization_fn(binary_random_initialization)
    .with_fitness_fn(noisy_ones);
    engine.run().expect("IslandGa run");
    fnv(engine
        .islands
        .iter()
        .flat_map(|island| &island.chromosomes)
        .map(island_fingerprint))
}

/// The ways to run an NSGA-II engine that must all give the bits of `run()`.
#[derive(Clone, Copy)]
enum MoVariant {
    /// `run_with_callback(None, 0)`.
    NoCallback,
    /// A callback that always continues, called every `n` generations.
    AlwaysContinue(usize),
    /// `run()` with a time limit that is never reached.
    UnreachedLimit,
}

const MO_VARIANTS: [MoVariant; 4] = [
    MoVariant::NoCallback,
    MoVariant::AlwaysContinue(1),
    MoVariant::AlwaysContinue(3),
    MoVariant::UnreachedLimit,
];

fn nsga2_engine() -> Nsga2Ga<MoBinaryChromosome> {
    Nsga2Ga::<MoBinaryChromosome>::new(mo_config(), mo_ga_config())
        .with_initialization_fn(binary_random_initialization)
}

/// Fingerprint, cause and generation count of one seeded `Nsga2Ga` run of `variant`.
fn run_nsga2_variant(variant: MoVariant) -> (u64, TerminationCause, usize) {
    genetic_algorithms::rng::set_seed(Some(SEED));
    let outcome = match variant {
        MoVariant::NoCallback => nsga2_engine().run_with_callback(
            None::<fn(&usize, &[MoParetoIndividual<MoBinaryChromosome>]) -> ControlFlow<()>>,
            0,
        ),
        MoVariant::AlwaysContinue(every) => nsga2_engine().run_with_callback(
            Some(|_: &usize, _: &[MoParetoIndividual<MoBinaryChromosome>]| {
                ControlFlow::Continue(())
            }),
            every,
        ),
        MoVariant::UnreachedLimit => {
            let front = nsga2_engine()
                .with_max_duration_secs(3600.0)
                .run()
                .expect("Nsga2Ga run");
            return (
                front_fingerprint(
                    front
                        .individuals
                        .iter()
                        .map(|i| (i.objectives.as_slice(), &i.chromosome)),
                ),
                TerminationCause::GenerationLimitReached,
                mo_config().max_generations,
            );
        }
    }
    .expect("Nsga2Ga run");
    let (cause, generations) = (outcome.termination_cause(), outcome.generations_evolved());
    let front = outcome.into_front();
    (
        front_fingerprint(
            front
                .individuals
                .iter()
                .map(|i| (i.objectives.as_slice(), &i.chromosome)),
        ),
        cause,
        generations,
    )
}

fn island_nsga2_engine() -> IslandNsga2Ga<MoBinaryChromosome> {
    let island_config = IslandConfiguration::new()
        .with_num_islands(2)
        .with_migration_interval(3)
        .with_migration_count(2);
    IslandNsga2Ga::<MoBinaryChromosome>::new(island_config, mo_config(), mo_ga_config())
        .with_initialization_fn(binary_random_initialization)
}

/// Fingerprint, cause and generation count of one seeded `IslandNsga2Ga` run of `variant`.
fn run_island_nsga2_variant(variant: MoVariant) -> (u64, TerminationCause, usize) {
    genetic_algorithms::rng::set_seed(Some(SEED));
    let outcome = match variant {
        MoVariant::NoCallback => island_nsga2_engine().run_with_callback(
            None::<fn(&usize, &[IslandParetoIndividual<MoBinaryChromosome>]) -> ControlFlow<()>>,
            0,
        ),
        MoVariant::AlwaysContinue(every) => island_nsga2_engine().run_with_callback(
            Some(
                |_: &usize, _: &[IslandParetoIndividual<MoBinaryChromosome>]| {
                    ControlFlow::Continue(())
                },
            ),
            every,
        ),
        MoVariant::UnreachedLimit => {
            let front = island_nsga2_engine()
                .with_max_duration_secs(3600.0)
                .run()
                .expect("IslandNsga2Ga run");
            return (
                front_fingerprint(
                    front
                        .individuals
                        .iter()
                        .map(|i| (i.objectives.as_slice(), &i.chromosome)),
                ),
                TerminationCause::GenerationLimitReached,
                mo_config().max_generations,
            );
        }
    }
    .expect("IslandNsga2Ga run");
    let (cause, generations) = (outcome.termination_cause(), outcome.generations_evolved());
    let front = outcome.into_front();
    (
        front_fingerprint(
            front
                .individuals
                .iter()
                .map(|i| (i.objectives.as_slice(), &i.chromosome)),
        ),
        cause,
        generations,
    )
}

fn run_nsga2() -> u64 {
    genetic_algorithms::rng::set_seed(Some(SEED));
    let front = Nsga2Ga::<MoBinaryChromosome>::new(mo_config(), mo_ga_config())
        .with_initialization_fn(binary_random_initialization)
        .run()
        .expect("Nsga2Ga run");
    front_fingerprint(
        front
            .individuals
            .iter()
            .map(|i| (i.objectives.as_slice(), &i.chromosome)),
    )
}

fn run_island_nsga2() -> u64 {
    genetic_algorithms::rng::set_seed(Some(SEED));
    let island_config = IslandConfiguration::new()
        .with_num_islands(2)
        .with_migration_interval(3)
        .with_migration_count(2);
    let front =
        IslandNsga2Ga::<MoBinaryChromosome>::new(island_config, mo_config(), mo_ga_config())
            .with_initialization_fn(binary_random_initialization)
            .run()
            .expect("IslandNsga2Ga run");
    front_fingerprint(
        front
            .individuals
            .iter()
            .map(|i| (i.objectives.as_slice(), &i.chromosome)),
    )
}

#[test]
fn seeded_output_is_unchanged_by_run_control() {
    assert_eq!(
        on_one_thread(run_island),
        PIN_ISLAND_GA,
        "IslandGa::run changed its seeded output"
    );
    for variant in [
        IslandVariant::NoCallback,
        IslandVariant::AlwaysContinue(1),
        IslandVariant::AlwaysContinue(3),
        IslandVariant::UnreachedLimit,
    ] {
        let (fingerprint, cause, generations) = on_one_thread(move || run_island_variant(variant));
        assert_eq!(
            fingerprint, PIN_ISLAND_GA,
            "an IslandGa variant changed the bits"
        );
        assert_eq!(cause, TerminationCause::GenerationLimitReached);
        assert_eq!(generations, ISLAND_GENERATIONS);
    }
    assert_eq!(
        on_one_thread(run_nsga2),
        PIN_NSGA2,
        "Nsga2Ga::run changed its seeded output"
    );
    assert_eq!(
        on_one_thread(run_island_nsga2),
        PIN_ISLAND_NSGA2,
        "IslandNsga2Ga::run changed its seeded output"
    );
    for variant in MO_VARIANTS {
        let (fingerprint, cause, generations) = on_one_thread(move || run_nsga2_variant(variant));
        assert_eq!(
            fingerprint, PIN_NSGA2,
            "an Nsga2Ga variant changed the bits"
        );
        assert_eq!(cause, TerminationCause::GenerationLimitReached);
        assert_eq!(generations, mo_config().max_generations);
    }
    for variant in MO_VARIANTS {
        let (fingerprint, cause, generations) =
            on_one_thread(move || run_island_nsga2_variant(variant));
        assert_eq!(
            fingerprint, PIN_ISLAND_NSGA2,
            "an IslandNsga2Ga variant changed the bits"
        );
        assert_eq!(cause, TerminationCause::GenerationLimitReached);
        assert_eq!(generations, mo_config().max_generations);
    }
    #[cfg(target_pointer_width = "64")]
    {
        assert_eq!(
            on_one_thread(run_island_noisy),
            PIN_ISLAND_GA_NOISY,
            "IslandGa::run changed its seeded draws"
        );
        assert_eq!(
            on_one_thread(|| rng_engines::run_nsga2(rng_engines::nsga2_engine(12, Some(SEED)))),
            PIN_NSGA2_NOISY,
            "Nsga2Ga::run changed its seeded draws"
        );
        assert_eq!(
            on_one_thread(
                || rng_engines::run_island_nsga2(rng_engines::island_nsga2_engine(Some(SEED)))
            ),
            PIN_ISLAND_NSGA2_NOISY,
            "IslandNsga2Ga::run changed its seeded draws"
        );
        for (policy, pin) in PINS_ISLAND_MIGRATION {
            assert_eq!(
                on_one_thread(move || run_island_migration(policy)),
                pin,
                "{policy:?}: IslandGa changed its seeded migration draws"
            );
        }
    }
}
