use genetic_algorithms::chromosomes::{Binary, ChromosomeLength, UniqueChromosome};
use genetic_algorithms::configuration::GaConfiguration;
use genetic_algorithms::error::GaError;
use genetic_algorithms::genotypes::UniqueGenotype;
use genetic_algorithms::initializers::unique_random_initialization;
use genetic_algorithms::island::configuration::IslandConfiguration;
use genetic_algorithms::island::IslandGa;
use genetic_algorithms::traits::ConfigurationT;
use genetic_algorithms::validators::generic_validator::operator_compat_check;

use genetic_algorithms::configuration::ProblemSolving;
use genetic_algorithms::ga::TerminationCause;
use genetic_algorithms::genotypes::Binary as BinaryGene;
use genetic_algorithms::initializers::binary_random_initialization;
use genetic_algorithms::observer::IslandGaObserver;
use genetic_algorithms::operations::{Crossover, Mutation, Selection, Survivor};
use genetic_algorithms::stats::GenerationStats;
use genetic_algorithms::traits::{
    ChromosomeT, CrossoverConfig, LinearChromosome, MutationConfig, SelectionConfig, StoppingConfig,
};
use std::cell::{Cell, RefCell};
use std::ops::ControlFlow;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

#[test]
fn test_island_ga_validate_no_init_fn() {
    let config = IslandConfiguration::new().with_num_islands(2);
    let ga_config = GaConfiguration::default();
    let island_ga: IslandGa<Binary> = IslandGa::new(config, ga_config);

    let result = island_ga.validate();
    assert!(result.is_err());
}

#[test]
fn test_island_ga_validate_zero_islands() {
    let config = IslandConfiguration::new().with_num_islands(0);
    let ga_config = GaConfiguration::default();
    let island_ga = IslandGa::<Binary>::new(config, ga_config)
        .with_initialization_fn(|_, _| vec![])
        .with_fitness_fn(|_| 0.0);

    let result = island_ga.validate();
    assert!(result.is_err());
}

#[test]
fn test_island_ga_validate_zero_migration_interval() {
    let config = IslandConfiguration::new()
        .with_num_islands(2)
        .with_migration_interval(0);
    let ga_config = GaConfiguration::default();
    let island_ga = IslandGa::<Binary>::new(config, ga_config)
        .with_initialization_fn(|_, _| vec![])
        .with_fitness_fn(|_| 0.0);

    let result = island_ga.validate();
    assert!(result.is_err());
}

#[test]
fn test_island_ga_heterogeneous_configs() {
    let config1 = GaConfiguration::default().with_population_size(20);
    let config2 = GaConfiguration::default().with_population_size(30);

    let island_config = IslandConfiguration::new().with_num_islands(2);
    let island_ga =
        IslandGa::<Binary>::with_heterogeneous_configs(island_config, vec![config1, config2])
            .with_initialization_fn(|_, _| vec![])
            .with_fitness_fn(|_| 0.0);

    assert_eq!(island_ga.ga_configs.len(), 2);
    assert_eq!(island_ga.config_for_island(0).limit().population_size, 20);
    assert_eq!(island_ga.config_for_island(1).limit().population_size, 30);
}

#[test]
fn test_island_ga_config_for_island_cycles_last() {
    let config = GaConfiguration::default().with_population_size(50);

    let island_config = IslandConfiguration::new().with_num_islands(4);
    let island_ga = IslandGa::<Binary>::new(island_config, config);

    // Only one config — all islands should get the same one
    for i in 0..4 {
        assert_eq!(island_ga.config_for_island(i).limit().population_size, 50);
    }
}

#[test]
fn test_island_ga_validate_empty_configs() {
    let island_config = IslandConfiguration::new().with_num_islands(2);
    let island_ga = IslandGa::<Binary>::with_heterogeneous_configs(island_config, vec![]);

    let result = island_ga.validate();
    assert!(result.is_err());
}

// ============================================================================
// Phase 92: wall-clock limit, accessors and the run-end hook
// ============================================================================

/// One observer event, in the order the engine fired it.
#[derive(Debug, Clone, PartialEq)]
enum Ev {
    RunStart,
    GenEnd { island: usize, generation: usize },
    Migration { generation: usize, count: usize },
    RunEnd,
    Terminated(TerminationCause, usize),
}

/// Records every island hook. `on_island_generation_end` fires on rayon
/// threads, so everything sits behind one mutex.
#[derive(Default)]
struct Recorder {
    events: Mutex<Vec<Ev>>,
    gen_end_at: Mutex<Vec<(usize, Instant)>>,
}

impl Recorder {
    fn events(&self) -> Vec<Ev> {
        self.events.lock().unwrap().clone()
    }

    /// Distinct generation indices seen by `on_island_generation_end`.
    fn generations_seen(&self) -> Vec<usize> {
        let mut gens: Vec<usize> = self
            .events()
            .iter()
            .filter_map(|e| match e {
                Ev::GenEnd { generation, .. } => Some(*generation),
                _ => None,
            })
            .collect();
        gens.sort_unstable();
        gens.dedup();
        gens
    }

    fn terminated(&self) -> Vec<(TerminationCause, usize)> {
        self.events()
            .iter()
            .filter_map(|e| match e {
                Ev::Terminated(c, g) => Some((*c, *g)),
                _ => None,
            })
            .collect()
    }

    fn migrations(&self) -> Vec<usize> {
        self.events()
            .iter()
            .filter_map(|e| match e {
                Ev::Migration { generation, .. } => Some(*generation),
                _ => None,
            })
            .collect()
    }
}

impl IslandGaObserver<Binary> for Recorder {
    fn on_island_run_start(&self, _island_id: usize) {
        self.events.lock().unwrap().push(Ev::RunStart);
    }
    fn on_island_run_end(&self, _island_id: usize) {
        self.events.lock().unwrap().push(Ev::RunEnd);
    }
    fn on_island_generation_end(&self, island_id: usize, generation: usize, _s: &GenerationStats) {
        self.gen_end_at
            .lock()
            .unwrap()
            .push((generation, Instant::now()));
        self.events.lock().unwrap().push(Ev::GenEnd {
            island: island_id,
            generation,
        });
    }
    fn on_migration_triggered(&self, generation: usize, migration_count: usize) {
        self.events.lock().unwrap().push(Ev::Migration {
            generation,
            count: migration_count,
        });
    }
    fn on_island_run_terminated(&self, cause: TerminationCause, generations_evolved: usize) {
        self.events
            .lock()
            .unwrap()
            .push(Ev::Terminated(cause, generations_evolved));
    }
}

/// A 10-gene binary configuration that creates offspring (`IslandGa` does not
/// derive the couple count from the population size).
fn island_cfg(max_generations: usize) -> GaConfiguration {
    GaConfiguration::new()
        .with_population_size(16)
        .with_chromosome_length(genetic_algorithms::ChromosomeLength::Fixed(10))
        .with_number_of_couples(8)
        .with_max_generations(max_generations)
        .with_selection_method(Selection::Tournament)
        .with_crossover_method(Crossover::Uniform)
        .with_mutation_method(Mutation::BitFlip)
        .with_survivor_method(Survivor::Fitness)
        .with_problem_solving(ProblemSolving::Maximization)
}

/// Two islands, migration every 2 generations, fitness counts the ones after
/// sleeping `sleep_ms` milliseconds.
fn island_engine(
    configs: Vec<GaConfiguration>,
    sleep_ms: u64,
    rec: &Arc<Recorder>,
) -> IslandGa<Binary> {
    let island_config = IslandConfiguration::new()
        .with_num_islands(2)
        .with_migration_interval(2)
        .with_migration_count(1);
    IslandGa::<Binary>::with_heterogeneous_configs(island_config, configs)
        .with_initialization_fn(binary_random_initialization)
        .with_fitness_fn(move |dna: &[BinaryGene]| {
            if sleep_ms > 0 {
                std::thread::sleep(Duration::from_millis(sleep_ms));
            }
            dna.iter().filter(|g| g.value).count() as f64
        })
        .with_observer(Arc::clone(rec) as Arc<dyn IslandGaObserver<Binary> + Send + Sync>)
        .build()
        .expect("IslandGa configuration should be valid")
}

/// The run-level event order every exit path must keep: start first, the run
/// end exactly once, then the termination hook exactly once and last, carrying
/// the values the accessors return.
fn assert_event_order(rec: &Recorder, cause: TerminationCause, generations: usize) {
    let events = rec.events();
    assert_eq!(events.first(), Some(&Ev::RunStart), "run start first");
    assert_eq!(
        events.iter().filter(|e| **e == Ev::RunStart).count(),
        1,
        "run start exactly once"
    );
    assert_eq!(
        events.iter().filter(|e| **e == Ev::RunEnd).count(),
        1,
        "run end exactly once"
    );
    assert_eq!(
        events
            .iter()
            .filter(|e| matches!(e, Ev::Terminated(..)))
            .count(),
        1,
        "terminated exactly once"
    );
    let n = events.len();
    assert_eq!(events[n - 2], Ev::RunEnd, "run end right before the hook");
    assert_eq!(
        events[n - 1],
        Ev::Terminated(cause, generations),
        "the hook is last and carries the real values"
    );
}

#[test]
#[cfg(not(target_arch = "wasm32"))]
fn island_time_limit_bounded_overshoot() {
    let rec = Arc::new(Recorder::default());
    let cfg = island_cfg(400).with_max_duration_secs(1.0);
    let mut ga = island_engine(vec![cfg], 2, &rec);

    let before = Instant::now();
    ga.run().expect("run should succeed");
    let wall = before.elapsed();

    assert_eq!(ga.termination_cause(), TerminationCause::TimeLimitReached);
    let evolved = ga.generations_evolved();
    assert!(evolved < 400, "the limit must cut the run short: {evolved}");
    assert_eq!(evolved, rec.generations_seen().len());

    let mut ends = rec.gen_end_at.lock().unwrap().clone();
    ends.sort_by_key(|(_, at)| *at);
    let first_end = ends.first().expect("at least one generation ran").1;
    let longest_gap = ends
        .windows(2)
        .map(|w| w[1].1 - w[0].1)
        .max()
        .unwrap_or(Duration::ZERO);
    let bound = Duration::from_secs_f64(1.0)
        + (first_end - before)
        + 2 * longest_gap
        + Duration::from_millis(500);
    assert!(wall >= Duration::from_secs_f64(1.0), "ran only {wall:?}");
    assert!(wall <= bound, "ran {wall:?}, bound {bound:?}");

    assert_event_order(&rec, TerminationCause::TimeLimitReached, evolved);
}

#[test]
fn island_accessors_report_the_generation_limit() {
    let rec = Arc::new(Recorder::default());
    let mut ga = island_engine(vec![island_cfg(5)], 0, &rec);
    assert_eq!(ga.termination_cause(), TerminationCause::NotTerminated);
    assert_eq!(ga.generations_evolved(), 0);

    ga.run().expect("run should succeed");
    assert_eq!(
        ga.termination_cause(),
        TerminationCause::GenerationLimitReached
    );
    assert_eq!(ga.generations_evolved(), 5);
    assert_eq!(
        rec.terminated(),
        vec![(TerminationCause::GenerationLimitReached, 5)]
    );
    assert_event_order(&rec, TerminationCause::GenerationLimitReached, 5);
}

#[test]
fn island_time_limit_comes_from_the_first_config() {
    // A 0.0 s limit on the first configuration stops after generation 0.
    let rec = Arc::new(Recorder::default());
    let first = island_cfg(5).with_max_duration_secs(0.0);
    let mut ga = island_engine(vec![first, island_cfg(5)], 0, &rec);
    ga.run().expect("run should succeed");
    assert_eq!(ga.termination_cause(), TerminationCause::TimeLimitReached);
    assert_eq!(ga.generations_evolved(), 1);
    assert_event_order(&rec, TerminationCause::TimeLimitReached, 1);

    // The same limit on the second configuration only is ignored.
    let rec = Arc::new(Recorder::default());
    let second = island_cfg(5).with_max_duration_secs(0.0);
    let mut ga = island_engine(vec![island_cfg(5), second], 0, &rec);
    ga.run().expect("run should succeed");
    assert_eq!(
        ga.termination_cause(),
        TerminationCause::GenerationLimitReached
    );
    assert_eq!(ga.generations_evolved(), 5);
}

/// Builds the engine of `island_engine`, but with a constant fitness of 1.0 so a
/// fitness target of 1.0 is reached in generation 0.
fn constant_fitness_engine(configs: Vec<GaConfiguration>, rec: &Arc<Recorder>) -> IslandGa<Binary> {
    let island_config = IslandConfiguration::new()
        .with_num_islands(2)
        .with_migration_interval(2)
        .with_migration_count(1);
    IslandGa::<Binary>::with_heterogeneous_configs(island_config, configs)
        .with_initialization_fn(binary_random_initialization)
        .with_fitness_fn(|_: &[BinaryGene]| 1.0)
        .with_observer(Arc::clone(rec) as Arc<dyn IslandGaObserver<Binary> + Send + Sync>)
        .build()
        .expect("IslandGa configuration should be valid")
}

type Cb = fn(&usize, &Binary) -> ControlFlow<()>;

#[test]
fn island_break_at_generation_k() {
    let rec = Arc::new(Recorder::default());
    let mut ga = island_engine(vec![island_cfg(10)], 0, &rec);
    let calls = RefCell::new(Vec::new());

    ga.run_with_callback(
        Some(|gen: &usize, _best: &Binary| {
            calls.borrow_mut().push(*gen);
            if *gen == 4 {
                ControlFlow::Break(())
            } else {
                ControlFlow::Continue(())
            }
        }),
        1,
    )
    .expect("run should succeed");

    assert_eq!(*calls.borrow(), vec![0, 1, 2, 3, 4]);
    // No generation after 4 ran: one generation end per island, for 0..=4 only.
    assert_eq!(rec.generations_seen(), vec![0, 1, 2, 3, 4]);
    let gen_ends = rec
        .events()
        .iter()
        .filter(|e| matches!(e, Ev::GenEnd { .. }))
        .count();
    assert_eq!(gen_ends, 5 * 2);
    // Migration interval 2: generation 2 migrates, generation 4 stopped first.
    assert_eq!(rec.migrations(), vec![2]);
    assert_eq!(ga.termination_cause(), TerminationCause::CallbackRequested);
    assert_eq!(ga.generations_evolved(), 5);
    assert_eq!(
        rec.terminated(),
        vec![(TerminationCause::CallbackRequested, 5)]
    );
    assert_event_order(&rec, TerminationCause::CallbackRequested, 5);
}

#[test]
fn island_callback_cadence() {
    // Every 3 generations, Break on the second call: calls on generations 2 and 5.
    let rec = Arc::new(Recorder::default());
    let mut ga = island_engine(vec![island_cfg(10)], 0, &rec);
    let calls = RefCell::new(Vec::new());
    ga.run_with_callback(
        Some(|gen: &usize, _best: &Binary| {
            calls.borrow_mut().push(*gen);
            if calls.borrow().len() == 2 {
                ControlFlow::Break(())
            } else {
                ControlFlow::Continue(())
            }
        }),
        3,
    )
    .expect("run should succeed");
    assert_eq!(*calls.borrow(), vec![2, 5]);
    assert_eq!(ga.generations_evolved(), 6);
    assert_eq!(ga.termination_cause(), TerminationCause::CallbackRequested);
    assert_event_order(&rec, TerminationCause::CallbackRequested, 6);

    // generations_to_callback == 0: the callback is never called.
    let rec = Arc::new(Recorder::default());
    let mut ga = island_engine(vec![island_cfg(7)], 0, &rec);
    let called = Cell::new(0usize);
    ga.run_with_callback(
        Some(|_: &usize, _: &Binary| {
            called.set(called.get() + 1);
            ControlFlow::Break(())
        }),
        0,
    )
    .expect("run should succeed");
    assert_eq!(called.get(), 0);
    assert_eq!(
        ga.termination_cause(),
        TerminationCause::GenerationLimitReached
    );
    assert_eq!(ga.generations_evolved(), 7);
    assert_event_order(&rec, TerminationCause::GenerationLimitReached, 7);
}

#[test]
fn island_callback_sees_the_returned_best() {
    let rec = Arc::new(Recorder::default());
    let mut ga = island_engine(vec![island_cfg(10)], 0, &rec);
    let seen: RefCell<Option<(Vec<bool>, u64)>> = RefCell::new(None);
    let calls = Cell::new(0usize);

    let best = ga
        .run_with_callback(
            Some(|_: &usize, best: &Binary| {
                calls.set(calls.get() + 1);
                if calls.get() == 3 {
                    *seen.borrow_mut() = Some((
                        best.dna().iter().map(|g| g.value).collect(),
                        best.fitness().to_bits(),
                    ));
                    ControlFlow::Break(())
                } else {
                    ControlFlow::Continue(())
                }
            }),
            1,
        )
        .expect("run should succeed");

    let returned: (Vec<bool>, u64) = (
        best.dna().iter().map(|g| g.value).collect(),
        best.fitness().to_bits(),
    );
    assert_eq!(seen.borrow().as_ref(), Some(&returned));
    assert_eq!(ga.generations_evolved(), 3);
}

#[test]
fn island_fitness_target_cause() {
    let target_cfg = || island_cfg(10).with_fitness_target(1.0);

    // Through run()
    let rec = Arc::new(Recorder::default());
    let mut ga = constant_fitness_engine(vec![target_cfg()], &rec);
    ga.run().expect("run should succeed");
    assert_eq!(
        ga.termination_cause(),
        TerminationCause::FitnessTargetReached
    );
    assert_eq!(ga.generations_evolved(), 1);
    assert_eq!(
        rec.terminated(),
        vec![(TerminationCause::FitnessTargetReached, 1)]
    );
    assert_event_order(&rec, TerminationCause::FitnessTargetReached, 1);

    // Through run_with_callback with a callback that always continues
    let rec = Arc::new(Recorder::default());
    let mut ga = constant_fitness_engine(vec![target_cfg()], &rec);
    ga.run_with_callback(Some(|_: &usize, _: &Binary| ControlFlow::Continue(())), 1)
        .expect("run should succeed");
    assert_eq!(
        ga.termination_cause(),
        TerminationCause::FitnessTargetReached
    );
    assert_eq!(ga.generations_evolved(), 1);
    assert_event_order(&rec, TerminationCause::FitnessTargetReached, 1);
}

#[test]
fn island_cause_precedence_follows_ga() {
    // Callback beats the fitness target on the same generation.
    let rec = Arc::new(Recorder::default());
    let mut ga = constant_fitness_engine(vec![island_cfg(10).with_fitness_target(1.0)], &rec);
    ga.run_with_callback(Some(|_: &usize, _: &Binary| ControlFlow::Break(())), 1)
        .expect("run should succeed");
    assert_eq!(ga.termination_cause(), TerminationCause::CallbackRequested);
    assert_eq!(ga.generations_evolved(), 1);

    // The fitness target beats the time limit on the same generation.
    let rec = Arc::new(Recorder::default());
    let cfg = island_cfg(10)
        .with_fitness_target(1.0)
        .with_max_duration_secs(0.0);
    let mut ga = constant_fitness_engine(vec![cfg], &rec);
    ga.run().expect("run should succeed");
    assert_eq!(
        ga.termination_cause(),
        TerminationCause::FitnessTargetReached
    );

    // Callback beats the time limit on the same generation.
    let rec = Arc::new(Recorder::default());
    let mut ga = island_engine(vec![island_cfg(10).with_max_duration_secs(0.0)], 0, &rec);
    ga.run_with_callback(Some(|_: &usize, _: &Binary| ControlFlow::Break(())), 1)
        .expect("run should succeed");
    assert_eq!(ga.termination_cause(), TerminationCause::CallbackRequested);
}

#[test]
fn island_accessors_reset_per_run() {
    let rec = Arc::new(Recorder::default());
    let mut ga = island_engine(vec![island_cfg(6)], 0, &rec);

    ga.run_with_callback(
        Some(|gen: &usize, _: &Binary| {
            if *gen == 1 {
                ControlFlow::Break(())
            } else {
                ControlFlow::Continue(())
            }
        }),
        1,
    )
    .expect("run should succeed");
    assert_eq!(ga.termination_cause(), TerminationCause::CallbackRequested);
    assert_eq!(ga.generations_evolved(), 2);

    ga.run().expect("run should succeed");
    assert_eq!(
        ga.termination_cause(),
        TerminationCause::GenerationLimitReached
    );
    assert_eq!(ga.generations_evolved(), 6);
    // Each run reported once.
    assert_eq!(
        rec.terminated(),
        vec![
            (TerminationCause::CallbackRequested, 2),
            (TerminationCause::GenerationLimitReached, 6)
        ]
    );
}

#[test]
fn island_error_run_fires_no_end_hook() {
    // A zero-island configuration fails validation: no hook, accessors untouched.
    let rec = Arc::new(Recorder::default());
    let island_config = IslandConfiguration::new().with_num_islands(0);
    let mut ga = IslandGa::<Binary>::new(island_config, island_cfg(3))
        .with_initialization_fn(binary_random_initialization)
        .with_fitness_fn(|_: &[BinaryGene]| 1.0)
        .with_observer(Arc::clone(&rec) as Arc<dyn IslandGaObserver<Binary> + Send + Sync>);
    assert!(ga.run_with_callback(None::<Cb>, 0).is_err());
    assert!(rec.events().is_empty());
    assert_eq!(ga.termination_cause(), TerminationCause::NotTerminated);
    assert_eq!(ga.generations_evolved(), 0);
}

#[test]
fn island_error_run_after_a_successful_run_resets_the_accessors() {
    // The reset must happen before validation: an engine that already ran reports
    // `NotTerminated` / 0 after a run that fails validation, not the last run's values.
    let rec = Arc::new(Recorder::default());
    let mut ga = island_engine(vec![island_cfg(3)], 0, &rec);
    ga.run().unwrap();
    assert_eq!(
        ga.termination_cause(),
        TerminationCause::GenerationLimitReached
    );
    assert_eq!(ga.generations_evolved(), 3);
    let events_after_ok_run = rec.events().len();

    ga.island_config.num_islands = 0;
    assert!(ga.run().is_err());
    assert_eq!(ga.termination_cause(), TerminationCause::NotTerminated);
    assert_eq!(ga.generations_evolved(), 0);
    assert_eq!(rec.events().len(), events_after_ok_run, "no hook on Err");
}

/// The best can jump over the target: every individual scores 5, on the far side of
/// the target in both directions, and `FixedFitness` still needs the target itself.
#[test]
fn island_stops_when_the_best_is_past_the_target() {
    for (problem_solving, target, cause) in [
        (
            ProblemSolving::Maximization,
            4.5,
            TerminationCause::FitnessTargetReached,
        ),
        (
            ProblemSolving::Minimization,
            5.5,
            TerminationCause::FitnessTargetReached,
        ),
        (
            ProblemSolving::Maximization,
            5.5,
            TerminationCause::GenerationLimitReached,
        ),
        (
            ProblemSolving::Minimization,
            4.5,
            TerminationCause::GenerationLimitReached,
        ),
        (
            ProblemSolving::FixedFitness,
            4.5,
            TerminationCause::GenerationLimitReached,
        ),
    ] {
        let config = island_cfg(5)
            .with_problem_solving(problem_solving)
            .with_fitness_target(target);
        let mut ga =
            IslandGa::<Binary>::new(IslandConfiguration::new().with_num_islands(2), config)
                .with_initialization_fn(binary_random_initialization)
                .with_fitness_fn(|_: &[BinaryGene]| 5.0)
                .build()
                .expect("valid configuration");
        ga.run().expect("run should succeed");
        assert_eq!(
            ga.termination_cause(),
            cause,
            "{problem_solving:?}, target {target}"
        );
    }
}

// ============================================================================
// Phase 95: operator compatibility checks (GitHub #308)
// ============================================================================

/// Default configuration for the permutation tests: 20 individuals of 8 genes.
fn permutation_config() -> GaConfiguration {
    GaConfiguration::default()
        .with_population_size(20)
        .with_chromosome_length(ChromosomeLength::Fixed(8))
}

/// An `IslandGa` over `UniqueChromosome` with one `GaConfiguration` per entry.
fn permutation_island(
    num_islands: usize,
    configs: Vec<GaConfiguration>,
) -> IslandGa<UniqueChromosome<i32>> {
    let alphabet: Vec<i32> = (0..8).collect();
    IslandGa::<UniqueChromosome<i32>>::with_heterogeneous_configs(
        IslandConfiguration::new().with_num_islands(num_islands),
        configs,
    )
    .with_initialization_fn(move |_, _| unique_random_initialization(&alphabet))
    .with_fitness_fn(|dna: &[UniqueGenotype<i32>]| dna.len() as f64)
}

/// The text `Ga::build()` gives for `config` on `UniqueChromosome<i32>`.
fn expected_compat_message(config: &GaConfiguration) -> String {
    match operator_compat_check::<UniqueChromosome<i32>>(config) {
        Err(GaError::ConfigurationError(text)) => text,
        other => panic!("the configuration must be rejected by operator_compat_check: {other:?}"),
    }
}

#[test]
fn operator_compat_rejects_the_default_crossover_at_build() {
    // The default crossover is `Uniform`, which `UniqueChromosome` does not allow.
    let config = permutation_config();
    let expected = expected_compat_message(&config);

    let error = permutation_island(2, vec![config]).build().err();

    assert_eq!(
        error,
        Some(GaError::ConfigurationError(format!(
            "{expected} (config index 0)"
        )))
    );
}

/// 8 genes, population 20 and the given operators, always mutating.
fn permutation_config_with(crossover: Crossover, mutation: Mutation) -> GaConfiguration {
    permutation_config()
        .with_number_of_couples(8)
        .with_max_generations(10)
        .with_selection_method(Selection::Tournament)
        .with_survivor_method(Survivor::Fitness)
        .with_problem_solving(ProblemSolving::Maximization)
        .with_crossover_method(crossover)
        .with_mutation_method(mutation)
        .with_mutation_probability_max(1.0)
}

fn is_permutation(dna: &[UniqueGenotype<i32>]) -> bool {
    let mut values: Vec<i32> = dna.iter().map(|gene| gene.value).collect();
    values.sort_unstable();
    values == (0..8).collect::<Vec<i32>>()
}

#[test]
fn operator_compat_rejects_an_invalid_mutation_at_build() {
    let config = permutation_config_with(Crossover::Order, Mutation::Insertion);
    let expected = expected_compat_message(&config);
    assert!(expected.contains("Mutation::Insertion"), "{expected}");

    let error = permutation_island(2, vec![config]).build().err();

    assert_eq!(
        error,
        Some(GaError::ConfigurationError(format!(
            "{expected} (config index 0)"
        )))
    );
}

#[test]
fn operator_compat_gives_the_same_error_from_build_validate_and_run() {
    let config = permutation_config_with(Crossover::Uniform, Mutation::Swap);
    let expected = Some(GaError::ConfigurationError(format!(
        "{} (config index 0)",
        expected_compat_message(&config)
    )));

    // Each call is made on an engine that did not go through `build()` first.
    assert_eq!(
        permutation_island(2, vec![config.clone()]).build().err(),
        expected
    );
    assert_eq!(
        permutation_island(2, vec![config.clone()]).validate().err(),
        expected
    );
    assert_eq!(permutation_island(2, vec![config]).run().err(), expected);
}

#[test]
fn operator_compat_checks_entries_beyond_num_islands() {
    // Two islands, three configurations: only the third one is invalid.
    let valid = permutation_config_with(Crossover::Order, Mutation::Swap);
    let invalid = permutation_config_with(Crossover::Uniform, Mutation::Swap);
    let expected = expected_compat_message(&invalid);

    let error = permutation_island(2, vec![valid.clone(), valid, invalid])
        .build()
        .err();

    assert_eq!(
        error,
        Some(GaError::ConfigurationError(format!(
            "{expected} (config index 2)"
        )))
    );
}

#[test]
fn operator_compat_keeps_the_older_error_of_a_later_config() {
    // Config 0 has an invalid operator, config 1 a population no larger than
    // `migration_count`: the older error is still the one returned.
    let invalid_operator = permutation_config_with(Crossover::Uniform, Mutation::Swap);
    let small_population =
        permutation_config_with(Crossover::Order, Mutation::Swap).with_population_size(2);
    let island_config = IslandConfiguration::new()
        .with_num_islands(2)
        .with_migration_count(2);
    let alphabet: Vec<i32> = (0..8).collect();
    let engine = IslandGa::<UniqueChromosome<i32>>::with_heterogeneous_configs(
        island_config,
        vec![invalid_operator, small_population],
    )
    .with_initialization_fn(move |_, _| unique_random_initialization(&alphabet))
    .with_fitness_fn(|dna: &[UniqueGenotype<i32>]| dna.len() as f64);

    assert!(matches!(
        engine.validate(),
        Err(GaError::InvalidIslandConfiguration(_))
    ));
}

#[test]
fn operator_compat_run_with_valid_operators_keeps_permutations() {
    let config = permutation_config_with(Crossover::Order, Mutation::Swap);
    let island_config = IslandConfiguration::new()
        .with_num_islands(2)
        .with_migration_interval(2)
        .with_migration_count(2);
    let alphabet: Vec<i32> = (0..8).collect();
    let mut engine = IslandGa::<UniqueChromosome<i32>>::new(island_config, config)
        .with_initialization_fn(move |_, _| unique_random_initialization(&alphabet))
        .with_fitness_fn(|dna: &[UniqueGenotype<i32>]| {
            dna.iter()
                .enumerate()
                .map(|(position, gene)| position as f64 * f64::from(gene.value))
                .sum()
        })
        .build()
        .expect("Order and Swap are valid for a permutation");

    let best = engine.run().expect("the run completes");

    // 10 generations with a migration every 2: at least one migration happened.
    assert!(is_permutation(best.dna()), "corrupt best: {:?}", best.dna());
    assert_eq!(engine.islands.len(), 2);
    for island in &engine.islands {
        assert!(!island.chromosomes.is_empty());
        for chromosome in &island.chromosomes {
            assert!(
                is_permutation(chromosome.dna()),
                "corrupt individual: {:?}",
                chromosome.dna()
            );
        }
    }
}
