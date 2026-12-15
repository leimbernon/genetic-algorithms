# Engines

> Overview of all available GA engines: when to use each, configuration reference, and usage examples.

## Overview

The library provides fifteen engines for different problem structures and evolutionary strategies:

| Engine | Module | Output type | Use case |
|--------|--------|-------------|----------|
| `Ga<U>` | `ga` | Single best chromosome | General-purpose single-objective |
| `IslandGa<U>` | `island` | Multi-island best | Diversity via parallel sub-populations + migration |
| `DeEngine` | `de` | Best f64 vector | Continuous parameter optimisation |
| `ScatterEngine<U>` | `scatter` | Reference set + best | Reference-set search with linear combination |
| `CellularEngine<U>` | `cellular` | Best + final grid | Spatial locality — neighbourhood-only competition |
| `AlpsEngine<U>` | `alps` | Best + layer results | Prevent premature convergence via age layers |
| `GpGa<N>` | `gp` | `GpResult<N>` (best tree + population) | Genetic Programming — symbolic regression, program synthesis |
| `CmaEngine<U>` | `cma` | Best f64 vector | Continuous optimisation — self-adaptive covariance matrix |
| `PsoEngine<U>` | `pso` | Best vector | Swarm-based continuous optimisation — few hyperparameters |
| `EdaEngine<U>` / `EdaRealEngine<U>` | `eda` | Best individual | Probabilistic model-building — binary (Bernoulli) or continuous (Gaussian) |
| `Nsga2Ga<U>` | `nsga2` | Pareto front | 2-objective optimisation |
| `Nsga3Ga<U>` | `nsga3` | Pareto front | 3+ objective (many-objective) optimisation |
| `MoeaDGa<U>` | `moead` | Pareto front | Decomposition-based multi-objective |
| `Spea2Ga<U>` | `spea2` | Pareto front + archive | Strength-Pareto multi-objective |
| `SmsEmoaGa<U>` | `sms_emoa` | Pareto front | Hypervolume-based steady-state MO |
| `IbeaGa<U>` | `ibea` | Pareto front | Indicator-based selection MO |

> **Note:** `SmsEmoaGa` and `IbeaGa` share the same output type (Pareto front) but use
> fundamentally different selection mechanisms — hypervolume contribution vs. indicator-based
> fitness.

---

## `Ga<U>` — Standard Genetic Algorithm

The core single-population engine. Implements the classic GA cycle:
selection → crossover + mutation (rayon parallel) → survivor selection → elitism → statistics.

**Entry point:** `src/engines/ga.rs`

```rust
use genetic_algorithms::ga::Ga;
use genetic_algorithms::operations::{Crossover, Mutation, Selection, Survivor};
use genetic_algorithms::configuration::ProblemSolving;
use genetic_algorithms::initializers::binary_random_initialization;
use genetic_algorithms::chromosomes::Binary;

let mut ga: Ga<Binary> = Ga::new()
    .with_population_size(100)
    .with_genes_per_chromosome(32)
    .with_initialization_fn(binary_random_initialization)
    .with_fitness_fn(|dna| dna.iter().filter(|g| g.value).count() as f64)
    .with_selection_method(Selection::Tournament)
    .with_crossover_method(Crossover::Uniform)
    .with_mutation_method(Mutation::BitFlip)
    .with_survivor_method(Survivor::Fitness)
    .with_problem_solving(ProblemSolving::Maximization)
    .with_max_generations(500)
    .build()
    .expect("valid config");

ga.run().expect("GA should succeed");
```

See [getting-started.md](getting-started.md) for full builder options and
[configuration.md](configuration.md) for all parameters.

---

## `IslandGa<U>` — Island Model

Runs multiple independent sub-populations (islands) in parallel using rayon. After every
`migration_interval` generations, a fraction of the best individuals migrate between islands
according to the configured topology.

**Entry point:** `src/engines/island/`

### Key configuration fields

| Field | Type | Default | Description |
|-------|------|---------|-------------|
| `number_of_islands` | `usize` | — | Number of parallel sub-populations |
| `migration_interval` | `usize` | `10` | Generations between migration events |
| `migration_size` | `usize` | `2` | Individuals migrating per island per event |
| `topology` | `IslandTopology` | `Ring` | `Ring`, `FullyConnected`, `Random` |

Each island uses the same `GaConfiguration` as a standard `Ga<U>`. Set the inner config
via `IslandConfiguration::with_ga_configuration(...)`.

---

## `GpGa<N>` — Genetic Programming

Evolves tree-structured programs (expression trees) over a user-defined primitive set `N: GpNode`. Each individual is a `GpChromosome<N>`. The engine applies subtree crossover, subtree/point/hoist mutation, and uses ramped-half-and-half initialization by default.

**Entry point:** `src/engines/gp/`

**Full guide:** [Genetic Programming](gp.md)

### Key configuration fields (`GpConfiguration`)

| Field | Default | Description |
|-------|---------|-------------|
| `population_size` | 100 | Number of tree individuals |
| `max_generations` | 50 | Generation limit |
| `init_max_depth` | 4 | Max depth during ramped half-and-half initialization |
| `max_depth` | 8 | Hard depth limit after crossover/mutation (bloat control) |
| `max_node_count` | 200 | Hard node-count limit after crossover/mutation |
| `crossover` | `SubtreeCrossover` | GP crossover operator |
| `mutations` | `[(SubtreeMutation{4}, 0.1)]` | `(GpMutation, probability)` list |
| `is_maximization` | `false` | `true` for maximization problems |
| `max_stagnation` | `None` | Stop after N generations without improvement |
| `fitness_target` | `None` | Stop when best fitness reaches this value |

### Quick example

```rust
use genetic_algorithms::gp::{GpConfiguration, GpGa, MathNode};

let config = GpConfiguration::new()
    .with_population_size(100)
    .with_max_generations(50);

let mut engine = GpGa::<MathNode>::with_ramped_half_and_half(config, |tree| {
    // return fitness for this expression tree
    0.0
});
let result = engine.run().unwrap();
println!("Best: {} (fitness={:.4})", result.best, result.best_fitness);
```

**Added in:** v3.0.0

---

## `CmaEngine<U>` — CMA-ES

Covariance Matrix Adaptation Evolution Strategy. Evolves a multivariate Gaussian search distribution over continuous real-valued space, self-adapting the covariance matrix to handle non-separable and correlated fitness landscapes. Uses Jacobi eigendecomposition — no LAPACK, fully WASM-compatible.

**Entry point:** `src/engines/cma/`

### When to Use

- **Problem type:** Continuous real-valued optimization (sphere, Rosenbrock, Rastrigin, etc.)
- **Variable type:** `RangeChromosome<f64>` or `RangeChromosome<f32>` (also `MultiRangeChromosome<f64 | f32>`) with `RealGene`-bounded genes; see the [RealGene section in traits.md](traits.md#realgene) for f32 precision notes
- **Key strength:** Self-adapts to non-separable and correlated landscapes; most internal parameters auto-tune (Hansen's formulas)
- **Key weakness:** O(n²) memory and update cost — practical upper bound ~40 dimensions; prefer PSO for higher dimensions

### Configuration

```rust,ignore
use genetic_algorithms::cma::{CmaConfiguration, CmaEngine, RestartStrategy};
use genetic_algorithms::configuration::ProblemSolving;

let config = CmaConfiguration::default_for_dim(10)
    .with_sigma0(3.4)
    .with_restart_strategy(RestartStrategy::Ipop {
        population_scale: 2.0,
        stagnation_threshold: 50,
        max_restarts: 3,
    })
    .with_fitness_cache(200)
    .with_problem_solving(ProblemSolving::Minimization);
```

### Key Parameters

| Parameter | Type | Default | Description |
|-----------|------|---------|-------------|
| `sigma0` | `f64` | `0.3` | Initial step size; heuristic: 1/5 to 1/3 of expected search range per dimension |
| `population_size` | `usize` | `0` (auto) | λ. Auto-computes `4 + floor(3·ln(n))` at `run()` if 0 |
| `max_generations` | `usize` | `1000` | Generation limit |
| `restart_strategy` | `Option<RestartStrategy>` | `None` | IPOP or BIPOP restarts; `None` = no restarts |
| `fitness_cache_size` | `Option<usize>` | `None` | LRU cache capacity for fitness evaluations |

### See Also

- [Full CMA-ES guide](cma.md)
- [Example: cma_es_rastrigin](../examples/cma_es_rastrigin.rs)

---

## `PsoEngine<U>` — Particle Swarm Optimization

Swarm-based continuous optimizer. Each particle tracks its personal best and is attracted toward the neighborhood best, balancing exploration (inertia) and exploitation (cognitive + social terms). Scales to higher dimensions than CMA-ES since there is no covariance matrix.

**Entry point:** `src/engines/pso/`

### When to Use

- **Problem type:** Continuous real-valued optimization where gradients are unavailable
- **Variable type:** `RangeChromosome<f64>` or `RangeChromosome<f32>` (also `MultiRangeChromosome<f64 | f32>`) with `RealGene`-bounded genes; see the [RealGene section in traits.md](traits.md#realgene) for f32 precision notes
- **Key strength:** Few hyperparameters; fast convergence on smooth/unimodal landscapes; no covariance matrix overhead
- **Key weakness:** Prone to premature convergence on multimodal problems with Global topology; no correlation modeling

### Configuration

```rust,ignore
use genetic_algorithms::pso::{PsoConfiguration, PsoEngine, PsoInertia, PsoTopology};
use genetic_algorithms::configuration::ProblemSolving;

let config = PsoConfiguration::default()
    .with_inertia(PsoInertia::LinearDecay { w_start: 0.9, w_end: 0.4 })
    .with_topology(PsoTopology::Ring { neighborhood_size: 2 })
    .with_c1(1.49445)
    .with_c2(1.49445)
    .with_problem_solving(ProblemSolving::Minimization);
```

### Key Parameters

| Parameter | Type | Default | Description |
|-----------|------|---------|-------------|
| `population_size` | `usize` | `30` | Number of particles in the swarm |
| `inertia` | `PsoInertia` | `LinearDecay { 0.9, 0.4 }` | `Constant(f64)` or `LinearDecay { w_start, w_end }` |
| `c1` | `f64` | `2.0` | Cognitive coefficient — personal-best attraction strength |
| `c2` | `f64` | `2.0` | Social coefficient — neighborhood-best attraction strength |
| `topology` | `PsoTopology` | `Global` | `Global` (gbest) or `Ring { neighborhood_size }` (lbest) |

### See Also

- [Full PSO guide](pso.md)
- [Example: pso_rastrigin](../examples/pso_rastrigin.rs)

---

## `EdaEngine<U>` / `EdaRealEngine<U>` — Estimation of Distribution

Probabilistic model-building optimization (UMDA). No crossover or mutation operators — offspring are sampled entirely from a learned probability model. `EdaEngine<U>` uses a Bernoulli model for binary chromosomes; `EdaRealEngine<U>` uses a Gaussian univariate model for real-valued chromosomes. Both share `EdaConfiguration`.

**Entry point:** `src/engines/eda/`

### When to Use

- **Problem type (Bernoulli):** Binary deceptive/epistasis problems (trap functions, feature selection)
- **Problem type (Gaussian):** Continuous separable problems where univariate Gaussian marginals suffice — `EdaRealEngine` accepts `RangeChromosome<f64>`, `RangeChromosome<f32>`, `MultiRangeChromosome<f64>` and `MultiRangeChromosome<f32>` with `RealGene`-bounded genes; see the [RealGene section in traits.md](traits.md#realgene) for f32 precision notes
- **Key strength:** Model-building preserves building blocks, naturally handling deceptive binary landscapes
- **Key weakness:** Univariate model — captures only marginal distributions; no inter-variable linkage (epistasis)

### Configuration

```rust,ignore
use genetic_algorithms::eda::{EdaConfiguration, EdaEngine, EdaRealEngine};
use genetic_algorithms::configuration::ProblemSolving;

// Binary → Bernoulli model
let bin_config = EdaConfiguration::default()
    .with_population_size(300)
    .with_selection_ratio(0.3)
    .with_problem_solving(ProblemSolving::Maximization); // EDA defaults to Maximization

// Continuous → Gaussian model
let real_config = EdaConfiguration::default()
    .with_population_size(200)
    .with_problem_solving(ProblemSolving::Minimization);
```

### Key Parameters

| Parameter | Type | Default | Description |
|-----------|------|---------|-------------|
| `population_size` | `usize` | `100` | Population size; EDA needs larger populations than standard GA |
| `max_generations` | `usize` | `500` | Generation limit |
| `problem_solving` | `ProblemSolving` | `Maximization` | **Note:** Defaults to Maximization — set explicitly for minimization |
| `selection_ratio` | `f64` | `0.5` | Fraction of top individuals used for model estimation (truncation selection) |
| `fitness_cache_size` | `Option<usize>` | `None` | LRU cache capacity for fitness evaluations |

### See Also

- [Full EDA guide](eda.md)
- [Example: eda_trap](../examples/eda_trap.rs)

---

## `Nsga2Ga<U>` — NSGA-II

Multi-objective optimisation using Non-dominated Sorting Genetic Algorithm II. The population
is ranked into Pareto fronts; crowding distance breaks ties within a front. Returns a full
Pareto front rather than a single best chromosome.

**Entry point:** `src/engines/nsga2/`

Chromosomes must return a `Vec<f64>` objective vector from `get_fitness_objectives()`. The
engine does not use the scalar `get_fitness()` value.

---

## `AlpsEngine<U>` — Age-Layered Population Structure

ALPS prevents premature convergence by maintaining `n_layers` sub-populations. Each layer
has an age limit; individuals exceeding the limit are promoted to the next layer. Layer 0 is
periodically reseeded with fresh random individuals.

**Entry point:** `src/engines/alps/`

### Configuration

```rust
use genetic_algorithms::engines::alps::{AlpsConfiguration, AlpsAgeScheme};
use genetic_algorithms::operations::{Crossover, Mutation};
use genetic_algorithms::configuration::ProblemSolving;

let config = AlpsConfiguration::default()
    .with_n_layers(6)
    .with_layer_size(20)
    .with_age_scheme(AlpsAgeScheme::Fibonacci)
    .with_age_gap(5)
    .with_injection_interval(10)
    .with_max_generations(1000)
    .with_crossover(Crossover::Uniform)
    .with_mutation(Mutation::Gaussian)
    .with_mutation_sigma(0.1)
    .with_problem_solving(ProblemSolving::Minimization);
```

### `AlpsAgeScheme` variants

| Variant | Age limit formula | Description |
|---------|------------------|-------------|
| `Linear` | `max_age[i] = (i + 1) * age_gap` | Even spacing; good default |
| `Fibonacci` | `max_age[i] = fib(i + 2) * age_gap` | Rapidly-cycling lower layers; very stable upper |
| `Polynomial` | `max_age[i] = (i + 1)^2 * age_gap` | Exponentially expanding windows |

### `AlpsConfiguration` fields

| Field | Type | Default | Description |
|-------|------|---------|-------------|
| `n_layers` | `usize` | `6` | Number of age layers (minimum 2) |
| `layer_size` | `usize` | `20` | Target individuals per layer |
| `age_scheme` | `AlpsAgeScheme` | `Fibonacci` | Formula for per-layer age limits |
| `age_gap` | `usize` | `5` | Base age unit for scheme calculations |
| `injection_interval` | `usize` | `10` | Generations between layer-0 reseedings (0 = off) |
| `max_generations` | `usize` | `1000` | Maximum generations before stopping |
| `crossover` | `Crossover` | `Uniform` | Crossover operator |
| `mutation` | `Mutation` | `Gaussian` | Mutation operator |
| `mutation_step` | `Option<f64>` | `None` | Step size for Creep mutation |
| `mutation_sigma` | `Option<f64>` | `Some(0.1)` | Std deviation for Gaussian mutation |
| `problem_solving` | `ProblemSolving` | `Minimization` | Minimise or maximise |
| `fitness_target` | `Option<f64>` | `None` | Early-stop fitness target |

---

## `CellularEngine<U>` — Cellular Genetic Algorithm

Individuals are placed on a 2D toroidal grid. Each cell competes only with its local
neighbourhood (Von Neumann, Moore, etc.), which naturally preserves diversity through
spatial isolation.

**Entry point:** `src/engines/cellular/`

### Configuration

```rust
use genetic_algorithms::engines::cellular::{CellularConfiguration, Neighborhood, UpdateMode};
use genetic_algorithms::operations::{Crossover, Mutation, Selection};
use genetic_algorithms::configuration::ProblemSolving;

let config = CellularConfiguration::default()
    .with_rows(10)
    .with_cols(10)
    .with_neighborhood(Neighborhood::Moore)
    .with_update_mode(UpdateMode::Asynchronous)
    .with_selection(Selection::Tournament)
    .with_crossover(Crossover::Uniform)
    .with_mutation(Mutation::BitFlip)
    .with_max_generations(500)
    .with_problem_solving(ProblemSolving::Maximization);
```

### `Neighborhood` variants

| Variant | Cells | Description |
|---------|-------|-------------|
| `VonNeumann` | 4 | N/S/E/W — L1 distance ≤ 1 |
| `Moore` | 8 | 3×3 square minus center — L∞ distance ≤ 1 |
| `CompactR2` | 24 | 5×5 square minus center — L∞ distance ≤ 2 |
| `Linear` | 2 | Left and right neighbours in row-major order (ring) |

### `UpdateMode` variants

| Variant | Description |
|---------|-------------|
| `Synchronous` | All cells read from previous generation; writes applied after full sweep |
| `Asynchronous` | Cells updated in-place; later cells may see offspring from the same generation |

### `CellularConfiguration` fields

| Field | Type | Default | Description |
|-------|------|---------|-------------|
| `rows` | `usize` | `10` | Grid rows |
| `cols` | `usize` | `10` | Grid columns |
| `neighborhood` | `Neighborhood` | `Moore` | Neighbour topology |
| `update_mode` | `UpdateMode` | `Asynchronous` | Update strategy |
| `max_generations` | `usize` | `1000` | Maximum generations before stopping |
| `selection` | `Selection` | `Tournament` | Selection method to pick mate from neighbourhood |
| `crossover` | `Crossover` | `Uniform` | Crossover operator |
| `mutation` | `Mutation` | `Gaussian` | Mutation operator |
| `mutation_step` | `Option<f64>` | `None` | Step size for Creep mutation |
| `mutation_sigma` | `Option<f64>` | `Some(0.1)` | Std deviation for Gaussian mutation |
| `problem_solving` | `ProblemSolving` | `Minimization` | Minimise or maximise |
| `fitness_target` | `Option<f64>` | `None` | Early-stop fitness target |

---

## `DeEngine` — Differential Evolution

A continuous optimisation engine that maintains a population of `f64` vectors. Each
candidate is mutated by combining difference vectors from randomly selected individuals,
then crossed with the original candidate.

**Entry point:** `src/engines/de/`

Works with any chromosome whose genes implement `RealGene`, namely
`Range<f64>`, `Range<f32>`, `MultiRangeGenotype<f64>` and `MultiRangeGenotype<f32>`.

### Configuration

```rust
use genetic_algorithms::engines::de::{
    DeConfiguration, DeAdaptive, DeCrossoverMode, DeMutationStrategy,
};
use genetic_algorithms::configuration::ProblemSolving;

let config = DeConfiguration::default()
    .with_population_size(50)
    .with_max_generations(1000)
    .with_mutation_factor(0.8)
    .with_crossover_rate(0.9)
    .with_mutation_strategy(DeMutationStrategy::Rand1)
    .with_crossover_mode(DeCrossoverMode::Binomial)
    .with_adaptive(DeAdaptive::None)
    .with_problem_solving(ProblemSolving::Minimization);
```

### `DeMutationStrategy` variants

| Variant | Formula |
|---------|---------|
| `Rand1` | `v = x_r1 + F * (x_r2 - x_r3)` — DE/rand/1 |
| `Best1` | `v = x_best + F * (x_r1 - x_r2)` — DE/best/1 |
| `CurrentToBest1` | `v = x_i + F*(x_best - x_i) + F*(x_r1 - x_r2)` — DE/current-to-best/1 |
| `Rand2` | `v = x_r1 + F*(x_r2 - x_r3) + F*(x_r4 - x_r5)` — DE/rand/2 |
| `Best2` | `v = x_best + F*(x_r1 - x_r2) + F*(x_r3 - x_r4)` — DE/best/2 |

### `DeCrossoverMode` variants

| Variant | Description |
|---------|-------------|
| `Binomial` | Independent per-gene trial at probability `CR`, plus one mandatory gene |
| `Exponential` | Contiguous block starting at random gene, wraps if necessary |

### `DeAdaptive` variants

| Variant | Description |
|---------|-------------|
| `None` | Static `F` and `CR` — no adaptation |
| `Jade { p, c }` | JADE self-adaptive with external archive; `p` = top fraction, `c` = learning rate |
| `LShade { history_size }` | L-SHADE success-history adaptive with rolling memory |

### `DeConfiguration` fields

| Field | Type | Default | Description |
|-------|------|---------|-------------|
| `population_size` | `usize` | `50` | Number of candidate vectors |
| `max_generations` | `usize` | `1000` | Maximum generations |
| `mutation_factor` | `f64` | `0.8` | Differential weight `F ∈ (0, 2]` |
| `crossover_rate` | `f64` | `0.9` | Crossover probability `CR ∈ [0, 1]` |
| `mutation_strategy` | `DeMutationStrategy` | `Rand1` | Mutation formula variant |
| `crossover_mode` | `DeCrossoverMode` | `Binomial` | Crossover mode |
| `adaptive` | `DeAdaptive` | `None` | Adaptive parameter control |
| `problem_solving` | `ProblemSolving` | `Minimization` | Minimise or maximise |
| `fitness_target` | `Option<f64>` | `None` | Early-stop fitness target |

---

## `ScatterEngine<U>` — Scatter Search

Maintains a small reference set `b` of high-quality and diverse solutions. In each
iteration, new candidates are generated by linear combination of reference-set pairs,
optionally refined by a built-in hill-climbing local search, and the reference set is
updated with the best survivors.

**Entry point:** `src/engines/scatter/`

Accepts `RangeChromosome<f64>`, `RangeChromosome<f32>`, `MultiRangeChromosome<f64>` and
`MultiRangeChromosome<f32>` with `RealGene`-bounded genes; see the [RealGene section in traits.md](traits.md#realgene) for f32 precision notes.

### Configuration

```rust
use genetic_algorithms::engines::scatter::ScatterConfiguration;
use genetic_algorithms::configuration::ProblemSolving;

let config = ScatterConfiguration::default()
    .with_population_size(50)        // diversification pool
    .with_reference_set_size(10)     // reference set b
    .with_max_iterations(100)
    .with_local_search(true)
    .with_local_search_steps(20)
    .with_local_search_step_size(0.1)
    .with_problem_solving(ProblemSolving::Minimization);
```

### `ScatterConfiguration` fields

| Field | Type | Default | Description |
|-------|------|---------|-------------|
| `population_size` | `usize` | `50` | Diversification pool size |
| `reference_set_size` | `usize` | `10` | Reference set size `b` (must be < `population_size`) |
| `max_iterations` | `usize` | `100` | Maximum scatter-search iterations |
| `local_search` | `bool` | `false` | Apply hill-climbing local search after combination |
| `local_search_steps` | `usize` | `20` | Maximum steps for the local search |
| `local_search_step_size` | `f64` | `0.1` | Perturbation magnitude for local search |
| `problem_solving` | `ProblemSolving` | `Minimization` | Minimise or maximise |
| `fitness_target` | `Option<f64>` | `None` | Early-stop fitness target |

---

## `Nsga3Ga<U>` — NSGA-III

Reference-point based many-objective optimisation (3+ objectives). Extends NSGA-II by
replacing crowding distance with reference-point association on the unit hyperplane,
solving the diversity collapse that NSGA-II suffers at higher objective counts.

**Entry point:** `src/engines/nsga3/`

### When to Use

- **Problem type:** Many-objective (3+ objectives)
- **Variable type:** Continuous (real-valued), binary
- **Key strength:** Maintains diversity at 3–10+ objectives where crowding distance collapses.
- **Key weakness:** Reference point generation assumes the ideal and nadir are computable.
  Degenerate cases need epsilon clamping.

### Configuration

```rust
use genetic_algorithms::nsga3::Nsga3Ga;
use genetic_algorithms::nsga3::configuration::Nsga3Configuration;
use genetic_algorithms::configuration::GaConfiguration;

let nsga3_config = Nsga3Configuration::new()
    .with_num_objectives(3)
    .with_population_size(91)
    .with_max_generations(300)
    .with_reference_points_auto(12);  // Das-Dennis lattice, 12 divisions

let ga_config = GaConfiguration::default();
let mut nsga3 = Nsga3Ga::<MyChromosome>::new(nsga3_config, ga_config)
    .with_initialization_fn(|n, alleles, repeat| { /* ... */ })
    .with_objective_fns(vec![
        Box::new(|dna| { /* objective 1 */ 0.0 }),
        Box::new(|dna| { /* objective 2 */ 0.0 }),
        Box::new(|dna| { /* objective 3 */ 0.0 }),
    ])
    .build().expect("valid config");
```

### Key Parameters

| Parameter | Type | Default | Description |
|-----------|------|---------|-------------|
| `num_objectives` | `usize` | `3` | Number of objectives (≥ 3 typical) |
| `population_size` | `usize` | `100` | Population size (≥ 2) |
| `max_generations` | `usize` | `200` | Maximum generations |
| `objective_directions` | `Vec<ObjectiveDirection>` | All `Minimize` | Per-objective Min/Max |
| `observer` | `Nsga3Observer<U>` | `None` | Lifecycle observer |

### See Also

- [Full NSGA-III guide](nsga3.md) — Complete algorithm reference and configuration tips
- [NSGA-II](engines.md#nsga2gau--nsga-ii) — For 2-objective problems
- [Example: nsga3_dtlz2](../examples/nsga3_dtlz2.rs)

---

## `MoeaDGa<U>` — MOEA/D

Decomposes a multi-objective problem into scalar sub-problems using weight vectors with
Tchebycheff or PBI scalarization. Each sub-problem maintains a neighbourhood of similar
weight vectors; offspring compete only against neighbours.

**Entry point:** `src/engines/moead/`

### When to Use

- **Problem type:** Multi-objective (2+ objectives)
- **Variable type:** Continuous (real-valued), binary
- **Key strength:** Computationally efficient — no expensive non-dominated sort in the
  inner loop. Parallelisable via sub-problem distribution.
- **Key weakness:** Quality depends on weight vector distribution. Uneven Pareto front
  coverage if the front does not align with the weight grid.

### Configuration

```rust
use genetic_algorithms::moead::MoeaDGa;
use genetic_algorithms::moead::configuration::{
    MoeaDConfiguration, ScalarizationFn,
};
use genetic_algorithms::configuration::GaConfiguration;

let moead_config = MoeaDConfiguration::new()
    .with_num_objectives(3)
    .with_population_size(91)
    .with_max_generations(300)
    .with_weight_vectors_auto(12)          // Das-Dennis lattice
    .with_scalarization(ScalarizationFn::Tchebycheff)
    .with_neighborhood_size(20)
    .with_max_neighbor_replacements(2);

let ga_config = GaConfiguration::default();
let mut moead = MoeaDGa::<MyChromosome>::new(moead_config, ga_config)
    .with_initialization_fn(|n, alleles, repeat| { /* ... */ })
    .with_objective_fns(vec![
        Box::new(|dna| { /* objective 1 */ 0.0 }),
        Box::new(|dna| { /* objective 2 */ 0.0 }),
        Box::new(|dna| { /* objective 3 */ 0.0 }),
    ])
    .build().expect("valid config");
```

### Key Parameters

| Parameter | Type | Default | Description |
|-----------|------|---------|-------------|
| `num_objectives` | `usize` | `3` | Number of objectives |
| `population_size` | `usize` | `100` | Population size (one per sub-problem) |
| `max_generations` | `usize` | `200` | Maximum generations |
| `scalarization` | `ScalarizationFn` | `Tchebycheff` | Tchebycheff or PBI with penalty θ |
| `neighborhood_size` | `usize` | `20` | T — number of neighbours per sub-problem |
| `max_neighbor_replacements` | `usize` | `2` | Max replacements per offspring |
| `observer` | `MoeaDObserver<U>` | `None` | Lifecycle observer |

### See Also

- [Full MOEA/D guide](moead.md) — Complete algorithm reference and configuration tips
- [Example: moead_dtlz2](../examples/moead_dtlz2.rs)

---

## `Spea2Ga<U>` — SPEA2

Strength Pareto Evolutionary Algorithm 2 with a fixed-size external archive. Fitness
combines raw strength (domination count) with k-nearest-neighbour density estimation.
The archive preserves non-dominated solutions even if the population loses them.

**Entry point:** `src/engines/spea2/`

### When to Use

- **Problem type:** Multi-objective (2+ objectives)
- **Variable type:** Continuous, binary, permutation, or `List<T>`
- **Key strength:** External archive preserves non-dominated solutions. k-NN density
  provides fine-grained diversity across the entire Pareto front.
- **Key weakness:** O(N²) fitness computation per generation. Slower than NSGA-II for
  large populations.

### Configuration

```rust
use genetic_algorithms::spea2::Spea2Ga;
use genetic_algorithms::spea2::configuration::Spea2Configuration;
use genetic_algorithms::configuration::GaConfiguration;

let spea2_config = Spea2Configuration::new()
    .with_num_objectives(2)
    .with_population_size(100)
    .with_archive_size(100)
    .with_max_generations(250);

let ga_config = GaConfiguration::default();
let mut spea2 = Spea2Ga::<MyChromosome>::new(spea2_config, ga_config)
    .with_initialization_fn(|n, alleles, repeat| { /* ... */ })
    .with_objective_fns(vec![
        Box::new(|dna| { /* ZDT1 f1 */ 0.0 }),
        Box::new(|dna| { /* ZDT1 f2 */ 0.0 }),
    ])
    .build().expect("valid config");
```

### Key Parameters

| Parameter | Type | Default | Description |
|-----------|------|---------|-------------|
| `num_objectives` | `usize` | `2` | Number of objectives |
| `population_size` | `usize` | `100` | Main population size (≥ 2) |
| `archive_size` | `usize` | `100` | External archive size (≤ pop_size) |
| `max_generations` | `usize` | `250` | Maximum generations |
| `objective_directions` | `Vec<ObjectiveDirection>` | All `Minimize` | Per-objective Min/Max |
| `observer` | `Spea2Observer<U>` | `None` | Lifecycle observer |

### See Also

- [Full SPEA2 guide](spea2.md) — Complete algorithm reference and configuration tips
- [Example: spea2_zdt1](../examples/spea2_zdt1.rs)

---

## `SmsEmoaGa<U>` — SMS-EMOA

Steady-state (mu+1) multi-objective algorithm using hypervolume contribution to decide
which individual is removed each generation. At each step, the individual with the smallest
contribution to the hypervolume of the worst non-dominated front is removed.

**Entry point:** `src/engines/sms_emoa/`

### When to Use

- **Problem type:** Multi-objective (2+ objectives, best at 2–3)
- **Variable type:** Continuous (real-valued), binary
- **Key strength:** Hypervolume-based selection naturally balances convergence and diversity
  without requiring additional diversity preservation mechanisms.
- **Key weakness:** Hypervolume computation is O(N·2^M) for M objectives. Practical for
  2–3 objectives; becomes prohibitive at 4+.

### Configuration

```rust
use genetic_algorithms::sms_emoa::SmsEmoaGa;
use genetic_algorithms::sms_emoa::configuration::SmsEmoaConfiguration;
use genetic_algorithms::configuration::GaConfiguration;

let sms_config = SmsEmoaConfiguration::new()
    .with_num_objectives(2)
    .with_population_size(100)
    .with_max_generations(250);

let ga_config = GaConfiguration::default();
let mut sms_emoa = SmsEmoaGa::<MyChromosome>::new(sms_config, ga_config)
    .with_initialization_fn(|n, alleles, repeat| { /* ... */ })
    .with_objective_fns(vec![
        Box::new(|dna| { /* ZDT1 f1 */ 0.0 }),
        Box::new(|dna| { /* ZDT1 f2 */ 0.0 }),
    ])
    .build().expect("valid config");
```

### Key Parameters

| Parameter | Type | Default | Description |
|-----------|------|---------|-------------|
| `num_objectives` | `usize` | `2` | Number of objectives (≥ 2) |
| `population_size` | `usize` | `100` | Population size (≥ 2) |
| `max_generations` | `usize` | `250` | Maximum generations |
| `hypervolume_reference_point` | `Option<Vec<f64>>` | `None` (auto-computed) | Reference for HV calc |
| `observer` | `SmsEmoaObserver<U>` | `None` | Lifecycle observer |

### See Also

- [Full SMS-EMOA guide](sms_emoa.md) — Complete algorithm reference and configuration tips
- [Example: sms_emoa_zdt1](../examples/sms_emoa_zdt1.rs)

---

## `IbeaGa<U>` — IBEA

Indicator-Based Evolutionary Algorithm using the pairwise I_eps+ (additive epsilon)
indicator for fitness assignment. No reference point needed and no explicit diversity
preservation mechanism — the indicator implicitly balances convergence and diversity.

**Entry point:** `src/engines/ibea/`

### When to Use

- **Problem type:** Multi-objective (2+ objectives)
- **Variable type:** Continuous, binary, permutation, or `List<T>`
- **Key strength:** No reference point needed. Flexible indicator framework avoids
  expensive hypervolume computation.
- **Key weakness:** O(N²) pairwise indicator computation per generation. Environmental
  selection iteratively removes one at a time and recalculates (O(K·N²) where K = removals).

### Configuration

```rust
use genetic_algorithms::ibea::IbeaGa;
use genetic_algorithms::ibea::configuration::IbeaConfiguration;
use genetic_algorithms::configuration::GaConfiguration;

let ibea_config = IbeaConfiguration::new()
    .with_num_objectives(2)
    .with_population_size(100)
    .with_max_generations(250);

let ga_config = GaConfiguration::default();
let mut ibea = IbeaGa::<MyChromosome>::new(ibea_config, ga_config)
    .with_initialization_fn(|n, alleles, repeat| { /* ... */ })
    .with_objective_fns(vec![
        Box::new(|dna| { /* ZDT1 f1 */ 0.0 }),
        Box::new(|dna| { /* ZDT1 f2 */ 0.0 }),
    ])
    .build().expect("valid config");
```

### Key Parameters

| Parameter | Type | Default | Description |
|-----------|------|---------|-------------|
| `num_objectives` | `usize` | `2` | Number of objectives (≥ 2) |
| `population_size` | `usize` | `100` | Population size (≥ 2) |
| `max_generations` | `usize` | `250` | Maximum generations |
| `kappa` | `f64` | `0.05` | Exponential scaling factor |
| `observer` | `IbeaObserver<U>` | `None` | Lifecycle observer |

### See Also

- [Full IBEA guide](ibea.md) — Complete algorithm reference and configuration tips
- [Example: ibea_zdt1](../examples/ibea_zdt1.rs)

---

## Related

- [getting-started.md](getting-started.md) — Quick-start guide
- [configuration.md](configuration.md) — Full configuration reference for `Ga`, Island, NSGA-II, and all engines
- [api-reference.md](api-reference.md) — Public API summary including engine modules
- [traits.md](traits.md) — Core traits and observer system
- [examples.md](examples.md) — End-to-end examples
- [nsga3.md](nsga3.md) — Full NSGA-III guide
- [moead.md](moead.md) — Full MOEA/D guide
- [spea2.md](spea2.md) — Full SPEA2 guide
- [sms_emoa.md](sms_emoa.md) — Full SMS-EMOA guide
- [ibea.md](ibea.md) — Full IBEA guide
