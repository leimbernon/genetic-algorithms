# Mutation Operators

> How the offspring are altered at random.

## Overview

A mutation changes an offspring after the crossover, so the population can reach values that no parent has. The parameters of an operator go inside its variant, for example `Mutation::Gaussian(GaussianParams { sigma: Some(0.5) })`; `None` takes the default.

## Available Operators

| Variant | Chromosomes | Change | Parameter (default) |
|---------|-------------|--------|---------------------|
| `Swap` (default) | any | Two genes swap places | — |
| `Inversion` | any | Reverses a segment | — |
| `Scramble` | any | Shuffles a segment | — |
| `PermutationInsert` | any | Moves one gene to another place | — |
| `BitFlip` | `Binary` | Flips one gene | — |
| `Value` | `Range<T>` | New random value for one gene | — |
| `ListValue` | `ListChromosome<T>` | Another allele for one gene | — |
| `Uniform` | `Range<T>` | New random value for one gene | — |
| `Creep` | `Range<T>` | Adds a uniform step of at most `step` | `step` (`0.01`) |
| `Gaussian` | `Range<T>`, `MultiRangeChromosome<T>` | Adds normal noise | `sigma` (`0.1`) |
| `Cauchy` | `Range<T>` | Adds noise with frequent large steps | `scale` (`1.0`) |
| `LevyFlight` | `Range<T>` | Many small steps and a few very large ones | `alpha` (`1.5`) |
| `Polynomial` | `Range<T>` | Polynomial distribution (NSGA-II) | `eta` (`20.0`) |
| `NonUniform` | `Range<T>` | A change that shrinks as the run advances | `b` (`2.0`) |
| `Differential` | `Range<T>` | `x1 + f * (x2 - x3)` of three other individuals | `f` (`0.5`) |
| `SelfAdaptiveGaussian` | types with `SelfAdaptive` | Normal noise whose sigma evolves with the individual | `tau`, `tau_prime`, `sigma_min` (`1e-5`), `sigma_max` (none) |
| `Insertion` | variable length | Adds a gene | — |
| `Deletion` | variable length | Removes a gene | — |

The parameters are absolute, not relative to the range of the gene. `sigma: 0.1` is a small step for a gene in `[-5, 5]` and a large one in `[0, 0.2]`. Set it for your problem: with the default sigma a run can stay in a local optimum. Values that leave the range of a gene are limited to its bounds. `MultiRangeChromosome<T>` ignores `sigma` and uses the rate stored in each gene.

`UniqueChromosome<T>` accepts only the mutations that keep a permutation: `Swap`, `Inversion`, `Scramble` and `PermutationInsert`.

### Probability

| Builder | Default | Description |
|---------|---------|-------------|
| `with_mutation_method(Mutation)` | `Swap` | The operator |
| `with_mutation_probability_max(f64)` | `1.0` in `Ga`, `0.1` in `IslandGa` and the multi-objective engines | Probability that an offspring mutates |
| `with_mutation_probability_min(f64)` | `0.0` | Lower bound for the adaptive and dynamic modes |
| `with_adaptive_ga(bool)` | `false` | Fitter couples mutate less |
| `with_dynamic_mutation(bool)` | `false` | Adjusts the probability to the diversity of the population |
| `with_mutation_target_cardinality(f64)` | `0.5` | Target share of different fitness values |
| `with_mutation_probability_step(f64)` | `0.01` | Change of the probability per generation |

The adaptive and dynamic modes belong to `Ga`.

## Usage

```rust
use genetic_algorithms::chromosomes::{ChromosomeLength, Range};
use genetic_algorithms::configuration::ProblemSolving;
use genetic_algorithms::ga::Ga;
use genetic_algorithms::genotypes::Range as Gene;
use genetic_algorithms::initializers::range_random_initialization;
use genetic_algorithms::operations::{GaussianParams, Mutation};
use genetic_algorithms::traits::{ConfigurationT, MutationConfig, StoppingConfig};

let alleles = vec![Gene::new(0, vec![(-5.0, 5.0)], 0.0)];
let mut ga = Ga::<Range<f64>>::new()
    .with_population_size(50)
    .with_chromosome_length(ChromosomeLength::Fixed(3))
    .with_initialization_fn(move |n, _| range_random_initialization(n, Some(&alleles)))
    .with_fitness_fn(|dna: &[Gene<f64>]| dna.iter().map(|g| g.value * g.value).sum())
    .with_mutation_method(Mutation::Gaussian(GaussianParams { sigma: Some(0.5) }))
    .with_mutation_probability_max(0.3)
    .with_problem_solving(ProblemSolving::Minimization)
    .with_max_generations(50)
    .build()
    .unwrap();
assert!(ga.run().unwrap().best_chromosome.fitness < 1.0);
```

An operator can also be called on its own:

```rust
use genetic_algorithms::chromosomes::Binary;
use genetic_algorithms::operations::{mutation, Mutation};

let mut c = Binary::new();
c.dna_from_string("0000").unwrap();
mutation::factory(Mutation::BitFlip, &mut c).unwrap();
assert_eq!(c.phenotype().matches('1').count(), 1);
```

`mutation::factory_with_chromosome_length` does the same for `Insertion` and `Deletion`. `NonUniform` and `Differential` need the generation or the population: outside an engine, call `non_uniform::non_uniform_mutation` and `differential::differential_mutation`.

## Operator Details

### Swap, Inversion, Scramble and PermutationInsert

They change the order of the genes and never their values. On `Range` or `Binary` chromosomes the population can only recombine the values it started with, so prefer an operator of the next groups there. For a tour, `Inversion` changes the fewest neighbours. `Swap` is the smallest change when the position matters, and `Scramble` the strongest.

On a `MultiUniqueChromosome`, `Swap` and `Inversion` stay inside one group, and they are the only valid mutations of the type: `Insertion` is not valid, because it adds a gene and breaks the groups. See [Chromosome Types](../chromosomes.md#multiuniquechromosome-in-ga).

### Creep, Gaussian, Cauchy, LevyFlight and Polynomial

They add noise to one gene. `Gaussian` is a good default. `Cauchy` and `LevyFlight` make some large steps, which helps to leave local optima. A larger `eta` in `Polynomial` makes smaller changes.

### NonUniform

The change is large at the start of the run and tends to zero at `with_max_generations`. A larger `b` shrinks it faster. All the engines that mutate support it.

### Differential

The mutant is built from three random individuals, all different from the one that mutates, so the population needs at least four. All the engines that mutate support it. To use this idea as the main operator see [`DeEngine`](../engines.md#deengineu--differential-evolution).

### SelfAdaptiveGaussian

Each individual carries its own step sizes, which mutate and are selected with it. `Range<f64>` and `Range<f32>` support it.

### Insertion and Deletion

They change the length of the DNA by one, within the limits of `ChromosomeLength::Variable { min, max }`. With a fixed length they return `GaError::MutationError`. They work in `Ga` and `IslandGa`. Combine them with `Crossover::VariableLength` and, against unlimited growth, with [parsimony pressure](survivor.md#parsimony-pressure).

`Insertion` copies a gene of the same individual into a random place. `PermutationInsert` is a different operator: it moves a gene and keeps the length.

### Your own mutation

Implement `ValueMutable` for your chromosome. Its methods back `Value`, `ListValue`, `BitFlip`, `Creep` and `Gaussian`; those you do not write fall back to `Swap` and log a warning. See [Traits](../traits.md).

## Related

- [Operations Overview](../operations.md)
- [Crossover Operators](crossover.md)
- [`mutation` on docs.rs](https://docs.rs/genetic_algorithms/latest/genetic_algorithms/operations/mutation/index.html)
