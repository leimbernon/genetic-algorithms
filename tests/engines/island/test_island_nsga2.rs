use genetic_algorithms::chromosomes::Binary;
use genetic_algorithms::configuration::GaConfiguration;
use genetic_algorithms::island::configuration::IslandConfiguration;
use genetic_algorithms::island::nsga2::{binary_tournament, IslandNsga2Ga};
use genetic_algorithms::nsga2::configuration::Nsga2Configuration;
use genetic_algorithms::nsga2::pareto::ParetoIndividual;
use genetic_algorithms::traits::{ChromosomeT, LinearChromosome};
use std::borrow::Cow;

#[test]
fn test_island_nsga2_validate_zero_islands() {
    let island_config = IslandConfiguration::new().with_num_islands(0);
    let nsga2_config = Nsga2Configuration::new().with_num_objectives(2);
    let ga_config = GaConfiguration::default();
    let ga = IslandNsga2Ga::<Binary>::new(island_config, nsga2_config, ga_config)
        .with_initialization_fn(|_, _| vec![]);

    assert!(ga.validate().is_err());
}

#[test]
fn test_island_nsga2_validate_zero_objectives() {
    let island_config = IslandConfiguration::new().with_num_islands(2);
    let nsga2_config = Nsga2Configuration::new().with_num_objectives(0);
    let ga_config = GaConfiguration::default();
    let ga = IslandNsga2Ga::<Binary>::new(island_config, nsga2_config, ga_config)
        .with_initialization_fn(|_, _| vec![]);

    assert!(ga.validate().is_err());
}

#[test]
fn test_island_nsga2_validate_no_init_fn() {
    let island_config = IslandConfiguration::new().with_num_islands(2);
    let nsga2_config = Nsga2Configuration::new().with_num_objectives(2);
    let ga_config = GaConfiguration::default();
    let ga = IslandNsga2Ga::<Binary>::new(island_config, nsga2_config, ga_config);

    assert!(ga.validate().is_err());
}

#[test]
fn test_island_nsga2_validate_migration_count_exceeds_pop() {
    let island_config = IslandConfiguration::new()
        .with_num_islands(2)
        .with_migration_count(200);
    let nsga2_config = Nsga2Configuration::new()
        .with_num_objectives(2)
        .with_population_size(100);
    let ga_config = GaConfiguration::default();
    let ga = IslandNsga2Ga::<Binary>::new(island_config, nsga2_config, ga_config)
        .with_initialization_fn(|_, _| vec![]);

    assert!(ga.validate().is_err());
}

#[test]
fn test_island_nsga2_validate_ok() {
    let island_config = IslandConfiguration::new()
        .with_num_islands(2)
        .with_migration_count(2);
    let nsga2_config = Nsga2Configuration::new()
        .with_num_objectives(2)
        .with_population_size(20);
    let ga_config = GaConfiguration::default();
    let ga = IslandNsga2Ga::<Binary>::new(island_config, nsga2_config, ga_config)
        .with_initialization_fn(|_, _| vec![]);

    assert!(ga.validate().is_ok());
}

#[test]
fn test_island_nsga2_build_ok() {
    let island_config = IslandConfiguration::new()
        .with_num_islands(2)
        .with_migration_count(2);
    let nsga2_config = Nsga2Configuration::new()
        .with_num_objectives(2)
        .with_population_size(20);
    let ga_config = GaConfiguration::default();
    let result = IslandNsga2Ga::<Binary>::new(island_config, nsga2_config, ga_config)
        .with_initialization_fn(|_, _| vec![])
        .build();

    assert!(result.is_ok());
}

#[test]
fn test_island_nsga2_build_fails_invalid() {
    let island_config = IslandConfiguration::new().with_num_islands(0);
    let nsga2_config = Nsga2Configuration::new();
    let ga_config = GaConfiguration::default();
    let result = IslandNsga2Ga::<Binary>::new(island_config, nsga2_config, ga_config).build();

    assert!(result.is_err());
}

#[test]
fn test_binary_tournament_prefers_lower_rank() {
    #[derive(Debug, Clone, Default)]
    struct SimpleChrom {
        dna: Vec<genetic_algorithms::genotypes::Binary>,
    }

    impl ChromosomeT for SimpleChrom {
        type Gene = genetic_algorithms::genotypes::Binary;
        fn calculate_fitness(&mut self) {}
        fn fitness(&self) -> f64 {
            0.0
        }
        fn set_fitness(&mut self, _: f64) -> &mut Self {
            self
        }
        fn set_age(&mut self, _: usize) -> &mut Self {
            self
        }
        fn age(&self) -> usize {
            0
        }
    }

    impl LinearChromosome for SimpleChrom {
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

    let pop = vec![
        ParetoIndividual {
            chromosome: <SimpleChrom as Default>::default(),
            objectives: vec![1.0],
            rank: 2,
            crowding_distance: 5.0,
            constraint_violation: 0.0,
        },
        ParetoIndividual {
            chromosome: <SimpleChrom as Default>::default(),
            objectives: vec![1.0],
            rank: 0,
            crowding_distance: 1.0,
            constraint_violation: 0.0,
        },
    ];

    // With only 2 individuals, tournament always picks between index 0 and 1.
    // rank 0 < rank 2, so index 1 should be preferred.
    let mut wins = [0usize; 2];
    let mut rng = genetic_algorithms::rng::make_rng();
    for _ in 0..100 {
        let idx = binary_tournament(&pop, &mut rng);
        wins[idx] += 1;
    }
    // The rank-0 individual (index 1) should win the majority
    assert!(
        wins[1] > wins[0],
        "Rank-0 individual should win more often: wins={:?}",
        wins
    );
}

// --- Run control: wall-clock limit, cooperative stop and outcome ---

use genetic_algorithms::ga::TerminationCause;
use genetic_algorithms::genotypes::Binary as BinaryGene;
use genetic_algorithms::initializers::binary_random_initialization;
use genetic_algorithms::operations::{Crossover, Mutation};
use genetic_algorithms::traits::{ConfigurationT, CrossoverConfig, MutationConfig, VectorFitness};
use std::cell::{Cell, RefCell};
use std::ops::ControlFlow;
use std::time::{Duration, Instant};

/// Two-objective binary chromosome: the ones in the first half and the ones in the
/// second half of the DNA. `SLEEP_US` makes every fitness evaluation take that long.
#[derive(Debug, Clone, Default)]
struct SleepyChromosome<const SLEEP_US: u64> {
    dna: Vec<BinaryGene>,
    fitness: f64,
    fitness_values: Vec<f64>,
}

impl<const SLEEP_US: u64> ChromosomeT for SleepyChromosome<SLEEP_US> {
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
        if SLEEP_US > 0 {
            std::thread::sleep(Duration::from_micros(SLEEP_US));
        }
        let half = self.dna.len() / 2;
        let first = self.dna[..half].iter().filter(|g| g.value).count() as f64;
        let second = self.dna[half..].iter().filter(|g| g.value).count() as f64;
        self.fitness_values = vec![first, second];
        self.fitness = first + second;
    }
}

impl<const SLEEP_US: u64> LinearChromosome for SleepyChromosome<SLEEP_US> {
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

impl<const SLEEP_US: u64> VectorFitness for SleepyChromosome<SLEEP_US> {
    fn fitness_values(&self) -> &[f64] {
        &self.fitness_values
    }
    fn set_fitness_values(&mut self, values: Vec<f64>) {
        self.fitness_values = values;
    }
}

impl<const SLEEP_US: u64> genetic_algorithms::operations::mutation::ValueMutable
    for SleepyChromosome<SLEEP_US>
{
}
impl<const SLEEP_US: u64> genetic_algorithms::traits::OperatorCompat
    for SleepyChromosome<SLEEP_US>
{
}
impl<const SLEEP_US: u64> genetic_algorithms::traits::RealValuedMutation
    for SleepyChromosome<SLEEP_US>
{
}

/// 2 islands of 16, 10 genes, migration interval 5, migration count 1.
fn sleepy_engine<const SLEEP_US: u64>(
    generations: usize,
) -> IslandNsga2Ga<SleepyChromosome<SLEEP_US>> {
    let island_config = IslandConfiguration::new()
        .with_num_islands(2)
        .with_migration_interval(5)
        .with_migration_count(1);
    let nsga2_config = Nsga2Configuration::new()
        .with_num_objectives(2)
        .with_population_size(16)
        .with_max_generations(generations);
    let ga_config = GaConfiguration::new()
        .with_chromosome_length(genetic_algorithms::ChromosomeLength::Fixed(10))
        .with_crossover_method(Crossover::Uniform)
        .with_mutation_method(Mutation::BitFlip);
    IslandNsga2Ga::<SleepyChromosome<SLEEP_US>>::new(island_config, nsga2_config, ga_config)
        .with_initialization_fn(|n, _| binary_random_initialization(n, None))
}

/// Largest gap between consecutive instants.
fn longest_gap(instants: &[Instant]) -> Duration {
    instants
        .windows(2)
        .map(|w| w[1].duration_since(w[0]))
        .max()
        .unwrap_or_default()
}

fn objectives_of<const S: u64>(front: &[ParetoIndividual<SleepyChromosome<S>>]) -> Vec<Vec<f64>> {
    front.iter().map(|i| i.objectives.clone()).collect()
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn island_nsga2_time_limit_bounded_overshoot() {
    let mut engine = sleepy_engine::<2000>(400).with_max_duration_secs(1.0);

    let calls: RefCell<Vec<Instant>> = RefCell::new(Vec::new());
    let before = Instant::now();
    let outcome = engine
        .run_with_callback(
            Some(
                |_: &usize, _: &[ParetoIndividual<SleepyChromosome<2000>>]| {
                    calls.borrow_mut().push(Instant::now());
                    ControlFlow::Continue(())
                },
            ),
            1,
        )
        .expect("run");
    let wall = before.elapsed();

    let calls = calls.into_inner();
    assert_eq!(
        outcome.termination_cause(),
        TerminationCause::TimeLimitReached
    );
    assert!(outcome.generations_evolved() < 400);
    assert_eq!(outcome.generations_evolved(), calls.len());
    assert!(wall >= Duration::from_secs(1), "stopped early: {wall:?}");
    let first = calls[0].duration_since(before);
    let bound =
        Duration::from_secs(1) + first + 2 * longest_gap(&calls) + Duration::from_millis(500);
    assert!(wall <= bound, "overshoot: wall {wall:?} > bound {bound:?}");
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn island_nsga2_run_honours_the_time_limit() {
    // run() has no callback to time the generations with, and a separate calibration run
    // can see a different load on the shared rayon pool. So the bound is relative to the
    // shortest time a run that ignored the limit could take: each island evaluates its
    // offspring one after another, and a 2 ms sleep never ends early, so 400 generations
    // of 16 offspring need at least 400 * 16 * 2 ms = 12.8 s however busy the machine is.
    // Half of that leaves more than 5 s for initialisation, the last generation and the
    // final front, and still fails whenever the limit is ignored.
    const GENERATIONS: u32 = 400;
    const OFFSPRING_PER_ISLAND: u32 = 16;
    let unlimited_floor = Duration::from_micros(2000) * OFFSPRING_PER_ISLAND * GENERATIONS;

    let mut engine = sleepy_engine::<2000>(GENERATIONS as usize).with_max_duration_secs(1.0);
    assert_eq!(engine.ga_config.max_duration_secs(), Some(1.0));
    let before = Instant::now();
    let front = engine.run().expect("run");
    let wall = before.elapsed();

    assert!(!front.individuals.is_empty());
    assert!(wall >= Duration::from_secs(1), "stopped early: {wall:?}");
    let bound = unlimited_floor / 2;
    assert!(
        wall < bound,
        "limit not honoured: wall {wall:?} >= {bound:?} (a run ignoring it needs >= {unlimited_floor:?})"
    );
}

#[test]
fn island_nsga2_zero_limit_stops_after_one_generation() {
    let mut engine = sleepy_engine::<0>(50).with_max_duration_secs(0.0);
    let outcome = engine
        .run_with_callback(
            None::<fn(&usize, &[ParetoIndividual<SleepyChromosome<0>>]) -> ControlFlow<()>>,
            0,
        )
        .expect("run");
    assert_eq!(
        outcome.termination_cause(),
        TerminationCause::TimeLimitReached
    );
    assert_eq!(outcome.generations_evolved(), 1);
}

#[test]
fn island_nsga2_break_at_generation_k() {
    let mut engine = sleepy_engine::<0>(50);

    let seen: RefCell<Vec<(usize, Vec<Vec<f64>>)>> = RefCell::new(Vec::new());
    let all_rank_zero = Cell::new(true);
    let outcome = engine
        .run_with_callback(
            Some(
                |gen: &usize, front: &[ParetoIndividual<SleepyChromosome<0>>]| {
                    if front.iter().any(|i| i.rank != 0) {
                        all_rank_zero.set(false);
                    }
                    seen.borrow_mut().push((*gen, objectives_of(front)));
                    if *gen == 3 {
                        ControlFlow::Break(())
                    } else {
                        ControlFlow::Continue(())
                    }
                },
            ),
            1,
        )
        .expect("run");

    let seen = seen.into_inner();
    assert_eq!(
        seen.iter().map(|s| s.0).collect::<Vec<_>>(),
        vec![0, 1, 2, 3]
    );
    assert!(all_rank_zero.get());
    assert!(seen.iter().all(|s| !s.1.is_empty()));
    assert_eq!(
        outcome.termination_cause(),
        TerminationCause::CallbackRequested
    );
    assert_eq!(outcome.generations_evolved(), 4);
    assert_eq!(&objectives_of(&outcome.front().individuals), &seen[3].1);
}

#[test]
fn island_nsga2_generation_limit_outcome() {
    let mut engine = sleepy_engine::<0>(5);
    let outcome = engine
        .run_with_callback(
            None::<fn(&usize, &[ParetoIndividual<SleepyChromosome<0>>]) -> ControlFlow<()>>,
            0,
        )
        .expect("run");
    assert_eq!(
        outcome.termination_cause(),
        TerminationCause::GenerationLimitReached
    );
    assert_eq!(outcome.generations_evolved(), 5);
    assert!(!outcome.front().individuals.is_empty());

    // 0 means never.
    let mut engine = sleepy_engine::<0>(5);
    let calls = Cell::new(0usize);
    let outcome = engine
        .run_with_callback(
            Some(|_: &usize, _: &[ParetoIndividual<SleepyChromosome<0>>]| {
                calls.set(calls.get() + 1);
                ControlFlow::Break(())
            }),
            0,
        )
        .expect("run");
    assert_eq!(calls.get(), 0);
    assert_eq!(
        outcome.termination_cause(),
        TerminationCause::GenerationLimitReached
    );
    assert_eq!(outcome.generations_evolved(), 5);
}

// ============================================================================
// Phase 95: operator compatibility checks (GitHub #308)
// ============================================================================

use crate::structures::PermutationMoChromosome;
use genetic_algorithms::chromosomes::{ChromosomeLength, UniqueChromosome};
use genetic_algorithms::error::GaError;
use genetic_algorithms::genotypes::UniqueGenotype;
use genetic_algorithms::initializers::unique_random_initialization;
use genetic_algorithms::validators::generic_validator::operator_compat_check;

/// 8 genes with the given operators, always mutating.
fn compat_config(crossover: Crossover, mutation: Mutation) -> GaConfiguration {
    GaConfiguration::default()
        .with_chromosome_length(ChromosomeLength::Fixed(8))
        .with_crossover_method(crossover)
        .with_mutation_method(mutation)
        .with_mutation_probability_max(1.0)
}

fn compat_island_config() -> IslandConfiguration {
    IslandConfiguration::new()
        .with_num_islands(2)
        .with_migration_interval(2)
        .with_migration_count(2)
}

fn compat_nsga2_config() -> Nsga2Configuration {
    Nsga2Configuration::new()
        .with_num_objectives(2)
        .with_population_size(20)
        .with_max_generations(10)
}

/// `IslandNsga2Ga` over `UniqueChromosome` (rejection tests: it never reaches a run).
fn unique_engine(ga_config: GaConfiguration) -> IslandNsga2Ga<UniqueChromosome<i32>> {
    let alphabet: Vec<i32> = (0..8).collect();
    IslandNsga2Ga::<UniqueChromosome<i32>>::new(
        compat_island_config(),
        compat_nsga2_config(),
        ga_config,
    )
    .with_initialization_fn(move |_, _| unique_random_initialization(&alphabet))
}

/// The text `Ga::build()` gives for `config` on `UniqueChromosome<i32>`.
fn expected_compat_message(config: &GaConfiguration) -> String {
    match operator_compat_check::<UniqueChromosome<i32>>(config) {
        Err(GaError::ConfigurationError(text)) => text,
        other => panic!("the configuration must be rejected by operator_compat_check: {other:?}"),
    }
}

fn is_permutation(dna: &[UniqueGenotype<i32>]) -> bool {
    let mut values: Vec<i32> = dna.iter().map(|gene| gene.value).collect();
    values.sort_unstable();
    values == (0..8).collect::<Vec<i32>>()
}

#[test]
fn operator_compat_rejects_the_default_crossover_at_build() {
    // The default crossover is `Uniform`, which `UniqueChromosome` does not allow.
    let config = GaConfiguration::default().with_chromosome_length(ChromosomeLength::Fixed(8));
    let expected = expected_compat_message(&config);

    let error = unique_engine(config).build().err();

    // No config index: this engine has one `GaConfiguration` (D-07).
    assert_eq!(error, Some(GaError::ConfigurationError(expected)));
}

#[test]
fn operator_compat_rejects_an_invalid_mutation_at_build() {
    let config = compat_config(Crossover::Order, Mutation::Insertion);
    let expected = expected_compat_message(&config);
    assert!(expected.contains("Mutation::Insertion"), "{expected}");

    let error = unique_engine(config).build().err();

    assert_eq!(error, Some(GaError::ConfigurationError(expected)));
}

#[test]
fn operator_compat_gives_the_same_error_from_build_validate_and_run() {
    let config = compat_config(Crossover::Uniform, Mutation::Swap);
    let expected = Some(GaError::ConfigurationError(expected_compat_message(
        &config,
    )));

    // Each call is made on an engine that did not go through `build()` first.
    assert_eq!(unique_engine(config.clone()).build().err(), expected);
    assert_eq!(unique_engine(config.clone()).validate().err(), expected);
    assert_eq!(unique_engine(config).run().err(), expected);
}

#[test]
fn operator_compat_keeps_the_older_error_when_both_are_invalid() {
    // Zero objectives and the default crossover: the older error comes first.
    let config = GaConfiguration::default().with_chromosome_length(ChromosomeLength::Fixed(8));
    let alphabet: Vec<i32> = (0..8).collect();
    let engine = IslandNsga2Ga::<UniqueChromosome<i32>>::new(
        compat_island_config(),
        Nsga2Configuration::new().with_num_objectives(0),
        config,
    )
    .with_initialization_fn(move |_, _| unique_random_initialization(&alphabet));

    assert!(matches!(
        engine.validate(),
        Err(GaError::InvalidNsga2Configuration(_))
    ));
}

#[test]
fn operator_compat_run_with_valid_operators_keeps_permutations() {
    let alphabet: Vec<i32> = (0..8).collect();
    let mut engine = IslandNsga2Ga::<PermutationMoChromosome>::new(
        compat_island_config(),
        compat_nsga2_config(),
        compat_config(Crossover::Order, Mutation::Swap),
    )
    .with_initialization_fn(move |_, _| unique_random_initialization(&alphabet))
    .build()
    .expect("Order and Swap are valid for a permutation");

    let front = engine.run().expect("the run completes");

    assert!(!front.individuals.is_empty());
    assert_eq!(engine.islands.len(), 2);
    for island in &engine.islands {
        assert!(!island.is_empty());
        for individual in island {
            assert!(
                is_permutation(individual.chromosome.dna()),
                "corrupt individual: {:?}",
                individual.chromosome.dna()
            );
        }
    }
}
