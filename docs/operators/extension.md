# Extension Operators

> What `Ga` does when the population loses its diversity.

## Overview

The diversity is the standard deviation of the fitness. At the end of each generation, when it is below the threshold, `Ga` applies the extension strategy. Other engines do not use it.

## Available Strategies

| Variant | Effect |
|---------|--------|
| `Noop` (default) | Nothing |
| `MassExtinction` | Keeps the elite and a random part of the rest, `survival_rate` of the population in total |
| `MassGenesis` | Keeps the two best |
| `MassDegeneration` | Swaps genes of every individual but the elite, `mutation_rounds` times |
| `MassDeduplication` | Removes the individuals with the same genes (ids, and values for `Range` and `Binary` genes) and keeps the best of each group |

After the first two and the last one, `Ga` fills the population with new individuals from the initialization function. After `MassDegeneration` it evaluates the changed ones again.

## Configuration

| Builder | Default | Description |
|---------|---------|-------------|
| `with_extension_method(Extension)` | `Noop` | The strategy |
| `with_extension_diversity_threshold(f64)` | `0.01` | It acts when the diversity is below this value |
| `with_extension_survival_rate(f64)` | `0.1` | `MassExtinction`: fraction that survives |
| `with_extension_mutation_rounds(usize)` | `3` | `MassDegeneration`: swaps per individual |
| `with_extension_elite_count(usize)` | `1` | `MassExtinction`, `MassDegeneration`: protected individuals |

The threshold is in fitness units, so a good value depends on the problem. Look at `diversity` in `Ga::stats()` of a normal run.

## Usage

```rust
use genetic_algorithms::chromosomes::{Binary, ChromosomeLength};
use genetic_algorithms::configuration::ProblemSolving;
use genetic_algorithms::fitness::count_true;
use genetic_algorithms::ga::Ga;
use genetic_algorithms::initializers::binary_random_initialization;
use genetic_algorithms::operations::{Extension, Mutation};
use genetic_algorithms::traits::{
    ConfigurationT, ExtensionConfig, MutationConfig, StoppingConfig,
};

let mut ga = Ga::<Binary>::new()
    .with_population_size(50)
    .with_chromosome_length(ChromosomeLength::Fixed(20))
    .with_initialization_fn(binary_random_initialization)
    .with_fitness_fn(count_true)
    .with_mutation_method(Mutation::BitFlip)
    .with_problem_solving(ProblemSolving::Maximization)
    .with_max_generations(100)
    .with_extension_method(Extension::MassExtinction)
    .with_extension_diversity_threshold(0.5)
    .with_extension_survival_rate(0.2)
    .with_extension_elite_count(2)
    .build()
    .unwrap();
assert!(ga.run().unwrap().best_chromosome.fitness >= 15.0);
```

An observer receives `on_extension_triggered` each time a strategy acts; see [Observer](../observer.md).

## Cost

A generation without an extension event only pays for the standard deviation, which the statistics need anyway. The strategies that shrink the population pay for new evaluations: up to 90% of the population with the default `MassExtinction`.

## Related

- [Operations Overview](../operations.md)
- [Survivor Operators](survivor.md)
- [onemax_extension example](../../examples/onemax_extension.rs)
- [`extension` on docs.rs](https://docs.rs/genetic_algorithms/latest/genetic_algorithms/operations/extension/index.html)
