use genetic_algorithms::chromosomes::Binary;
use genetic_algorithms::configuration::GaConfiguration;
use genetic_algorithms::island::configuration::IslandConfiguration;
use genetic_algorithms::island::IslandGa;
use genetic_algorithms::traits::ConfigurationT;

use genetic_algorithms::configuration::ProblemSolving;
use genetic_algorithms::ga::TerminationCause;
use genetic_algorithms::genotypes::Binary as BinaryGene;
use genetic_algorithms::initializers::binary_random_initialization;
use genetic_algorithms::observer::IslandGaObserver;
use genetic_algorithms::operations::{Crossover, Mutation, Selection, Survivor};
use genetic_algorithms::stats::GenerationStats;
use genetic_algorithms::traits::{
    CrossoverConfig, MutationConfig, SelectionConfig, StoppingConfig,
};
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
