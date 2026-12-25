# Survivor Selection Operators

> Which individuals pass to the next generation.

## Overview

After the crossover and the mutation, parents and offspring share one pool that is larger than the population. The survivor operator reduces it to `population_size`. "Better" follows `ProblemSolving` in all of them.

## Available Operators

| Variant | Who survives |
|---------|--------------|
| `Fitness` (default) | The best of parents and offspring |
| `Age` | The youngest |
| `MuPlusLambda` | The best of parents and offspring; the name used in evolution strategies |
| `MuCommaLambda` | The offspring; the best parents only fill the gaps |
| `DeterministicCrowding` | The better one of each offspring and its most similar parent |

The engines set the age of every offspring to 0 and add 1 to the age of the others in each generation.

## Usage

```rust
use genetic_algorithms::chromosomes::{Binary, ChromosomeLength};
use genetic_algorithms::configuration::ProblemSolving;
use genetic_algorithms::fitness::count_true;
use genetic_algorithms::ga::Ga;
use genetic_algorithms::initializers::binary_random_initialization;
use genetic_algorithms::operations::{Mutation, Survivor};
use genetic_algorithms::traits::{
    ConfigurationT, ElitismConfig, MutationConfig, StoppingConfig,
};

let mut ga = Ga::<Binary>::new()
    .with_population_size(50)
    .with_chromosome_length(ChromosomeLength::Fixed(20))
    .with_initialization_fn(binary_random_initialization)
    .with_fitness_fn(count_true)
    .with_mutation_method(Mutation::BitFlip)
    .with_survivor_method(Survivor::MuCommaLambda)
    .with_elitism(2)
    .with_problem_solving(ProblemSolving::Maximization)
    .with_max_generations(100)
    .build()
    .unwrap();
assert!(ga.run().unwrap().best_chromosome.fitness >= 15.0);
```

`with_elitism(n)` keeps the `n` best individuals whatever the operator does. Use it with `Age` and `MuCommaLambda`, which can lose the best one.

An operator can also be called on its own:

```rust
use genetic_algorithms::chromosomes::Binary;
use genetic_algorithms::configuration::{LimitConfiguration, ProblemSolving};
use genetic_algorithms::operations::{survivor, Survivor};
use genetic_algorithms::traits::ChromosomeT;

let mut population: Vec<Binary> = [3.0, 1.0, 2.0]
    .into_iter()
    .map(|fitness| {
        let mut c = Binary::new();
        c.set_fitness(fitness);
        c
    })
    .collect();
let limits = LimitConfiguration {
    problem_solving: ProblemSolving::Minimization,
    ..Default::default()
};
survivor::factory(Survivor::Fitness, &mut population, 2, limits).unwrap();
let fitness: Vec<f64> = population.iter().map(|c| c.fitness()).collect();
assert!(!fitness.contains(&3.0)); // the worst one is gone
```

`survivor::factory` returns `GaError::SelectionError` when a fitness is NaN.

## Operator Details

### Fitness and MuPlusLambda

Both keep the best of the pool, so the best fitness never gets worse. They converge fast and can lose diversity.

### Age

Removes the oldest individuals first. It keeps the diversity high and converges more slowly.

### MuCommaLambda

The offspring replace the parents, whatever their fitness. When a generation has fewer offspring than `population_size`, for example with a crossover probability below 1, the best parents fill the remaining places. It helps to leave local optima.

### DeterministicCrowding

Each offspring competes with the most similar parent that is still free, and the better one survives. The similarity is the Euclidean distance for numeric genes and the number of different genes otherwise. An offspring without a free parent survives. It keeps several peaks of a multimodal problem alive and needs no parameters.

### Parsimony Pressure

Not an operator but a penalty for long chromosomes, combined with any of them. `with_length_penalty(p)` makes the fitness of each individual worse by `p × length` while the survivors are chosen: it subtracts it when maximising, and adds it when minimising. The stored fitness does not change. Use it in `Ga` and `IslandGa` when `Mutation::Insertion` makes the chromosomes grow.

```rust
use genetic_algorithms::chromosomes::{Binary, ChromosomeLength};
use genetic_algorithms::ga::Ga;
use genetic_algorithms::operations::Mutation;
use genetic_algorithms::traits::{ConfigurationT, MutationConfig, SurvivorConfig};

let _builder = Ga::<Binary>::new()
    .with_chromosome_length(ChromosomeLength::Variable { min: 2, max: 40 })
    .with_mutation_method(Mutation::Insertion)
    .with_length_penalty(0.01);
```

## Related

- [Operations Overview](../operations.md)
- [Extension Operators](extension.md)
- [`survivor` on docs.rs](https://docs.rs/genetic_algorithms/latest/genetic_algorithms/operations/survivor/index.html)
