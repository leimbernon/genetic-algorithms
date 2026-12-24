# Niching and Fitness Sharing

> Reduces the fitness of similar individuals to maintain population diversity and prevent a single peak from dominating.

## Overview

Fitness sharing (also called niching) is a diversity-preserving mechanism that penalizes individuals that are too similar to others in the population. The adjusted fitness of each individual is reduced by a factor proportional to the number of other individuals within its "niche" — a region of the genotype space defined by the sharing radius.

The key idea: instead of converging on a single elite solution, the population maintains multiple distinct solutions across different peaks of the fitness landscape.

## Key Concepts

### How Fitness Sharing Works

1. For each individual `i`, compute the **niche count** `m_i` — the sum of sharing function values with all other individuals.
2. Compute **adjusted fitness** as `f'_i = f_i / m_i`.
3. The sharing function is defined as:
   ```text
   sh(d_ij) = 1 - (d_ij / sigma_share)^alpha   if d_ij < sigma_share
   sh(d_ij) = 0                                  otherwise
   ```
   where `d_ij` is the distance between individuals i and j, `sigma_share` is the sharing radius, and `alpha` controls the shape of the sharing function.

The distance is measured on the DNA:

| Genes | Distance |
|-------|----------|
| `Range<T>`, `MultiRangeGenotype<T>` with `T` one of `f64`, `f32`, `i32`, `i64` | Euclidean distance of the values |
| `Binary` | Number of positions with a different value |
| `List<T>`, `UniqueGenotype<T>` and your own types | Number of positions with a different `id()` |

Choose `sigma_share` in those units.

`Ga` makes a crowded individual worse in the direction of the problem: it divides the fitness by the niche count when maximising, multiplies it when minimising (the other way round for negative values), and multiplies the distance to the target for `FixedFitness`.

With constraint functions set, the feasibility rules are applied again after sharing, so an infeasible individual still ranks below every feasible one. The best individual is judged on its un-shared fitness. See [Constraints](constraints.md).

### NichingConfiguration

| Parameter | Type | Default | Description |
|-----------|------|---------|-------------|
| `enabled` | `bool` | `false` | Whether fitness sharing is enabled. |
| `sigma_share` | `f64` | `1.0` | Sharing radius. Individuals closer than this share fitness. |
| `alpha` | `f64` | `1.0` | Shape parameter for the sharing function. Higher values make it steeper. |

### Guiding Sigma Share Selection

The sharing radius `sigma_share` is the most important parameter. Guidelines:

- **Known number of peaks (k):** Set `sigma_share` so that each peak's radius covers approximately `pop_size / k` individuals.
- **Unknown landscape:** Start with `sigma_share = 0.1 * (max_bound - min_bound)` for a single dimension, scaled by `sqrt(dimensions)`.
- **Too small:** Niches are too narrow; individuals within a peak don't share, leading to single-peak convergence.
- **Too large:** Fitness sharing becomes effectively uniform; diversity pressure is lost.

## Usage Example

```rust
use genetic_algorithms::chromosomes::{ChromosomeLength, Range};
use genetic_algorithms::configuration::ProblemSolving;
use genetic_algorithms::ga::Ga;
use genetic_algorithms::genotypes::Range as Gene;
use genetic_algorithms::initializers::range_random_initialization;
use genetic_algorithms::operations::{GaussianParams, Mutation};
use genetic_algorithms::traits::{
    ChromosomeT, ConfigurationT, LinearChromosome, MutationConfig, NichingConfig, StoppingConfig,
};

let alleles = vec![Gene::new(0, vec![(-5.0, 5.0)], 0.0)];
let mut ga = Ga::<Range<f64>>::new()
    .with_population_size(100)
    .with_chromosome_length(ChromosomeLength::Fixed(1))
    .with_initialization_fn(move |n, _| range_random_initialization(n, Some(&alleles)))
    // Two equal peaks, at -2 and 2.
    .with_fitness_fn(|dna: &[Gene<f64>]| {
        let x = dna[0].value;
        (-(x - 2.0).powi(2) / 0.5).exp() + (-(x + 2.0).powi(2) / 0.5).exp()
    })
    .with_mutation_method(Mutation::Gaussian(GaussianParams { sigma: Some(0.2) }))
    .with_problem_solving(ProblemSolving::Maximization)
    .with_max_generations(50)
    .with_niching_enabled(true)
    .with_niching_sigma_share(1.0)
    .with_niching_alpha(1.0)
    .build()
    .unwrap();

let population = ga.run().unwrap();
let near = |peak: f64| {
    let close = |x: f64| (x - peak).abs() < 0.5;
    population.chromosomes.iter().filter(|c| close(c.dna()[0].value)).count()
};
println!("{} individuals near -2, {} near 2", near(-2.0), near(2.0));
```

Niching belongs to `Ga`. During the run the stored fitness of the individuals is the shared one, and `best_chromosome` is the best by that fitness. With constraints, it is the best by the fitness before sharing. To get the original value, call your fitness function on the DNA.

## Performance Considerations

- Fitness sharing compares every pair of individuals, so its cost grows with the square of the population size, in every generation. For large populations (> 1000), measure it before you enable it.
- It needs no extra fitness evaluations.

## See Also

- [Operations Overview](operations.md) — All operator categories
- [docs.rs/genetic_algorithms::niching](https://docs.rs/genetic_algorithms/latest/genetic_algorithms/niching/index.html) — Module API reference
- [niching example](https://github.com/leimbernon/rust_genetic_algorithms/tree/main/examples/niching.rs)
