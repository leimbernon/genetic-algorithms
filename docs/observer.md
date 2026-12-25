# Observers

> Follow a run while it goes on: logs, metrics or your own code.

## Overview

An observer has a method for each step of a run. Every method does nothing by default, so write only the ones you need. They take `&self` and the type has to be `Send + Sync`: keep state in atomics or a `Mutex`.

```rust
use genetic_algorithms::chromosomes::{Binary, ChromosomeLength};
use genetic_algorithms::ga::{Ga, TerminationCause};
use genetic_algorithms::initializers::binary_random_initialization;
use genetic_algorithms::observer::GaObserver;
use genetic_algorithms::stats::GenerationStats;
use genetic_algorithms::traits::{ChromosomeT, ConfigurationT, StoppingConfig};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

#[derive(Default)]
struct Improvements(AtomicUsize);

impl<U: ChromosomeT> GaObserver<U> for Improvements {
    fn on_new_best(&self, generation: usize, best: &U) {
        self.0.fetch_add(1, Ordering::Relaxed);
        println!("generation {generation}: {}", best.fitness());
    }
    fn on_run_end(&self, cause: TerminationCause, stats: &[GenerationStats]) {
        println!("{cause:?} after {} generations", stats.len());
    }
}

let improvements = Arc::new(Improvements::default());
let mut ga = Ga::<Binary>::new()
    .with_population_size(50)
    .with_chromosome_length(ChromosomeLength::Fixed(32))
    .with_max_generations(20)
    .with_initialization_fn(binary_random_initialization)
    .with_fitness_fn(|dna| dna.iter().filter(|g| g.value).count() as f64)
    .with_observer(improvements.clone())
    .build()
    .unwrap();
ga.run().unwrap();
println!("{} improvements", improvements.0.load(Ordering::Relaxed));
```

## Which trait each engine uses

| Engine | Trait |
|--------|-------|
| `Ga`, `GpGa`, `CmaEngine`, `PsoEngine`, `EdaEngine`, `EdaRealEngine`, `HillClimbEngine`, `PermutateEngine` | `GaObserver` |
| `IslandGa` | `IslandGaObserver` |
| `Nsga2Ga` | `Nsga2Observer` |
| `Nsga3Ga` | `Nsga3Observer` |
| `MoeaDGa` | `MoeaDObserver` |
| `Spea2Ga` | `Spea2Observer` |
| `SmsEmoaGa` | `SmsEmoaObserver` |
| `IbeaGa` | `IbeaObserver` |
| `DeEngine`, `ScatterEngine`, `CellularEngine`, `AlpsEngine`, `IslandNsga2Ga` | none |

Attach it with `with_observer(Arc::new(...))`.

`CmaEngine`, `PsoEngine`, `EdaEngine` and `EdaRealEngine` also take an observer for their own events: `with_cma_observer`, `with_pso_observer` and `with_eda_observer` (the last on both EDA engines). It is a second slot, so it can be attached together with the `GaObserver`, and both are notified in the same run. Attaching either one does not change a seeded result. These three traits are not part of `AllObserver`.

## `GaObserver`

| Hook | When it is called |
|------|-------------------|
| `on_run_start` | Before the first generation |
| `on_generation_start` | At the start of each generation |
| `on_selection_complete` | After parent selection |
| `on_crossover_complete` | After crossover |
| `on_mutation_complete` | After mutation |
| `on_fitness_evaluation_complete` | After the evaluation |
| `on_survivor_selection_complete` | After survivor selection |
| `on_new_best` | When the best solution improves |
| `on_stagnation` | In each generation without improvement |
| `on_extension_triggered` | When an extension strategy acts |
| `on_local_search` | After local search, with its statistics |
| `on_restart` | When `CmaEngine` restarts |
| `on_generation_end` | At the end of each generation, with its statistics |
| `on_run_end` | At the end, with the cause and all the statistics |

An engine calls only the hooks of the steps it has. `GenerationStats::avg_node_count` is the mean size of the trees in `GpGa`, and `0.0` in the other engines.

## The other traits

| Trait | Hooks |
|-------|-------|
| `IslandGaObserver` | `on_island_run_start`, `on_island_run_end`, `on_island_generation_end`, `on_migration_triggered`, `on_island_run_terminated` |
| `Nsga2Observer` | `on_pareto_front_assigned`, `on_non_dominated_sort_complete`, `on_crowding_distance_calculated`, `on_nsga2_run_terminated` |
| `Nsga3Observer`, `MoeaDObserver` | `on_pareto_front_assigned`, `on_non_dominated_sort_complete` |
| `Spea2Observer` | `on_fitness_assigned`, `on_archive_updated` |
| `SmsEmoaObserver` | `on_hypervolume_contribution_assigned`, `on_steady_state_removal` |
| `IbeaObserver` | `on_indicator_fitness_assigned`, `on_environmental_selection` |
| `CmaObserver` (`CmaEngine`) | `on_sigma_updated`, `on_covariance_updated`, `on_eigendecomposition_complete` |
| `PsoObserver` (`PsoEngine`) | `on_velocity_updated`, `on_personal_best_updated`, `on_global_best_updated` |
| `EdaObserver` (`EdaEngine`, `EdaRealEngine`) | `on_model_updated`, `on_offspring_sampled` |

`on_island_run_terminated` and `on_nsga2_run_terminated` are called once at the end of every run that returns `Ok`, with the cause and the number of generations executed.

`on_eigendecomposition_complete` is called only in the generations that decompose, and only when a `CmaObserver` is attached, because it reads a clock. It is not called on `wasm32`, which has no clock. The condition number of `on_covariance_updated` comes from the last decomposition, so it can be a few generations old. The hooks of `PsoObserver` come in this order inside a generation: the personal bests, then the velocities, then the global best.

## Built-in observers

| Observer | What it does | Feature |
|----------|--------------|---------|
| `LogObserver` | Writes to the `log` crate | `logging` (default) |
| `MetricsObserver` | Counters, gauges and histograms with the `metrics` crate | `observer-metrics` |
| `TracingObserver` | Spans and events with the `tracing` crate | `observer-tracing` |
| `CompositeObserver` | Calls several observers | — |
| `NoopObserver` | Nothing | — |

`LogObserver` implements `GaObserver` and the traits of the other engines in the first table above; it does not implement `CmaObserver`, `PsoObserver` or `EdaObserver`. The others implement `GaObserver`, `IslandGaObserver` and `Nsga2Observer`; `MetricsObserver` and `TracingObserver` report only the hooks of `GaObserver`.

`CompositeObserver` accepts types that implement those three traits, which is what `AllObserver` means. An empty `impl` is enough for the ones you do not use:

```rust
use genetic_algorithms::chromosomes::Binary;
use genetic_algorithms::observer::{
    CompositeObserver, GaObserver, IslandGaObserver, LogObserver, Nsga2Observer,
};
use genetic_algorithms::traits::ChromosomeT;
use std::sync::Arc;

struct Mine;
impl<U: ChromosomeT> GaObserver<U> for Mine {
    fn on_run_start(&self) {
        println!("start");
    }
}
impl<U: ChromosomeT> IslandGaObserver<U> for Mine {}
impl<U: ChromosomeT> Nsga2Observer<U> for Mine {}

let both = CompositeObserver::<Binary>::new().add(Arc::new(LogObserver)).add(Arc::new(Mine));
assert_eq!(both.observer_count(), 2);
```

## Performance

- Without an observer, the engine does not measure the duration of each step.
- The hooks run inside the loop, so a slow one makes the run slower.
- On wasm32 there is no clock, and the durations are zero.

## See Also

- [Engines](engines.md)
- [Hall of Fame](hall_of_fame.md)
- [docs.rs/genetic_algorithms::observer](https://docs.rs/genetic_algorithms/latest/genetic_algorithms/observer/index.html)
