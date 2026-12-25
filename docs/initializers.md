# Population Initialization

> How the first population is created.

## Overview

`with_initialization_fn` takes a function that creates the genes of **one** chromosome. The engine calls it once per individual:

```rust,ignore
Fn(genes_per_chromosome: usize, alleles: Option<&[Gene]>) -> Vec<Gene>
```

`alleles` is what you gave to `with_alleles`, or `None`. A closure can also capture its own alleles, as in the examples below.

## Functions in the library

| Function | Genes | Description |
|----------|-------|-------------|
| `binary_random_initialization` | `Binary` | Random `true` or `false`. Ignores the alleles. |
| `range_random_initialization` | `Range<T>` | A random value in the limits of a random allele. |
| `list_random_initialization` | `List<T>` | Random alleles; they can repeat. |
| `list_random_initialization_without_repetitions` | `List<T>` | A random order of the alleles. |
| `generic_random_initialization::<U>` | the genes of `U` | Random alleles; they can repeat. |
| `generic_random_initialization_without_repetitions::<U>` | the genes of `U` | A random order of the alleles. |

Two functions have other parameters, so call them from a closure:

| Function | Genes | Description |
|----------|-------|-------------|
| `unique_random_initialization(&values)` | `UniqueGenotype<T>` | A random permutation of the values. |
| `multi_range_random_initialization(&bounds, &mutation_rates)` | `MultiRangeGenotype<T>` | One value for each pair of limits. |

[Genetic programming](gp.md#initialization) creates whole trees and has its own function.

## Examples

### Range

```rust
use genetic_algorithms::chromosomes::{ChromosomeLength, Range};
use genetic_algorithms::ga::Ga;
use genetic_algorithms::genotypes::Range as Gene;
use genetic_algorithms::initializers::range_random_initialization;
use genetic_algorithms::traits::ConfigurationT;

let alleles = vec![Gene::new(0, vec![(-5.12, 5.12)], 0.0_f64)];

let ga = Ga::<Range<f64>>::new()
    .with_chromosome_length(ChromosomeLength::Fixed(10))
    .with_population_size(100)
    .with_initialization_fn(move |n, _| range_random_initialization(n, Some(&alleles)))
    .with_fitness_fn(|dna: &[Gene<f64>]| dna.iter().map(|g| g.value * g.value).sum())
    .build()
    .unwrap();
```

### Permutation

```rust
use genetic_algorithms::initializers::{
    list_random_initialization_without_repetitions, unique_random_initialization,
};
use genetic_algorithms::genotypes::List;

let cities = [10, 20, 30, 40];
let tour = unique_random_initialization(&cities);
assert_eq!(tour.len(), 4);

let names = vec!["A", "B", "C"];
let alleles: Result<Vec<_>, _> =
    (0..3).map(|id| List::new(id, names.clone(), names[id as usize])).collect();
let alleles = alleles.unwrap();
let order = list_random_initialization_without_repetitions(3, Some(&alleles));
assert_eq!(order.len(), 3);
```

### Your own function

Take the random numbers from `make_rng`, so that `with_rng_seed` covers them:

```rust
use genetic_algorithms::genotypes::Binary;
use genetic_algorithms::rng::make_rng;
use rand::Rng;

// One gene in ten is `true`.
let sparse = |n: usize, _alleles: Option<&[Binary]>| -> Vec<Binary> {
    let mut rng = make_rng();
    (0..n)
        .map(|i| Binary { id: i as i32, value: rng.random_bool(0.1) })
        .collect()
};
assert_eq!(sparse(8, None).len(), 8);
```

## Start from known solutions

`Ga` has three ways. Use only one of them.

| Method | The first population is |
|--------|-------------------------|
| `with_seeds(chromosomes)` | your chromosomes, and random ones up to the population size. Set their fitness first: the engine does not evaluate them |
| `with_population(population)` | the population you give |
| `with_checkpoint(path)` | the one of a saved run; needs the `serde` feature. See [Checkpointing](configuration.md#checkpointing-saveprogressconfiguration) |

`with_chromosome_template` is not a start population. It can be combined with `with_seeds`, and it gives the structure of the chromosomes that the engine creates, for example the groups of a `MultiUniqueChromosome`. See the [example](chromosomes.md#multiuniquechromosome-in-ga).

## See Also

- [Genotypes](genotypes.md) and [Chromosomes](chromosomes.md)
- [docs.rs/genetic_algorithms::initializers](https://docs.rs/genetic_algorithms/latest/genetic_algorithms/initializers/index.html)
