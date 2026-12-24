use genetic_algorithms::chromosomes::Binary;
use genetic_algorithms::configuration::GaConfiguration;
use genetic_algorithms::error::GaError;
use genetic_algorithms::nsga2::configuration::Nsga2Configuration;
use genetic_algorithms::nsga2::Nsga2Ga;
use genetic_algorithms::traits::VectorFitness;

// --- Custom test chromosome that populates fitness_values in calculate_fitness() ---

use std::borrow::Cow;

#[allow(dead_code)]
#[derive(Debug, Clone, Default)]
struct MoTestChromosome {
    dna: Vec<genetic_algorithms::genotypes::Binary>,
    fitness: f64,
    fitness_values: Vec<f64>,
}

impl genetic_algorithms::traits::ChromosomeT for MoTestChromosome {
    type Gene = genetic_algorithms::genotypes::Binary;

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
    /// Produces 3 objectives from the binary DNA (sum, -sum, sum-of-squares).
    fn calculate_fitness(&mut self) {
        let sum: f64 = self
            .dna
            .iter()
            .map(|g| if g.value { 1.0 } else { 0.0 })
            .sum();
        let sq: f64 = self
            .dna
            .iter()
            .map(|g| if g.value { 1.0 } else { 0.0 })
            .sum::<f64>()
            .powi(2);
        self.fitness_values = vec![sum, -sum, sq];
        self.fitness = sum;
    }
}

impl genetic_algorithms::traits::LinearChromosome for MoTestChromosome {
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

impl VectorFitness for MoTestChromosome {
    fn fitness_values(&self) -> &[f64] {
        &self.fitness_values
    }
    fn set_fitness_values(&mut self, values: Vec<f64>) {
        self.fitness_values = values;
    }
}

impl genetic_algorithms::operations::mutation::ValueMutable for MoTestChromosome {}
impl genetic_algorithms::traits::OperatorCompat for MoTestChromosome {}

// --- A chromosome that always produces 2 fitness values (for mismatch test) ---

#[derive(Debug, Clone, Default)]
struct TwoObjectiveChromosome {
    dna: Vec<genetic_algorithms::genotypes::Binary>,
    fitness: f64,
    fitness_values: Vec<f64>,
}

impl genetic_algorithms::traits::ChromosomeT for TwoObjectiveChromosome {
    type Gene = genetic_algorithms::genotypes::Binary;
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
        let sum: f64 = self
            .dna
            .iter()
            .map(|g| if g.value { 1.0 } else { 0.0 })
            .sum();
        // Always produces only 2 values, even when num_objectives=3
        self.fitness_values = vec![sum, -sum];
        self.fitness = sum;
    }
}

impl genetic_algorithms::traits::LinearChromosome for TwoObjectiveChromosome {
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

impl VectorFitness for TwoObjectiveChromosome {
    fn fitness_values(&self) -> &[f64] {
        &self.fitness_values
    }
    fn set_fitness_values(&mut self, values: Vec<f64>) {
        self.fitness_values = values;
    }
}

impl genetic_algorithms::operations::mutation::ValueMutable for TwoObjectiveChromosome {}
impl genetic_algorithms::traits::OperatorCompat for TwoObjectiveChromosome {}
impl genetic_algorithms::traits::RealValuedMutation for TwoObjectiveChromosome {}

// --- validate() error-path tests ---

#[test]
fn test_nsga2_validate_no_init_fn() {
    let config = Nsga2Configuration::new().with_num_objectives(2);
    let ga_config = GaConfiguration::default();
    let nsga2 = Nsga2Ga::<Binary>::new(config, ga_config);

    let result = nsga2.validate();
    assert!(result.is_err());
}

#[test]
fn test_nsga2_validate_zero_objectives() {
    let config = Nsga2Configuration::new().with_num_objectives(0);
    let ga_config = GaConfiguration::default();
    let nsga2 = Nsga2Ga::<Binary>::new(config, ga_config).with_initialization_fn(|_, _| vec![]);

    let result = nsga2.validate();
    assert!(result.is_err());
}

#[test]
fn test_nsga2_validate_population_too_small() {
    let config = Nsga2Configuration::new()
        .with_num_objectives(1)
        .with_population_size(1);
    let ga_config = GaConfiguration::default();
    let nsga2 = Nsga2Ga::<Binary>::new(config, ga_config).with_initialization_fn(|_, _| vec![]);

    let result = nsga2.validate();
    assert!(result.is_err());
}

/// Runtime objective-count mismatch: engine expects 3 objectives but chromosome
/// produces only 2 values in fitness_values(). run() must return an error.
#[test]
fn test_nsga2_run_rejects_mismatched_objective_count() {
    use genetic_algorithms::initializers::binary_random_initialization;
    use genetic_algorithms::traits::ConfigurationT;
    use genetic_algorithms::ChromosomeLength;

    let config = Nsga2Configuration::new()
        .with_num_objectives(3) // expects 3
        .with_population_size(8)
        .with_max_generations(1);
    let ga_config = GaConfiguration::default().with_chromosome_length(ChromosomeLength::Fixed(4));

    let mut nsga2 = Nsga2Ga::<TwoObjectiveChromosome>::new(config, ga_config)
        .with_initialization_fn(|n, _| binary_random_initialization(n, None));

    // run() should fail because fitness_values().len() == 2 != num_objectives == 3
    let result = nsga2.run();
    assert!(
        matches!(result, Err(GaError::InvalidNsga2Configuration(_))),
        "Expected InvalidNsga2Configuration for mismatched objective count, got: {:?}",
        result
    );
}

// --- Run control: wall-clock limit, cooperative stop, outcome and run-end hook ---

use genetic_algorithms::ga::TerminationCause;
use genetic_algorithms::genotypes::Binary as BinaryGene;
use genetic_algorithms::initializers::binary_random_initialization;
use genetic_algorithms::multi_objective::pareto::ParetoIndividual;
use genetic_algorithms::observer::Nsga2Observer;
use genetic_algorithms::operations::{Crossover, Mutation};
use genetic_algorithms::traits::{ChromosomeT, ConfigurationT, CrossoverConfig, MutationConfig};
use std::cell::{Cell, RefCell};
use std::ops::ControlFlow;
use std::sync::{Arc, Mutex};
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

impl<const SLEEP_US: u64> genetic_algorithms::traits::LinearChromosome
    for SleepyChromosome<SLEEP_US>
{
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

/// Population 16, 10 genes, Uniform crossover, BitFlip mutation.
fn sleepy_engine<const SLEEP_US: u64>(generations: usize) -> Nsga2Ga<SleepyChromosome<SLEEP_US>> {
    let config = Nsga2Configuration::new()
        .with_num_objectives(2)
        .with_population_size(16)
        .with_max_generations(generations);
    let ga_config = GaConfiguration::new()
        .with_chromosome_length(genetic_algorithms::ChromosomeLength::Fixed(10))
        .with_crossover_method(Crossover::Uniform)
        .with_mutation_method(Mutation::BitFlip);
    Nsga2Ga::<SleepyChromosome<SLEEP_US>>::new(config, ga_config)
        .with_initialization_fn(|n, _| binary_random_initialization(n, None))
}

type Recorded = (&'static str, usize, Option<TerminationCause>, Instant);

/// Records the `Nsga2Observer` events in order, with the time they arrived.
#[derive(Default)]
struct RunRecorder {
    events: Mutex<Vec<Recorded>>,
}

impl RunRecorder {
    fn fronts(&self) -> Vec<usize> {
        self.events
            .lock()
            .unwrap()
            .iter()
            .filter(|e| e.0 == "front")
            .map(|e| e.1)
            .collect()
    }
    fn front_instants(&self) -> Vec<Instant> {
        self.events
            .lock()
            .unwrap()
            .iter()
            .filter(|e| e.0 == "front")
            .map(|e| e.3)
            .collect()
    }
    fn terminated(&self) -> Vec<(TerminationCause, usize)> {
        self.events
            .lock()
            .unwrap()
            .iter()
            .filter(|e| e.0 == "terminated")
            .map(|e| (e.2.unwrap(), e.1))
            .collect()
    }
    fn last_is_terminated(&self) -> bool {
        self.events
            .lock()
            .unwrap()
            .last()
            .is_some_and(|e| e.0 == "terminated")
    }
}

impl<U: ChromosomeT> Nsga2Observer<U> for RunRecorder {
    fn on_pareto_front_assigned(&self, generation: usize, _fronts: usize, _pop: usize) {
        self.events
            .lock()
            .unwrap()
            .push(("front", generation, None, Instant::now()));
    }
    fn on_nsga2_run_terminated(&self, cause: TerminationCause, generations_evolved: usize) {
        self.events.lock().unwrap().push((
            "terminated",
            generations_evolved,
            Some(cause),
            Instant::now(),
        ));
    }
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
fn nsga2_time_limit_bounded_overshoot() {
    let recorder = Arc::new(RunRecorder::default());
    let mut engine = sleepy_engine::<2000>(5000)
        .with_max_duration_secs(1.0)
        .with_observer(recorder.clone());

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
    assert!(outcome.generations_evolved() < 5000);
    assert_eq!(outcome.generations_evolved(), calls.len());
    assert!(wall >= Duration::from_secs(1), "stopped early: {wall:?}");
    let first = calls[0].duration_since(before);
    let bound =
        Duration::from_secs(1) + first + 2 * longest_gap(&calls) + Duration::from_millis(500);
    assert!(wall <= bound, "overshoot: wall {wall:?} > bound {bound:?}");
    assert_eq!(
        recorder.terminated(),
        vec![(TerminationCause::TimeLimitReached, calls.len())]
    );
    assert!(recorder.last_is_terminated());
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn nsga2_run_honours_the_time_limit() {
    let recorder = Arc::new(RunRecorder::default());
    let mut engine = sleepy_engine::<2000>(5000)
        .with_max_duration_secs(1.0)
        .with_observer(recorder.clone());
    assert_eq!(engine.ga_config.max_duration_secs(), Some(1.0));

    let before = Instant::now();
    let front = engine.run().expect("run");
    let wall = before.elapsed();

    let instants = recorder.front_instants();
    assert!(!instants.is_empty());
    assert!(!front.individuals.is_empty());
    assert!(wall >= Duration::from_secs(1), "stopped early: {wall:?}");
    let first = instants[0].duration_since(before);
    let bound =
        Duration::from_secs(1) + first + 2 * longest_gap(&instants) + Duration::from_millis(500);
    assert!(wall <= bound, "overshoot: wall {wall:?} > bound {bound:?}");
    assert!(recorder.fronts().len() < 5000);
}

#[test]
fn nsga2_zero_limit_stops_after_one_generation() {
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
fn nsga2_break_at_generation_k() {
    let recorder = Arc::new(RunRecorder::default());
    let mut engine = sleepy_engine::<0>(50).with_observer(recorder.clone());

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
    assert_eq!(recorder.fronts(), vec![0, 1, 2, 3]);
    let last = &seen[3].1;
    assert_eq!(&objectives_of(&outcome.front().individuals), last);
    assert_eq!(
        recorder.terminated(),
        vec![(TerminationCause::CallbackRequested, 4)]
    );
    assert!(recorder.last_is_terminated());
}

#[test]
fn nsga2_callback_cadence() {
    let mut engine = sleepy_engine::<0>(50);
    let gens: RefCell<Vec<usize>> = RefCell::new(Vec::new());
    let outcome = engine
        .run_with_callback(
            Some(|gen: &usize, _: &[ParetoIndividual<SleepyChromosome<0>>]| {
                gens.borrow_mut().push(*gen);
                if gens.borrow().len() == 2 {
                    ControlFlow::Break(())
                } else {
                    ControlFlow::Continue(())
                }
            }),
            3,
        )
        .expect("run");
    assert_eq!(gens.into_inner(), vec![2, 5]);
    assert_eq!(outcome.generations_evolved(), 6);
    assert_eq!(
        outcome.termination_cause(),
        TerminationCause::CallbackRequested
    );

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

#[test]
fn nsga2_generation_limit_outcome() {
    for generations in [5usize, 0] {
        let recorder = Arc::new(RunRecorder::default());
        let mut engine = sleepy_engine::<0>(generations).with_observer(recorder.clone());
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
        assert_eq!(outcome.generations_evolved(), generations);
        assert!(!outcome.front().individuals.is_empty());
        assert_eq!(
            recorder.terminated(),
            vec![(TerminationCause::GenerationLimitReached, generations)]
        );
        assert!(recorder.last_is_terminated());
    }
}

// ============================================================================
// Phase 95: operator compatibility checks (GitHub #308)
// ============================================================================

use crate::structures::PermutationMoChromosome;
use genetic_algorithms::chromosomes::{ChromosomeLength, UniqueChromosome};
use genetic_algorithms::genotypes::UniqueGenotype;
use genetic_algorithms::initializers::unique_random_initialization;
use genetic_algorithms::traits::LinearChromosome;
use genetic_algorithms::validators::generic_validator::operator_compat_check;

/// 8 genes, population 20 and 10 generations, with the given operators.
fn compat_config(crossover: Crossover, mutation: Mutation) -> GaConfiguration {
    GaConfiguration::default()
        .with_chromosome_length(ChromosomeLength::Fixed(8))
        .with_crossover_method(crossover)
        .with_mutation_method(mutation)
        .with_mutation_probability_max(1.0)
}

fn compat_nsga2_config() -> Nsga2Configuration {
    Nsga2Configuration::new()
        .with_num_objectives(2)
        .with_population_size(20)
        .with_max_generations(10)
}

/// `Nsga2Ga` over `UniqueChromosome` (rejection tests: it never reaches a run).
fn unique_engine(ga_config: GaConfiguration) -> Nsga2Ga<UniqueChromosome<i32>> {
    let alphabet: Vec<i32> = (0..8).collect();
    Nsga2Ga::<UniqueChromosome<i32>>::new(compat_nsga2_config(), ga_config)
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
    let engine = Nsga2Ga::<UniqueChromosome<i32>>::new(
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
    let mut engine = Nsga2Ga::<PermutationMoChromosome>::new(
        compat_nsga2_config(),
        compat_config(Crossover::Order, Mutation::Swap),
    )
    .with_initialization_fn(move |_, _| unique_random_initialization(&alphabet))
    .build()
    .expect("Order and Swap are valid for a permutation");

    let checked = Cell::new(0usize);
    let outcome = engine
        .run_with_callback(
            Some(
                |_: &usize, front: &[ParetoIndividual<PermutationMoChromosome>]| {
                    assert!(!front.is_empty());
                    for individual in front {
                        assert!(
                            is_permutation(individual.chromosome.dna()),
                            "corrupt individual: {:?}",
                            individual.chromosome.dna()
                        );
                        checked.set(checked.get() + 1);
                    }
                    ControlFlow::Continue(())
                },
            ),
            1,
        )
        .expect("the run completes");

    assert!(checked.get() >= 10, "every generation reaches the callback");
    assert!(!outcome.front().individuals.is_empty());
    for individual in &outcome.front().individuals {
        assert!(is_permutation(individual.chromosome.dna()));
    }
}
