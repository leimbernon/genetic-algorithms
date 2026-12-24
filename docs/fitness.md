# Fitness Evaluation

> How individuals are scored: plain functions, batch evaluation, surrogates and caching.

## Overview

A fitness function takes the DNA of one chromosome and returns an `f64`. `ProblemSolving` says
whether lower or higher is better. Most runs need nothing else:

```rust
use genetic_algorithms::chromosomes::Binary;
use genetic_algorithms::fitness::count_true;
use genetic_algorithms::ga::Ga;

// `count_true` counts the genes that are `true` (the OneMax problem).
let ga: Ga<Binary> = Ga::default().with_fitness_fn(count_true);
```

A fitness must be a comparable number. `Ga` stops with a `GaError` when it has to select among NaN
values, so map failed evaluations to a very bad finite value instead.

## Options

| Item | Use it when |
|------|-------------|
| `Ga::with_fitness_fn(f)` | the fitness of an individual depends only on its own DNA |
| `Ga::with_batch_evaluator(Arc<dyn BatchFitnessEvaluator<U>>)` | it is cheaper to evaluate the whole population at once (GPU, remote service). Cannot be combined with `with_fitness_fn` |
| `Ga::with_surrogate(model, fraction)` | the real fitness is expensive: a `SurrogateModel` ranks the offspring and only the best `fraction` is evaluated |
| `Ga::with_fitness_cache_size(n)` | the same DNA comes back often: an LRU cache of `n` entries avoids the repeated calls |
| `Ga::with_constraint_fns(fns)` | solutions can be infeasible, see [constraints.md](constraints.md) |

CMA-ES also takes a batch evaluator, and DE, CMA-ES, PSO and EDA have a cache size in their
configuration.

## Batch evaluation

```rust
use std::sync::Arc;
use genetic_algorithms::chromosomes::Binary;
use genetic_algorithms::fitness::{count_true, BatchFitnessEvaluator};
use genetic_algorithms::ga::Ga;
use genetic_algorithms::traits::LinearChromosome;

struct OneMaxBatch;

impl BatchFitnessEvaluator<Binary> for OneMaxBatch {
    /// One value per chromosome, in the same order.
    fn evaluate_batch(&self, chromosomes: &[Binary]) -> Vec<f64> {
        chromosomes.iter().map(|c| count_true(c.dna())).collect()
    }
}

let ga: Ga<Binary> = Ga::default().with_batch_evaluator(Arc::new(OneMaxBatch));
```

## `FitnessFnWrapper`

The built-in chromosomes store their fitness function in a `FitnessFnWrapper<G>`, a clonable and
thread-safe wrapper. Use it if you write a chromosome type of your own:

```rust
use genetic_algorithms::fitness::FitnessFnWrapper;
use genetic_algorithms::genotypes::Range as RangeGene;

fn sum_squares(dna: &[RangeGene<f64>]) -> f64 {
    dna.iter().map(|gene| gene.value() * gene.value()).sum()
}

let fitness_fn = FitnessFnWrapper::new(sum_squares);
let dna = [1.0, -2.0, 3.0].map(|v| RangeGene::new(0, vec![(-5.0, 5.0)], v));
assert_eq!(fitness_fn.call(&dna), 14.0);
```

## Related

- [traits.md](traits.md) — `ChromosomeT` and `VectorFitness`
- [constraints.md](constraints.md) — Penalties, repair and feasibility rules
- [Source: src/fitness.rs](../src/fitness.rs)
- [Example: surrogate_rastrigin](../examples/surrogate_rastrigin.rs)
