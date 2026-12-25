# Selection Operators

> How the parents of each generation are chosen.

## Overview

A selection operator picks groups of parents from the population. The groups have two parents, or `num_parents` for the multi-parent crossovers (`Undx`, `Spx`, `Pcx`).

**Direction.** Inside a run, `Ga`, `IslandGa`, `GpGa` and `CellularEngine` select in the direction of `ProblemSolving`: the lower fitness for `Minimization`, the higher for `Maximization`, and the closest to the target for `FixedFitness`. Functions called directly, such as `selection::factory`, have no `ProblemSolving` and prefer the higher fitness.

## Available Operators

| Variant | Description | Parameter |
|---------|-------------|-----------|
| `Random` | Every individual takes part at most once, whatever its fitness | — |
| `RouletteWheel` | Probability proportional to the fitness, or to the distance to the worst when a fitness is negative | — |
| `StochasticUniversalSampling` | Like the roulette, with evenly spaced pointers | — |
| `Tournament` (default) | Two random individuals compete and the better one wins | — |
| `Rank` | Probability proportional to the rank | — |
| `Boltzmann` | Probability from `exp(fitness / temperature)` | `boltzmann_temperature` (`1.0`) |
| `Truncation` | Random parents from the best half | — |
| `Clearing` | Only the best of each fitness niche can be a parent | `niche_radius` (`0.1`) |
| `Lexicase` | Filters the population case by case, in random order | — |
| `EpsilonLexicase` | Lexicase with a tolerance | `epsilon` (`0.0` = automatic) |

## Usage

```rust
use genetic_algorithms::chromosomes::{ChromosomeLength, Range};
use genetic_algorithms::configuration::ProblemSolving;
use genetic_algorithms::ga::Ga;
use genetic_algorithms::genotypes::Range as Gene;
use genetic_algorithms::initializers::range_random_initialization;
use genetic_algorithms::operations::{GaussianParams, Mutation, Selection};
use genetic_algorithms::traits::{
    ConfigurationT, MutationConfig, SelectionConfig, StoppingConfig,
};

let alleles = vec![Gene::new(0, vec![(-5.0, 5.0)], 0.0)];
let mut ga = Ga::<Range<f64>>::new()
    .with_population_size(50)
    .with_chromosome_length(ChromosomeLength::Fixed(3))
    .with_initialization_fn(move |n, _| range_random_initialization(n, Some(&alleles)))
    .with_fitness_fn(|dna: &[Gene<f64>]| dna.iter().map(|g| g.value * g.value).sum())
    .with_selection_method(Selection::Rank)
    .with_number_of_couples(25)
    .with_mutation_method(Mutation::Gaussian(GaussianParams { sigma: Some(0.3) }))
    .with_problem_solving(ProblemSolving::Minimization)
    .with_max_generations(50)
    .build()
    .unwrap();
let best = ga.run().unwrap().best_chromosome.fitness;
assert!(best < 1.0);
```

`with_number_of_couples` sets the number of parent groups per generation. When it is not set, `Ga`, `IslandGa` and `GpGa` use half the population.

An operator can also be called on its own:

```rust
use genetic_algorithms::chromosomes::Binary;
use genetic_algorithms::configuration::SelectionConfiguration;
use genetic_algorithms::operations::{selection, Selection};
use genetic_algorithms::traits::ChromosomeT;

let population: Vec<Binary> = [1.0, 4.0, 2.0, 8.0]
    .into_iter()
    .map(|fitness| {
        let mut c = Binary::new();
        c.set_fitness(fitness);
        c
    })
    .collect();
let configuration = SelectionConfiguration {
    method: Selection::Truncation,
    number_of_couples: 3,
    ..Default::default()
};
// One thread and two parents per group. The result holds indices into `population`.
let groups = selection::factory(&population, configuration, 1, 2).unwrap();
assert_eq!(groups.len(), 3);
assert!(groups.iter().flatten().all(|&i| i == 1 || i == 3), "only the best half");
```

`selection::factory` returns `GaError::SelectionError` when the population has fewer than two individuals or a fitness is NaN.

## Operator Details

### Tournament

Every parent is the better one of two individuals drawn at random. The tournament size is always 2. The number of groups is limited to the population size divided by the parents per group. A good default.

### Roulette Wheel

An individual is chosen with a probability proportional to its weight. The weight is the fitness when no value is negative and the total is positive. Otherwise, and always for `Minimization` and `FixedFitness`, it is the distance to the worst individual. So any fitness works: the worst individual is never chosen, and equal values weigh the same. Only an empty population or a NaN fitness returns no groups. Populations with no negative fitness and a positive total choose as they always did.

A single very fit individual can take over the population. Use `Rank` if that happens.

### Stochastic Universal Sampling

The same weights and probabilities as the roulette wheel, but one random start and evenly spaced pointers choose all the parents. The number of times an individual is chosen stays close to its expected value.

### Rank

The probability depends on the position in the ranking and not on the fitness itself. It keeps a steady pressure when the fitness values are very different or almost equal.

### Boltzmann

Weights individuals by `exp(fitness / temperature)`. A high temperature approaches a random choice, and a low one always takes the best. The temperature is `SelectionConfiguration::boltzmann_temperature`, `1.0` by default. It has no builder method and stays constant during the run.

### Truncation

Discards the worst half of the population (it keeps at least two individuals) and picks parents at random from the rest. The pressure is high and the diversity drops fast.

### Clearing

Orders the population by fitness. Each individual that is not cleared yet becomes the winner of a niche and clears all the others whose fitness is within `with_niche_radius` of its own. The parents are chosen at random among the winners. The niche is measured on the fitness, not on the DNA; for sharing based on the DNA see [Niching](../niching.md).

### Lexicase and EpsilonLexicase

For problems whose fitness is a list of cases. The chromosome implements `VectorFitness`, its `calculate_fitness` stores the score of every case, and the run starts with `Ga::run_lexicase()` instead of `run()`. For each parent the cases are shuffled, and each case keeps only the individuals with the best score in it. `ProblemSolving` decides whether a high or a low score is better.

`EpsilonLexicase` also keeps those within a tolerance of the best. Set it with `with_epsilon_lexicase`; `0.0` uses the median absolute deviation of each case.

After the selection the scalar fitness of every individual is the mean of its cases. `selection::factory` rejects both methods; `selection::factory_lexicase` runs them outside an engine.

## Related

- [Operations Overview](../operations.md)
- [Survivor Operators](survivor.md)
- [`selection` on docs.rs](https://docs.rs/genetic_algorithms/latest/genetic_algorithms/operations/selection/index.html)
