# Benchmarks

> Standard benchmark functions for evaluating optimization algorithms — requires the `benchmarks` feature flag.

## Running the Micro-Benchmarks

This crate uses [divan](https://crates.io/crates/divan) as its benchmarking harness. All bench files have `harness = false` in `Cargo.toml` and provide a `fn main() { divan::main(); }` entry point.

### Run all benchmarks

```bash
cargo bench
```

### Run a specific bench binary

```bash
cargo bench --bench selection
cargo bench --bench ga_run
cargo bench --bench crossover
cargo bench --bench local_search
```

`local_search.rs` compares a plain GA, a memetic GA with `PermutationHillClimbing` and a memetic GA with `SimulatedAnnealing` plus a 2-opt delta hook, on a 30-city circle and a 50-city random TSP instance at equal generations (the memetic variants do more evaluations per generation).

### Feature-isolated benches

Two bench files require non-default features:

```bash
# de.rs — Differential Evolution strategies (requires benchmarks feature)
cargo bench --bench de --features benchmarks

# metrics_observer.rs — cost of `MetricsObserver` (requires observer-metrics)
cargo bench --bench metrics_observer --features observer-metrics
```

### Controlling sample count

Default sample count is set per-bench via the `#[divan::bench(sample_count = N)]` attribute.
Long-running benches (de, alps, cellular, scatter) use `sample_count = 10` to keep CI wall-clock
reasonable. You can override at runtime:

```bash
cargo bench --bench selection -- --sample-count 50
```

## Overview

This module provides implementations of well-known single-objective, bi-objective (ZDT), and many-objective (DTLZ) benchmark functions behind the `benchmarks` feature flag. All functions implement the `BenchmarkFn` trait which provides a unified `evaluate(&[f64]) -> Vec<f64>` interface along with metadata (name, bounds, known optimum).

**Feature flag:** Add `benchmarks` to your `Cargo.toml`:

```toml
genetic_algorithms = { version = "3.2.0", features = ["benchmarks"] }
```

## Key Concepts

### BenchmarkFn Trait

All benchmark functions implement the `BenchmarkFn` trait:

| Method | Returns | Description |
|--------|---------|-------------|
| `name(&self)` | `&'static str` | Human-readable function name. |
| `bounds(&self)` | `&[(f64, f64)]` | Per-dimension `(lower, upper)` bounds. |
| `optimum_value(&self)` | `Vec<f64>` | Known optimum objective vector. |
| `evaluate(&self, x: &[f64])` | `Vec<f64>` | Evaluate at point x. Returns `vec![f]` for single-objective, `vec![f1, f2, ...]` for multi-objective. |

### Single-Objective Benchmarks

| Function | Type | Dimensions | Bounds | Optimum |
|----------|------|------------|--------|---------|
| `Sphere` | Unimodal, convex | Any | [-100, 100] | f(0) = 0 |
| `Rastrigin` | Multimodal | Any | [-5.12, 5.12] | f(0) = 0 |
| `Ackley` | Multimodal | Any | [-32, 32] | f(0) = 0 |

### ZDT Bi-Objective Benchmarks

| Function | Type | Dimensions | Features |
|----------|------|------------|----------|
| `ZDT1` | Convex | 30 | Convex Pareto front |
| `ZDT2` | Non-convex | 30 | Non-convex Pareto front |
| `ZDT3` | Disconnected | 30 | Disconnected Pareto front (5 segments) |
| `ZDT4` | Many local fronts | 10 | 21^9 local Pareto fronts |
| `ZDT5` | Deceptive | 11 | Binary-representation biased |
| `ZDT6` | Non-uniform density | 10 | Variable density along the front |

### DTLZ Many-Objective Benchmarks

| Function | Type | Features |
|----------|------|----------|
| `DTLZ1` | Linear | Linear Pareto front (hyperplane f1+...+fM = 0.5) |
| `DTLZ2` | Concave | Spherical Pareto front (quarter-sphere) |
| `DTLZ3` | Many local fronts | DTLZ2 with 10^K local fronts |
| `DTLZ4` | Biased density | DTLZ2 with variable density |
| `DTLZ5` | Degenerate | Reduced-dimension Pareto front |
| `DTLZ6` | Degenerate, biased | DTLZ5 with biased mapping |
| `DTLZ7` | Disconnected | Disconnected Pareto front |

## Usage Example

Give the number of variables to `new`. `Default` gives the usual one.

```rust
use genetic_algorithms::benchmarks::{BenchmarkFn, Rastrigin, Sphere, DTLZ2, ZDT1};

assert_eq!(Sphere::new(5).evaluate(&[0.0; 5]), vec![0.0]);
println!("{:?}", Rastrigin::new(3).evaluate(&[1.0, 2.0, 3.0]));

// One value per objective.
assert_eq!(ZDT1::new(30).evaluate(&[0.5; 30]).len(), 2);
assert_eq!(DTLZ2::new(12, 3).evaluate(&[0.5; 12]).len(), 3); // 12 variables, 3 objectives
```

### With a GA

```rust
use genetic_algorithms::benchmarks::{BenchmarkFn, Rastrigin};
use genetic_algorithms::chromosomes::{ChromosomeLength, Range};
use genetic_algorithms::ga::Ga;
use genetic_algorithms::genotypes::Range as Gene;
use genetic_algorithms::initializers::range_random_initialization;
use genetic_algorithms::operations::{GaussianParams, Mutation};
use genetic_algorithms::traits::{ConfigurationT, MutationConfig, StoppingConfig};

let function = Rastrigin::new(5);
// The bounds are the same in every dimension.
let alleles = vec![Gene::new(0, vec![function.bounds()[0]], 0.0)];

let mut ga = Ga::<Range<f64>>::new()
    .with_chromosome_length(ChromosomeLength::Fixed(5))
    .with_population_size(100)
    .with_max_generations(200)
    .with_initialization_fn(move |n, _| range_random_initialization(n, Some(&alleles)))
    .with_fitness_fn(move |dna: &[Gene<f64>]| {
        let x: Vec<f64> = dna.iter().map(|g| g.value).collect();
        function.evaluate(&x)[0]
    })
    .with_mutation_method(Mutation::Gaussian(GaussianParams { sigma: Some(0.1) }))
    .build()
    .unwrap();
println!("best fitness {}", ga.run().unwrap().best_chromosome.fitness);
```

For the multi-objective functions, call `evaluate` in the `calculate_fitness` of your chromosome; see [A complete run](multi_objective.md#a-complete-run).

## See Also

- [Multi-Objective Concepts](multi_objective.md) — Quality indicators for benchmark evaluation
- [docs.rs/genetic_algorithms::benchmarks](https://docs.rs/genetic_algorithms/latest/genetic_algorithms/benchmarks/index.html) — Module API reference
- [Cargo.toml feature flags](https://github.com/leimbernon/rust_genetic_algorithms/blob/main/Cargo.toml)
