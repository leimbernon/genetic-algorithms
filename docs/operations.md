# Operations Overview

> The operators of the engines, one page per category.

You choose an operator with a variant of an enum, for example `Selection::Tournament`, and pass it to a builder method. The table shows the builder of each category and where the operators are described.

| Category | Enum | Builder | Default | Reference |
|----------|------|---------|---------|-----------|
| Parent selection | `Selection` | `with_selection_method` | `Tournament` | [selection.md](operators/selection.md) |
| Crossover | `Crossover` | `with_crossover_method` | `Uniform` | [crossover.md](operators/crossover.md) |
| Mutation | `Mutation` | `with_mutation_method` | `Swap` | [mutation.md](operators/mutation.md) |
| Survivors | `Survivor` | `with_survivor_method` | `Fitness` | [survivor.md](operators/survivor.md) |
| Extension (lost diversity) | `Extension` | `with_extension_method` | `Noop` | [extension.md](operators/extension.md) |
| Local search | `LocalSearch` | `with_local_search` | none | [memetic.md](memetic.md) |
| Genetic programming | `GpCrossover`, `GpMutation` | on `GpConfiguration` | see the page | [gp.md](gp.md) |

## Which operators suit which chromosome

| Chromosome | Crossover | Mutation |
|------------|-----------|----------|
| `Binary` | `Uniform`, `SinglePoint`, `MultiPoint` | `BitFlip` |
| `Range<T>` | `Sbx`, `BlendAlpha`, `Arithmetic`, `Uniform` | `Gaussian`, `Polynomial`, `NonUniform`, `Differential` |
| `ListChromosome<T>` | `Uniform`, `SinglePoint` | `ListValue` |
| `UniqueChromosome<T>` | `Order`, `Pmx`, `Cycle`, `EdgeRecombination` | `Swap`, `Inversion`, `Scramble`, `PermutationInsert` |
| Variable length | `VariableLength` | `Insertion`, `Deletion` |

## Example

```rust
use genetic_algorithms::chromosomes::{Binary, ChromosomeLength};
use genetic_algorithms::configuration::ProblemSolving;
use genetic_algorithms::fitness::count_true;
use genetic_algorithms::ga::Ga;
use genetic_algorithms::initializers::binary_random_initialization;
use genetic_algorithms::operations::{Crossover, Mutation, Selection, Survivor};
use genetic_algorithms::traits::{
    ConfigurationT, CrossoverConfig, MutationConfig, SelectionConfig, StoppingConfig,
};

let mut ga = Ga::<Binary>::new()
    .with_population_size(100)
    .with_chromosome_length(ChromosomeLength::Fixed(32))
    .with_initialization_fn(binary_random_initialization)
    .with_fitness_fn(count_true)
    .with_selection_method(Selection::Tournament)
    .with_crossover_method(Crossover::Uniform)
    .with_mutation_method(Mutation::BitFlip)
    .with_survivor_method(Survivor::Fitness)
    .with_problem_solving(ProblemSolving::Maximization)
    .with_max_generations(200)
    .build()
    .unwrap();
assert!(ga.run().unwrap().best_chromosome.fitness >= 28.0);
```

Each category also has a trait (`SelectionOperator`, `CrossoverOperator`, `MutationOperator`, `SurvivorOperator`, `ExtensionOperator`) and a `factory` function that runs an operator outside an engine. See [Traits](traits.md) and [the `operations` module on docs.rs](https://docs.rs/genetic_algorithms/latest/genetic_algorithms/operations/index.html).
