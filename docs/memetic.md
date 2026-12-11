# Memetic Algorithms

> Local search integration with GA — combines global evolutionary exploration with local refinement.

## Overview

Memetic algorithms (also called hybrid or cultural GAs) embed a local search step into the GA loop. After offspring are created via crossover and mutation, a local search operator refines promising individuals before they enter the survivor pool. This hybrid approach combines the global exploration of evolutionary search with the local exploitation of hill-climbing or gradient-based methods.

The library provides:
- An object-safe `ChromosomeLocalSearch<U>` trait for defining custom local search strategies.
- A built-in `HillClimbingConfig` strategy for continuous optimization.
- Application strategies to control when and how local search is applied.
- Two modes: **Lamarckian** (offspring replaced with improved version) and **Baldwinian** (fitness updated, DNA preserved).
- Deterministic per-call RNG streams for reproducibility across thread counts.

## Key Concepts

### The `ChromosomeLocalSearch<U>` Trait

Defined in `genetic_algorithms::traits::operators`:

```rust,ignore
pub trait ChromosomeLocalSearch<U: LinearChromosome> {
    fn improve(
        &self,
        individual: &mut U,
        fitness_fn: &(dyn Fn(&[U::Gene]) -> f64 + Sync),
        ctx: &mut LocalSearchContext<'_>,
    ) -> Result<usize, GaError>;
}
```

- `individual`: the chromosome to refine (DNA can be mutated in place)
- `fitness_fn`: the penalised fitness function (already includes constraint penalties if configured); evaluates candidate DNA
- `ctx`: per-call context carrying deterministic RNG, generation index, optional deadline, and `ProblemSolving` direction

Returns the number of improvements made (accepted iterations). A result worse than the input is reverted by the engine.

### The `LocalSearchContext`

Per-call context handed to the operator. Constructed by the engine for each call.

```rust,ignore
pub struct LocalSearchContext<'a> {
    pub rng: &'a mut SmallRng,          // deterministic RNG for this call
    pub generation: usize,               // absolute generation index
    pub deadline: Option<Instant>,       // wall-clock limit if configured
    pub problem_solving: ProblemSolving, // Minimization / Maximization / FixedFitness
}
```

Helpers:
- `ctx.is_better(candidate, current)` — true if candidate is strictly better per `ProblemSolving`
- `ctx.expired()` — true if the global deadline has passed

### `HillClimbingConfig`

Built-in random hill climbing for `Range<f64>` and `Range<f32>` chromosomes.

| Parameter       | Type   | Default | Description |
|-----------------|--------|---------|-------------|
| `step_size`     | `f64`  | `0.1`   | Perturbation magnitude per iteration. |
| `max_iterations`| `usize`| `20`    | Maximum iterations per application. |

Bounds are taken from the gene's `ranges[0]`. Works on `Range<f64>` and `Range<f32>`; other types are rejected at `build()`.

### `LocalSearchMode`

| Variant | Description |
|---------|-------------|
| `Lamarckian` | Improved DNA and fitness replace the original. Genetic changes are inherited by offspring. |
| `Baldwinian` | Only fitness is updated; original DNA is preserved. Learning affects selection but not inheritance. |

### `LocalSearchApplicationStrategy`

Controls which offspring receive local search:

| Variant | Description |
|---------|-------------|
| `AllOffspring` | Apply local search to every offspring. |
| `BestN { n }` | Apply to the top `n` offspring by fitness. |
| `Probabilistic { probability }` | Apply with probability `p` to each offspring. |
| `EveryNGenerations { interval }` | Apply only every `interval` generations. |

The enum variants carry named fields (`BestN { n }`, `Probabilistic { probability }`, `EveryNGenerations { interval }`).

## Writing Your Own Operator

Implement `ChromosomeLocalSearch<U>` for your type and register it with `Ga::with_local_search_operator`. A custom operator takes precedence over the built-in `LocalSearch` enum.

```rust,ignore
use genetic_algorithms::traits::{ChromosomeLocalSearch, LinearChromosome};
use genetic_algorithms::operations::LocalSearchContext;
use genetic_algorithms::error::GaError;
use std::sync::Arc;

struct MyOperator { max_iterations: usize };

impl<U: LinearChromosome> ChromosomeLocalSearch<U> for MyOperator {
    fn improve(
        &self,
        individual: &mut U,
        fitness_fn: &(dyn Fn(&[U::Gene]) -> f64 + Sync),
        ctx: &mut LocalSearchContext<'_>,
    ) -> Result<usize, GaError> {
        let mut improvements = 0;
        for _ in 0..self.max_iterations {
            if ctx.expired() { break; }
            // 1. Mutate genes in place using ctx.rng
            // 2. Evaluate through fitness_fn
            // 3. If ctx.is_better(new, individual.fitness()), keep and count
            //    else revert the gene(s)
        }
        Ok(improvements)
    }
}

// Register with Ga
let mut ga = Ga::<MyChromosome>::new()
    .with_local_search_operator(Arc::new(MyOperator { max_iterations: 50 }))
    .with_local_search_configuration(LocalSearchConfiguration {
        application_strategy: LocalSearchApplicationStrategy::BestN { n: 5 },
        mode: LocalSearchMode::Lamarckian,
        ..Default::default()
    });
```

**Operator Contract:**
- Store the fitness that matches the DNA (checked in debug builds; a non-deterministic fitness function trips the check)
- Use only `ctx.rng` for randomness — never `make_rng()` or thread-local RNGs
- Poll `ctx.expired()` in long loops; return current count if deadline reached
- A worse or non-finite result is reverted by the engine
- An error stops the GA run with `GaError` after restoring the affected individual
- Panics propagate and stop the run

See [`examples/memetic_nqueens.rs`](https://github.com/leimbernon/rust_genetic_algorithms/tree/main/examples/memetic_nqueens.rs) for a complete N-Queens example with a min-conflicts swap operator.

## Good to Know

- **Penalised fitness**: When a penalty strategy is configured, the `fitness_fn` handed to the operator already returns penalised fitness. The engine does not penalise the result again. (D-01)
- **FeasibilityRules ignored**: `ConstraintHandling::FeasibilityRules` does not affect local search. (D-03)
- **Reproducibility**: The local search step is reproducible for any thread count (per-call RNG keyed by seed, generation, candidate index). A whole seeded `Ga` run is reproducible only on one thread; crossover and mutation use a call-order-dependent RNG. (D-10)
- **Deadline**: No new local search calls start after `with_max_duration_secs`; on wasm32 there is no deadline.
- **FixedFitness**: Treated as minimisation for `is_better`.
- **Lexicase**: Under `run_lexicase`, an operator must update per-case scores itself.
- **Fitness function required**: Local search needs `with_fitness_fn`; it does not work with a batch evaluator alone.

## Usage Example

```rust,ignore
use genetic_algorithms::ga::Ga;
use genetic_algorithms::chromosomes::Range as RangeChromosome;
use genetic_algorithms::genotypes::Range as RangeGenotype;
use genetic_algorithms::initializers::range_random_initialization;
use genetic_algorithms::configuration::ProblemSolving;
use genetic_algorithms::operations::{
    Crossover, Mutation, Selection, Survivor,
    local_search::{HillClimbingConfig, LocalSearch, LocalSearchApplicationStrategy, LocalSearchMode},
};
use genetic_algorithms::traits::{LocalSearchConfig, ConfigurationT};

let alleles = vec![RangeGenotype::new(0, vec![(-5.12, 5.12)], 0.0_f64)];

let mut ga = Ga::<RangeChromosome<f64>>::new()
    .with_chromosome_length(genetic_algorithms::ChromosomeLength::Fixed(5))
    .with_population_size(100)
    .with_initialization_fn(move |genes, _| range_random_initialization(genes, Some(&alleles)))
    .with_fitness_fn(|dna: &[RangeGenotype<f64>]| -> f64 {
        let a = 10.0;
        let n = dna.len() as f64;
        a * n + dna.iter()
            .map(|g| g.value.powi(2) - a * (2.0 * std::f64::consts::PI * g.value).cos())
            .sum::<f64>()
    })
    .with_selection_method(Selection::Tournament)
    .with_crossover_method(Crossover::Uniform)
    .with_mutation_method(Mutation::Gaussian(genetic_algorithms::operations::GaussianParams { sigma: None }))
    .with_survivor_method(Survivor::Fitness)
    .with_problem_solving(ProblemSolving::Minimization)
    .with_max_generations(500)
    .with_local_search(LocalSearch::HillClimbing)
    .with_local_search_configuration(genetic_algorithms::configuration::LocalSearchConfiguration {
        application_strategy: genetic_algorithms::operations::LocalSearchApplicationStrategy::AllOffspring,
        mode: genetic_algorithms::operations::LocalSearchMode::Lamarckian,
        method: genetic_algorithms::operations::LocalSearch::HillClimbing,
        hill_climbing: HillClimbingConfig::default(),
    })
    .build()
    .expect("Valid configuration");

ga.run().expect("GA run failed");
```

## Performance Considerations

- Local search runs in parallel with the `parallel` feature (uses `par_iter` for offspring refinement).
- Hill climbing does one evaluation per iteration per selected individual. For `max_iterations=20` applied to `BestN(5)`, each local search cycle costs ~100 extra fitness evaluations.
- The evaluation count includes fitness calls made by a custom operator through the provided fitness function.

## See Also

- [Operations Overview](operations.md) — All operator categories including local search
- [docs.rs/genetic_algorithms::operations::local_search](https://docs.rs/genetic_algorithms/latest/genetic_algorithms/operations/local_search/index.html) — Module API reference
- [memetic_rastrigin example](https://github.com/leimbernon/rust_genetic_algorithms/tree/main/examples/memetic_rastrigin.rs)
- [memetic_nqueens example](https://github.com/leimbernon/rust_genetic_algorithms/tree/main/examples/memetic_nqueens.rs)
