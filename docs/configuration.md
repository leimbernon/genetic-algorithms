<!-- generated-by: gsd-doc-writer -->
# Configuration

> All tunable parameters for the `genetic_algorithms` library, with defaults and builder API.

## Overview

The configuration system controls every aspect of a GA run: population size, operator choice,
stopping criteria, checkpointing, niching, and diversity control. Every setting has a
sensible default; start with those and override only what your problem requires.

The primary entry point is `GaConfiguration`, which implements the `ConfigurationT` supertrait
and all focused sub-traits (`SelectionConfig`, `CrossoverConfig`, `MutationConfig`, etc.).
You typically build configuration through the `Ga::new()` fluent API rather than constructing
structs directly.

### Feature flags

Some configuration options require optional Cargo features:

| Feature            | Enables |
|--------------------|---------|
| `serde`            | Checkpoint serialization (`SaveProgressConfiguration`), all config types derive `Serialize`/`Deserialize` |
| `observer-tracing` | `tracing` crate integration for structured spans |
| `observer-metrics` | `metrics` crate integration for counters and gauges |
| `visualization`    | `plotters`-backed chart output |
| `benchmarks`       | Standard test functions; see [Benchmarks](benchmarks.md) |
| `logging` (default) | Messages through the `log` crate, and `LogObserver` |
| `parallel` (default) | Parallel evaluation with `rayon` |

Enable features in `Cargo.toml`:

```toml
genetic_algorithms = { version = "3.2.0", features = ["serde"] }
```

---

## Environment Variables

This library does not read environment variables. `rayon`, which runs the parallel work, reads
`RAYON_NUM_THREADS`.

The library writes messages through the `log` crate and does not install a logger. Your program
does that, for example with `env_logger`, and then `RUST_LOG` filters the messages.

---

## Config File Format

There is no external config file format. Configuration is expressed entirely in Rust via the
builder API or by constructing `GaConfiguration` directly. When the `serde` feature is enabled,
a `GaConfiguration` can be serialized to/from JSON for checkpoint purposes.

---

## Core Types

### `ProblemSolving`

Optimization direction. Set via `with_problem_solving()`.

| Variant        | Meaning |
|----------------|---------|
| `Minimization` | Lower fitness values are better (default) |
| `Maximization` | Higher fitness values are better |
| `FixedFitness` | The fitness closest to `with_fitness_target()` is better, from either side; stop when it is reached |

---

## `GaConfiguration` Reference

`GaConfiguration` is the top-level configuration struct for the single-population GA engine (`Ga<U>`).

`GaConfiguration::default()` gives the defaults listed in the tables below.

### General settings

| Builder method | Field | Default | Description |
|----------------|-------|---------|-------------|
| `with_adaptive_ga(bool)` | `adaptive_ga` | `false` | Enable adaptive crossover/mutation probabilities |
| `with_threads(usize)` | `number_of_threads` | `1` | Kept for compatibility; does not change the thread count. The rayon pool decides it (global pool or a dedicated `ThreadPool` with `install`) |
| `with_survivor_method(Survivor)` | `survivor` | `Survivor::Fitness` | Survivor-selection strategy |
| `with_elitism(usize)` | `elitism_count` | `0` | Best individuals preserved unchanged |
| `with_rng_seed(u64)` | `rng_seed` | `None` | Seed for reproducible runs |

### Limit / problem settings

| Builder method | Field | Default | Description |
|----------------|-------|---------|-------------|
| `with_problem_solving(ProblemSolving)` | `limit_configuration.problem_solving` | `Minimization` | Optimization direction |
| `with_population_size(usize)` | `limit_configuration.population_size` | `0` | Number of individuals per generation |
| `with_chromosome_length(ChromosomeLength)` | `limit_configuration.chromosome_length` | `Fixed(0)` | Chromosome length |
| `with_max_generations(usize)` | `limit_configuration.max_generations` | `100` | Generation cap |
| `with_fitness_target(f64)` | `limit_configuration.fitness_target` | `None` | Target fitness for `FixedFitness` mode |

### Required settings

`population_size` and `chromosome_length` default to `0`, and `Ga::build()` rejects a
configuration where they remain at zero. `number_of_couples` is optional: `Ga`, `IslandGa` and
`GpGa` use half the population when it is not set.

```rust
use genetic_algorithms::chromosomes::{Binary, ChromosomeLength};
use genetic_algorithms::ga::Ga;
use genetic_algorithms::initializers::binary_random_initialization;
use genetic_algorithms::traits::ConfigurationT;

let ga = Ga::<Binary>::new()
    .with_population_size(100)
    .with_chromosome_length(ChromosomeLength::Fixed(10))
    .with_initialization_fn(binary_random_initialization)
    .with_fitness_fn(|dna| dna.iter().filter(|g| g.value).count() as f64)
    .build();
assert!(ga.is_ok());
```

---

## Selection Configuration

Set the selection strategy with `with_selection_method()` and the number of parent pairs with
`with_number_of_couples()`.

| Builder method | Default | Description |
|----------------|---------|-------------|
| `with_selection_method(Selection)` | `Tournament` | How parents are chosen; the list is in [Selection](operators/selection.md) |
| `with_number_of_couples(usize)` | half the population | Parent pairs per generation |
| `with_epsilon_lexicase(f64)` | `0.0` | Tolerance of `Selection::EpsilonLexicase` |
| `with_niche_radius(f64)` | `0.1` | Radius of the diversity-aware lexicase selection |

The temperature of `Selection::Boltzmann` has no builder method. Set
`selection_configuration.boltzmann_temperature` (default `1.0`); see
[Selection](operators/selection.md).

---

## Crossover Configuration

| Builder method | Default | Description |
|----------------|---------|-------------|
| `with_crossover_method(Crossover)` | `Crossover::Uniform` | Crossover strategy |
| `with_crossover_number_of_points(usize)` | `None` | Cut points for `MultiPoint` |
| `with_crossover_probability_max(f64)` | `None` | Static probability (or upper bound with adaptive GA) |
| `with_crossover_probability_min(f64)` | `None` | Lower bound for adaptive GA |
| `with_sbx_eta(f64)` | `None` | Distribution index for `Sbx` (typical: 2–20) |
| `with_blend_alpha(f64)` | `None` | Alpha for `BlendAlpha` (typical: 0.5) |
| `with_undx_sigma_xi(f64)`, `with_undx_sigma_eta(f64)` | `None` | Spread of `Undx` |
| `with_pcx_sigma_eta(f64)`, `with_pcx_sigma_zeta(f64)` | `None` | Spread of `Pcx` |
| `with_crossover_portfolio(Vec<Crossover>)` | `None` | Choose among several; see [AOS](aos.md) |

With `None`, each operator uses its own default. Without a probability, crossover is always applied.
`arithmetic_alpha` (for `Crossover::Arithmetic`, `0.5` when not set) has no builder method: set it in
`crossover_configuration`.

The operators, and the chromosomes each one accepts, are in [Crossover](operators/crossover.md).

---

## Mutation Configuration

| Builder method | Default | Description |
|----------------|---------|-------------|
| `with_mutation_method(Mutation)` | `Mutation::Swap` | Mutation strategy |
| `with_mutation_probability_max(f64)` | `None` | Static probability (or upper bound with adaptive GA) |
| `with_mutation_probability_min(f64)` | `None` | Lower bound for adaptive GA |
| `with_dynamic_mutation(bool)` | `false` | Adjust probability each generation by cardinality |
| `with_mutation_target_cardinality(f64)` | `None` | Target cardinality ratio (0.0–1.0) for dynamic mutation |
| `with_mutation_probability_step(f64)` | `None` | Adjustment step for dynamic mutation |
| `with_mutation_portfolio(Vec<Mutation>)` | `None` | Choose among several; see [AOS](aos.md) |

Without a probability, `Ga` mutates every offspring, and `IslandGa` and the multi-objective engines
use `0.1`.

The parameters of an operator go in its variant:

```rust
use genetic_algorithms::operations::{CreepParams, GaussianParams, Mutation};

let gaussian = Mutation::Gaussian(GaussianParams { sigma: Some(0.2) });
let creep = Mutation::Creep(CreepParams { step: Some(0.5) });
```

The operators, their parameters and the chromosomes each one accepts are in
[Mutation](operators/mutation.md). `Insertion` and `Deletion` need
`with_chromosome_length(ChromosomeLength::Variable { min, max })`.

---

## Survivor Configuration

Set via `with_survivor_method(Survivor)`. Default is `Survivor::Fitness`.

The strategies are in [Survivor](operators/survivor.md).

### Parsimony pressure

Add a length penalty to bias survivor selection toward shorter chromosomes. Does not mutate stored fitness — applies a temporary adjustment for comparison only. With `with_length_penalty(0.01)`, each gene costs 0.01 of fitness.

| Builder Method | Default | Description |
|---------------|---------|-------------|
| `with_length_penalty(f64)` | `None` (disabled) | Parsimony penalty coefficient |

---

## Stopping Criteria

The GA stops when **any** of the following criteria is met.

### Primary criteria (always checked)

| Builder method | Default | Description |
|----------------|---------|-------------|
| `with_max_generations(usize)` | `100` | Stop after this many generations |
| `with_fitness_target(f64)` | `None` | Stop when fitness reaches this value (`FixedFitness` mode) |

### Compound criteria

Each criterion has its own builder method on `StoppingConfig`:

| Builder method | Default | Description |
|----------------|---------|-------------|
| `with_stagnation_limit(usize)` | `None` | Stop after N generations without improvement |
| `with_convergence_threshold(f64)` | `None` | Stop when fitness std dev drops below this value |
| `with_max_duration_secs(f64)` | `None` | Stop after this many seconds |

`max_duration_secs` is honoured by `Ga`, by `IslandGa` (read from the first island configuration; later
ones are ignored), and by `Nsga2Ga` and `IslandNsga2Ga` (read from their `ga_config`, also settable through
their own `with_max_duration_secs`). The clock starts once the initial population has been evaluated (and, on
`IslandNsga2Ga`, ranked), so initialisation time is not counted against the limit. The elapsed time is
checked at the end of every generation, so the generations stop at most one generation after the limit.
A call therefore takes the initialisation, the limit, up to one generation and building the returned
result (for `IslandNsga2Ga`, a merge and sort of all islands). The check is skipped on wasm32.

```rust
use genetic_algorithms::chromosomes::Binary;
use genetic_algorithms::ga::Ga;
use genetic_algorithms::traits::{ConfigurationT, StoppingConfig};

// Stop if no improvement for 50 generations, or after 60 seconds
let ga: Ga<Binary> = Ga::new()
    .with_stagnation_limit(50)
    .with_max_duration_secs(60.0);
```

---

## Adaptive GA

Enabled with `with_adaptive_ga(true)`. When active, crossover and mutation probabilities are
adjusted each generation within the `[probability_min, probability_max]` bounds based on
population performance. Both `probability_max` and `probability_min` must be set when adaptive
GA is enabled.

```rust
use genetic_algorithms::configuration::GaConfiguration;
use genetic_algorithms::traits::{ConfigurationT, CrossoverConfig, MutationConfig};

let config = GaConfiguration::default()
    .with_adaptive_ga(true)
    .with_crossover_probability_max(0.9)
    .with_crossover_probability_min(0.6)
    .with_mutation_probability_max(0.1)
    .with_mutation_probability_min(0.01);
```

---

## Elitism

Set via `with_elitism(usize)`. The top N individuals (by fitness) are extracted before survivor
selection and reinserted unchanged afterwards. Default is `0` (no elitism).

---

## Niching (Fitness Sharing)

Fitness sharing reduces the effective fitness of individuals that are too similar to their
neighbors, promoting population diversity. Configure via the `NichingConfig` trait methods:

| Builder method | Default | Description |
|----------------|---------|-------------|
| `with_niching_enabled(bool)` | `false` | Enable or disable fitness sharing |
| `with_niching_sigma_share(f64)` | `1.0` | Sharing radius: individuals within this distance share fitness |
| `with_niching_alpha(f64)` | `1.0` | Shape parameter — higher values make the sharing function steeper |

`niching_configuration` is `None` by default. Calling any niching builder method initializes it
with defaults.

---

## Extension (Diversity Control)

Extension strategies trigger when population diversity (fitness standard deviation) drops below
`diversity_threshold`, applying a corrective action to restore diversity.

| Builder method | Default | Description |
|----------------|---------|-------------|
| `with_extension_method(Extension)` | `Extension::Noop` | Diversity-rescue strategy |
| `with_extension_diversity_threshold(f64)` | `0.01` | Trigger threshold (fitness std dev) |
| `with_extension_survival_rate(f64)` | `0.1` | Fraction that survives `MassExtinction` |
| `with_extension_mutation_rounds(usize)` | `3` | Mutation rounds for `MassDegeneration` |
| `with_extension_elite_count(usize)` | `1` | Elite individuals protected from the extension event |

The strategies are in [Extension](operators/extension.md).

`extension_configuration` is `None` by default. Any extension builder call initializes it.

---

## Checkpointing (`SaveProgressConfiguration`)

Requires the `serde` feature. When enabled, the GA serializes its state to disk periodically so
a run can be resumed later.

| Builder method | Default | Description |
|----------------|---------|-------------|
| `with_save_progress(bool)` | `false` | Enable periodic checkpoint saving |
| `with_save_progress_interval(usize)` | `0` | How often (in generations) to write a checkpoint |
| `with_save_progress_path(String)` | `""` | Directory path for checkpoint files |

To continue a saved run, give the file to `Ga::with_checkpoint(path)` before `build()`. Set the
fitness function, the initialization function and the operators again: the file does not hold the
functions, and the settings of the builder win. The resumed run does `max_generations` more
generations.

---

## RNG Seed (Reproducibility)

Set via `with_rng_seed(u64)`. When set, all internal random number generators are seeded
deterministically from this value.

For `Ga`, `IslandGa`, `Nsga2Ga` and `IslandNsga2Ga`, the run loops draw from per-run random streams
keyed by the seed, the engine and what the work is, so the result does not depend on thread
scheduling:

- The same seed gives the same result at any thread count.
- The same seed gives the same result with or without the `parallel` feature.
- The thread count is chosen with the rayon pool: a dedicated `rayon::ThreadPool` entered with
  `install`, or `RAYON_NUM_THREADS` for the global pool. `with_threads` does not change it.
- The `number_of_threads` of an island configuration does not change the result either.

The streams of each engine are keyed by:

| Engine | Stream keys |
|--------|-------------|
| `Ga` | generation, stage and index of the work item (a couple, a contestant or an individual) |
| `IslandGa` | island index for each island's initial population and generations; generation plus source island for migration |
| `Nsga2Ga` | generation for the offspring; individual index for evaluation |
| `IslandNsga2Ga` | island index for each island's initial population and generations; individual index when the initial population is evaluated |

Islands with the same configuration still evolve differently, because their index differs.

`IslandGa` takes the seed of the run from island 0 (`config_for_island(0)`). The `rng_seed` of the
other island configurations is ignored, and with no seed on island 0 the run is unseeded even when
another island sets one. `IslandNsga2Ga` has a single `GaConfiguration`, so its seed is that one.

Limits of the guarantee:

- Callbacks and observers that call `make_rng` run outside a work item, so they draw from the
  global seed and counter as in 3.1.
- wasm32 and 64-bit hosts give different numbers for the same seed.
- A closure that runs inside a work item (fitness, repair, batch evaluator, local search or custom
  operator) and starts its own rayon work is not covered. A draw inside that rayon work can run on a
  thread that is not inside the item. Drawing later is enough to be affected too, when other
  `make_rng()` work shares the pool: while the closure waits, its thread can pick up such a job,
  which then draws from the stream of the item. rayon gives the engine no way to set the context of
  a job it did not create. Run the other `make_rng()` work in a rayon pool of its own. That does not
  help draws inside the closure's own rayon work: keep that work sequential, or give each of its jobs
  a generator from `make_rng_stream`.
- `IslandGa` and `IslandNsga2Ga` apply the configured seed before they build their populations, so
  a seed set only with `rng::set_seed` does not seed them. Use `with_rng_seed`.

---

## Engine-Specific Configurations

Each alternative execution engine has its own dedicated configuration struct:

### `Nsga2Configuration` (NSGA-II multi-objective)

`src/engines/nsga2/configuration.rs`

| Field | Default | Description |
|-------|---------|-------------|
| `num_objectives` | `2` | Number of objective functions |
| `population_size` | `100` | Individuals per generation |
| `max_generations` | `200` | Generation cap |
| `objective_directions` | `vec![]` (defaults to all `Minimize`) | Per-objective `ObjectiveDirection` |

`ObjectiveDirection` variants: `Minimize`, `Maximize`.

When `objective_directions` is empty, `effective_directions()` returns `Minimize` for every
objective. When set, the length must match `num_objectives`.

### `IslandConfiguration` (island model)

`src/engines/island/configuration.rs`

| Field | Default | Description |
|-------|---------|-------------|
| `num_islands` | `4` | Number of sub-populations |
| `migration_interval` | `10` | Generations between migration events |
| `migration_count` | `1` | Individuals migrated from each island per event |
| `topology` | `MigrationTopology::Ring` | Inter-island connection topology |
| `migration_policy` | `MigrationPolicy::BestReplaceWorst` | Migrant selection and replacement policy |

**`MigrationTopology` variants** (`src/engines/island/topology.rs`): `Ring`, `FullyConnected`,
`Grid(rows, cols)`, `Hypercube`, `Custom(Vec<Vec<usize>>)`.

**`MigrationPolicy` variants:** `BestReplaceWorst` (default), `RandomReplaceWorst`,
`TournamentMigrant`, `RandomReplaceRandom`.

### `DeConfiguration` (Differential Evolution)

`src/engines/de/configuration.rs`

| Field | Default | Description |
|-------|---------|-------------|
| `population_size` | `50` | Population size |
| `max_generations` | `1000` | Generation cap |
| `mutation_factor` | `0.8` | Differential weight F ∈ (0, 2] |
| `crossover_rate` | `0.9` | Crossover probability CR ∈ [0, 1] |
| `mutation_strategy` | `DeMutationStrategy::Rand1` | DE mutation formula |
| `crossover_mode` | `DeCrossoverMode::Binomial` | Trial vector construction mode |
| `adaptive` | `DeAdaptive::None` | Self-adaptive variant |
| `problem_solving` | `ProblemSolving::Minimization` | Optimization direction |
| `fitness_target` | `None` | Optional early-stopping fitness target |

**`DeMutationStrategy` variants:** `Rand1`, `Best1`, `CurrentToBest1`, `Rand2`, `Best2`.

**`DeCrossoverMode` variants:** `Binomial`, `Exponential`.

**`DeAdaptive` variants:** `None`, `Jade { p: f64, c: f64 }`, `LShade { history_size: usize }`.

### `ScatterConfiguration` (Scatter Search)

`src/engines/scatter/configuration.rs`

| Field | Default | Description |
|-------|---------|-------------|
| `population_size` | `50` | Total diversification pool size |
| `reference_set_size` | `10` | Reference set size b (must be < `population_size`) |
| `max_iterations` | `100` | Maximum scatter-search iterations |
| `local_search` | `false` | Apply hill-climbing after each combination |
| `local_search_steps` | `20` | Maximum steps for built-in local search |
| `local_search_step_size` | `0.1` | Perturbation magnitude for local search |
| `problem_solving` | `ProblemSolving::Minimization` | Optimization direction |
| `fitness_target` | `None` | Optional early-stopping fitness target |

### `AlpsConfiguration` (Age-Layered Population Structure)

`src/engines/alps/configuration.rs`

| Field | Default | Description |
|-------|---------|-------------|
| `n_layers` | `6` | Number of age layers (minimum 2) |
| `layer_size` | `20` | Target individuals per layer |
| `age_scheme` | `AlpsAgeScheme::Fibonacci` | Age threshold scheme for each layer |
| `age_gap` | `5` | Base age unit applied to the scheme |
| `injection_interval` | `10` | Generations between layer 0 reseeds (`0` disables) |
| `max_generations` | `1000` | Generation cap |
| `crossover` | `Crossover::Uniform` | Crossover operator |
| `mutation` | `Mutation::Gaussian`, sigma 0.1 | Mutation operator, with its parameters |
| `problem_solving` | `ProblemSolving::Minimization` | Optimization direction |
| `fitness_target` | `None` | Optional early-stopping fitness target |

**`AlpsAgeScheme` variants:** `Linear` (`(i+1) * age_gap`), `Fibonacci`
(`fibonacci(i+2) * age_gap`), `Polynomial` (`(i+1)² * age_gap`).

### `CellularConfiguration` (Cellular GA)

`src/engines/cellular/configuration.rs`

| Field | Default | Description |
|-------|---------|-------------|
| `rows` | `10` | Grid rows (population = rows × cols) |
| `cols` | `10` | Grid columns |
| `neighborhood` | `Neighborhood::Moore` | Cell interaction topology |
| `update_mode` | `UpdateMode::Asynchronous` | Synchronous or asynchronous updates |
| `max_generations` | `1000` | Generation cap |
| `selection` | `Selection::Tournament` | Mate selection within neighborhood |
| `crossover` | `Crossover::Uniform` | Crossover operator |
| `mutation` | `Mutation::Gaussian`, sigma 0.1 | Mutation operator, with its parameters |
| `problem_solving` | `ProblemSolving::Minimization` | Optimization direction |
| `fitness_target` | `None` | Optional early-stopping fitness target |

**`Neighborhood` variants:** `VonNeumann` (4-cell), `Moore` (8-cell, default), `CompactR2`
(24-cell, 5×5 minus center), `Linear` (ring, 2-cell).

**`UpdateMode` variants:** `Synchronous`, `Asynchronous` (default — typically converges faster).

Grid dimensions are set via `with_grid(rows, cols)` rather than separate `with_rows`/`with_cols`
methods.

---

## Per-Environment Overrides

There is no built-in per-environment configuration file mechanism. The recommended pattern is to
read `std::env::var()` in your binary and pass the values into the builder:

```rust
use genetic_algorithms::configuration::GaConfiguration;
use genetic_algorithms::traits::ConfigurationT;

let pop_size: usize = std::env::var("GA_POPULATION_SIZE")
    .ok()
    .and_then(|v| v.parse().ok())
    .unwrap_or(100);

let config = GaConfiguration::default().with_population_size(pop_size);
```

---

## Related

- [Getting Started](getting-started.md) — A complete first program
- [Engines](engines.md) — When to use each engine
- [Operations](operations.md) — All operators
