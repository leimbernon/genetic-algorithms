<!-- generated-by: gsd-doc-writer -->
# Architecture

## System Overview

`genetic_algorithms` is a Rust library for evolutionary computation. It exposes a single-objective GA (`Ga<U>`), a multi-objective engine (NSGA-II via `Nsga2Ga<U>`), and five alternative population models — Island Model, Island+NSGA-II, Differential Evolution, Cellular GA, and ALPS — plus a Scatter Search engine, all generic over user-defined chromosome and gene types. The library's primary inputs are a fitness function and an initialization function; its primary output is a `Population<U>` containing the best individuals found across all generations. The architecture follows a layered style: core traits at the bottom, operator implementations in the middle, and engine orchestrators at the top.

## Component Diagram

```mermaid
graph TD
    User["User Code"] --> Engines
    Engines["Engines (ga / nsga2 / island / island_nsga2 / de / cellular / alps / scatter)"]
    Engines --> OpsFactory["Operator Factories\n(selection / crossover / mutation / survivor / extension)"]
    Engines --> Population["Population\n(population.rs)"]
    Engines --> Observer["Observer System\n(observe/)"]
    OpsFactory --> Traits["Core Traits\n(ChromosomeT / GeneT / Operator Traits)"]
    Population --> Traits
    Types["Types\n(types/chromosomes / types/genotypes)"] --> Traits
    Config["Configuration\n(configuration.rs / ConfigurationT)"] --> Engines
    Niching["Niching\n(niching/)"] --> Engines
    Extension["Extension\n(extension/)"] --> OpsFactory
    Stats["Stats\n(stats.rs)"] --> Engines
    Checkpoint["Checkpoint\n(observe/checkpoint.rs)\n[serde feature]"] --> Engines
    RNG["RNG\n(rng.rs)"] --> Engines
    Validators["Validators\n(validators/)"] --> Engines
```

## Data Flow

A typical single-objective run follows this path:

1. The caller constructs a `Ga<U>` via the `ConfigurationT` fluent builder, supplying an initialization function and a fitness function.
2. `Ga::run()` delegates to `Ga::run_with_callback()`, which first calls `validators::validator_factory` to reject invalid configuration early.
3. If the population is empty, the initialization function is called to generate the initial `Vec<U>` of chromosomes. The optional RNG seed (`rng.rs`) is applied before any random operation: it sets the legacy global seed, and inside the run `Ga` draws from per-run streams keyed by generation, stage and work item, so a seeded run gives the same result at any thread count.
4. Initial fitness is calculated in parallel via `rayon` using the installed fitness function.
5. For each generation the following steps execute in order:
   1. **Selection** — `selection::factory()` picks parent pairs using the configured `Selection` variant.
   2. **Crossover + Mutation** — `parent_crossover()` applies `crossover::factory()` and `mutation::factory_with_params()` in parallel via rayon, producing offspring.
   3. **Population merge** — offspring are appended to the parent population.
   4. **Elitism** — the top-N elite individuals are extracted before survivor selection.
   5. **Survivor selection** — `survivor::factory()` trims the merged population back to the configured size.
   6. **Elitism reinsertion** — elite individuals replace the worst survivors.
   7. **Adaptive GA** — crossover and mutation probabilities are recalculated if `adaptive_ga` is enabled.
   8. **Niching** — fitness sharing is applied if `NichingConfiguration` is present and enabled.
   9. **Best chromosome update** — a linear scan over fitness values updates `Population::best_chromosome`.
   10. **Statistics** — `GenerationStats::from_fitness_values()` captures best, worst, avg, std_dev, and diversity.
   11. **Dynamic mutation** — mutation probability is adjusted based on population diversity if enabled.
   12. **Extension** — if diversity falls below the threshold, `extension::factory()` fires (MassExtinction, MassGenesis, etc.) and an `ExtensionEvent` is sent to the observer.
   13. **Observer hooks** — `GaObserver` hooks fire at each stage (selection, crossover, mutation, fitness, survivor, generation-end).
   14. **Checkpoint** — if `save_progress` is enabled and the `serde` feature is active, a snapshot is serialised to disk.
   15. **Callback + stopping criteria** — the user callback is invoked periodically; stopping conditions (generation limit, fitness target, stagnation, convergence, time limit) are checked and may set a `TerminationCause`.

## Key Abstractions

| Abstraction | File | Description |
|-------------|------|-------------|
| `ChromosomeT` | `src/traits/chromosome.rs` | Core trait for any chromosome. Provides `dna()`, `dna_mut()`, `set_dna(Cow<[Gene]>)`, `fitness()`, `age()`, and `calculate_fitness()`. `Cow` enables zero-copy DNA moves. |
| `GeneT` | `src/traits/gene.rs` | Minimal gene trait. Requires `id() -> i32` and `set_id()`. Bounds: `Default + Clone + Sync + Send`. |
| `SelectionOperator` | `src/traits/operators.rs` | `select(&[U], couples, threads) -> Vec<(usize, usize)>`. |
| `CrossoverOperator` | `src/traits/operators.rs` | `crossover(&U, &U) -> Result<Vec<U>, GaError>`. |
| `MutationOperator` | `src/traits/operators.rs` | `mutate(&mut U, step, sigma) -> Result<(), GaError>`. |
| `SurvivorOperator` | `src/traits/operators.rs` | `select_survivors(&mut Vec<U>, pop_size, limits) -> Result<(), GaError>`. |
| `ExtensionOperator` | `src/traits/operators.rs` | `apply_extension(&mut Vec<U>, pop_size, problem, config) -> Result<(), GaError>`. |
| `ConfigurationT` | `src/traits/configuration.rs` | Supertrait combining `SelectionConfig`, `CrossoverConfig`, `MutationConfig`, `StoppingConfig`, `NichingConfig`, `ElitismConfig`, `ExtensionConfig`. Implemented by all engine builders. |
| `GaObserver<U>` | `src/observe/observer/mod.rs` | Structured lifecycle observer with 12 hooks (run start/end, generation start/end, per-operator timing, new-best, stagnation, extension). Stored as `Arc<dyn GaObserver + Send + Sync>`. |
| `GaError` | `src/error.rs` | Unified error enum returned by all fallible operations. |
| `GenerationStats` | `src/stats.rs` | Per-generation fitness metrics (best, worst, avg, std_dev, diversity, dynamic_mutation_probability). |

## Operator Dispatch Pattern

Every operator category follows the same **enum + factory function** pattern to provide runtime dispatch without vtable overhead in the common case:

```rust
// Caller configures via enum variant
.with_selection_method(Selection::Tournament)

// Engine dispatches to a concrete impl
let parents = selection::factory(
    &population.chromosomes,
    configuration.selection_configuration,
    number_of_threads,
)?;
```

The concrete operator structs live in `src/operations/<type>/` subdirectories. Custom operators can be implemented by providing a type that satisfies the corresponding `*Operator` trait; the engine accepts them via the `with_*_fn` builder overrides where available.

## Engines

| Engine | Module | Description |
|--------|--------|-------------|
| `Ga<U>` | `src/engines/ga/` | Single-population single-objective GA. The primary entry point. Split from a single 3342-line file in Phase 69 Action #4 into 11 submodules (mod.rs, lifecycle.rs, generation.rs, adaptive.rs, aos.rs, extension.rs, cache.rs, batch.rs, stats.rs, observer.rs, stopping.rs); `constraint_handling.rs` and `memetic.rs` have been added since, making 13. See `.planning/intel/ga-internals.md` for per-submodule responsibilities and visibility rules. |
| `Nsga2Ga<U>` | `src/engines/nsga2/` | NSGA-II for multi-objective optimization. Uses `ParetoIndividual<U>` wrapper, non-dominated sorting, and crowding-distance survivor selection. |
| `Nsga3Ga<U>` | `src/engines/nsga3/` | NSGA-III: reference-point based selection for many-objective (3+) problems with Das-Dennis weights and ASF normalization. |
| `MoeaDGa<U>` | `src/engines/moead/` | MOEA/D: decomposes the multi-objective problem into scalar sub-problems via Tchebycheff, PBI, or weighted-sum aggregation. |
| `Spea2Ga<U>` | `src/engines/spea2/` | SPEA2: strength-Pareto approach with an external archive and k-nearest neighbour density estimation. |
| `SmsEmoaGa<U>` | `src/engines/sms_emoa/` | SMS-EMOA: steady-state (µ+1) MOEA that selects the individual with the smallest hypervolume contribution for removal. |
| `IbeaGa<U>` | `src/engines/ibea/` | IBEA: indicator-based MOEA using the I_eps+ binary indicator with exponential fitness scaling. |
| `IslandGa<U>` | `src/engines/island/` | Island model: N independent `Ga` populations evolve in parallel via rayon with periodic migration. Topology is configurable (ring, fully connected, etc.). |
| `IslandNsga2Ga<U>` | `src/engines/island/nsga2.rs` | Island Model + NSGA-II: N independent NSGA-II populations with periodic Pareto-aware migration. Returns the global Pareto front. |
| `DeEngine<U>` | `src/engines/de/` | Differential Evolution with 5 mutation strategies (`DE/rand/1`, etc.), 2 crossover modes (binomial/exponential), and JADE/L-SHADE adaptive parameter control. |
| `CellularEngine<U>` | `src/engines/cellular/` | Cellular GA: individuals placed on a 2-D toroidal grid; evolution occurs through local neighbourhood interactions. |
| `AlpsEngine<U>` | `src/engines/alps/` | Age-Layered Population Structure: population stratified into age layers with 3 age schemes, cross-layer mating, and periodic injection of fresh individuals into the youngest layer. |
| `ScatterEngine<U>` | `src/engines/scatter/` | Scatter Search: maintains a small reference set of high-quality and diverse solutions; generates candidates by linear combination and optional local search. |
| `GpGa<N>` | `src/engines/gp/` | Genetic Programming: evolves tree-structured `GpChromosome<N>` programs over a user-defined `GpNode` primitive set. Subtree crossover, subtree/point/hoist mutation, ramped half-and-half initialization, hard depth/node-count bloat limits. |

## Observer System

The `GaObserver<U>` trait (`src/observe/observer/mod.rs`) is the preferred observability mechanism. Observers are attached to engines as `Arc<dyn GaObserver<U> + Send + Sync>`, enabling safe sharing across rayon island threads.

The 12 hooks on the base `GaObserver<U>` trait are:

| Hook | When it fires |
|------|--------------|
| `on_run_start` | Once before the first generation |
| `on_generation_start` | Start of each generation, before any operators |
| `on_selection_complete` | After parent selection |
| `on_crossover_complete` | After crossover produces offspring |
| `on_mutation_complete` | After mutation is applied |
| `on_fitness_evaluation_complete` | After fitness evaluation of new population |
| `on_survivor_selection_complete` | After survivor selection prunes population |
| `on_new_best` | When the population's best fitness improves |
| `on_stagnation` | Each time the stagnation counter increments |
| `on_extension_triggered` | When an extension strategy fires |
| `on_generation_end` | End of each generation, after statistics collected |
| `on_run_end` | Once after the GA loop exits |

Built-in observer implementations:

| Type | File | Description |
|------|------|-------------|
| `NoopObserver` | `src/observe/observer/mod.rs` | Zero-sized no-op. Zero overhead. |
| `LogObserver` | `src/observe/observer/log.rs` | Emits structured log output at each hook via the `log` crate. |
| `TracingObserver` | `src/observe/observer/tracing_observer.rs` | Emits `tracing` spans and events. Requires `observer-tracing` feature. |
| `MetricsObserver` | `src/observe/observer/metrics_observer.rs` | Records metrics via `metrics` crate. Requires `observer-metrics` feature. |
| `CompositeObserver` | `src/observe/observer/composite.rs` | Fans out to multiple `AllObserver` implementations. |

The engine-specific `IslandGaObserver<U>` and `Nsga2Observer<U>` traits extend the base set with engine-specific hooks (migration events, Pareto front assignments, crowding distance callbacks). The `AllObserver<U>` supertrait combines all three observer traits and is the bound used by `CompositeObserver`.

## Directory Structure

```
src/
├── engines/           # GA engine orchestrators
│   ├── ga/            # Single-objective GA (Ga<U>) — 13 submodules (Phase 69 Action #4, Phase 91)
│   │   ├── mod.rs         # Ga struct, builders, build, run, run_with_callback, stats, hall_of_fame
│   │   ├── lifecycle.rs   # init_population, initialize_random, initialize_with_seeds, finalise helpers
│   │   ├── generation.rs  # Per-generation loop body (selection → crossover → mutation → survivor → elitism → niching → best-update)
│   │   ├── adaptive.rs    # Adaptive crossover/mutation probability updates
│   │   ├── aos.rs         # Adaptive Operator Selection credit/reward updates
│   │   ├── extension.rs   # Extension trigger and diversity-check helper
│   │   ├── cache.rs       # Fitness cache lookup and insertion helpers
│   │   ├── constraint_handling.rs # Feasibility rules, penalties, Adaptive window and best update; shared by both run loops
│   │   ├── memetic.rs     # Local search step
│   │   ├── batch.rs       # batch_evaluate<U>() free function
│   │   ├── stats.rs       # GenerationStats collection per generation
│   │   ├── observer.rs    # Observer hook dispatch (dispatch() free function)
│   │   └── stopping.rs    # limit_reached<U>() and stopping criteria check
│   ├── nsga2/         # NSGA-II multi-objective engine
│   ├── nsga3/         # NSGA-III many-objective engine
│   ├── moead/         # MOEA/D decomposition-based engine
│   ├── spea2/         # SPEA2 strength-Pareto engine
│   ├── sms_emoa/      # SMS-EMOA hypervolume-based engine
│   ├── ibea/          # IBEA indicator-based engine
│   ├── multi_objective/ # Shared MO utilities (dominance, indicators, reference points)
│   │   └── run_outcome.rs # RunOutcome<F>: front + generations evolved + termination cause, returned by the NSGA-II run_with_callback
│   ├── island/        # Island model (multi-population + migration)
│   │   └── nsga2.rs   # Island + NSGA-II engine (IslandNsga2Ga<U>)
│   ├── de/            # Differential Evolution engine
│   ├── cellular/      # Cellular GA engine
│   ├── alps/          # Age-Layered Population Structure engine
│   ├── scatter/       # Scatter Search engine
│   ├── gp/            # Genetic Programming engine (GpGa<N>, GpChromosome<N>, GpNode, Node<N>, MathNode, BoolNode)
│   └── run_control.rs # Crate-private wall-clock limit and callback schedule shared by the island and NSGA-II run loops
├── operations/        # Operator implementations and dispatch factories
│   ├── selection/     # Selection operator implementations
│   ├── crossover/     # Crossover operator implementations
│   │   └── variable_length.rs  # VariableLength(AlignmentStrategy) crossover
│   ├── mutation/      # Mutation operator implementations
│   │   └── length_mutation.rs  # Insertion / Deletion variable-length mutations
│   ├── survivor/      # Survivor selection implementations
│   │   └── parsimony.rs        # Parsimony pressure fitness adjustment
│   └── extension/     # Extension strategy implementations
├── traits/            # Core trait definitions
│   ├── chromosome.rs  # ChromosomeT
│   ├── gene.rs        # GeneT
│   ├── operators.rs   # Operator traits
│   └── configuration.rs # ConfigurationT and sub-traits
├── types/             # Concrete chromosome and gene types
│   ├── chromosomes/   # Binary, Range<T>, List<T> chromosomes; ChromosomeLength enum
│   └── genotypes/     # Binary, Range<T>, List<T> genes
├── observe/           # Observability subsystem
│   ├── observer/      # GaObserver trait + implementations
│   ├── reporter/      # Legacy Reporter trait (SimpleReporter, DurationReporter, NoopReporter)
│   ├── checkpoint.rs  # Serde-based checkpointing (serde feature)
│   └── visualization/ # Optional visualization (visualization feature)
├── niching/           # Fitness sharing (niching) implementation
├── extension/         # Extension configuration
├── configuration.rs   # GaConfiguration and sub-structs
├── population.rs      # Population<U> container and best-tracking
├── stats.rs           # GenerationStats
├── error.rs           # GaError enum
├── rng.rs             # Legacy global seed + per-run streams used by Ga inside a run
├── initializers.rs    # Built-in initialization helpers (delegates to initializers/)
├── fitness.rs         # Fitness function wrapper types
└── validators/        # Configuration validation
```

Each engine owns its own `configuration.rs`; shared configuration lives in the top-level `src/configuration.rs`. Operator implementations are always isolated to their own file under `src/operations/<type>/` so that adding a new variant requires touching only the enum, the factory function, and the new implementation file.
