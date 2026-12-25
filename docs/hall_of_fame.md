# Hall of Fame

> Bounded archive of top-N unique solutions across a GA run, with optional minimum-distance diversity filtering.

## Overview

The Hall of Fame maintains an ordered archive of the best solutions discovered during a GA run. It stores chromosomes from best to worst, with configurable capacity and optional diversity enforcement. The archive persists across all generations, preserving elite solutions even if the population loses them.

Each entry includes the chromosome, the generation number when it was added, and the fitness value at addition.

## Key Concepts

### HallOfFame\<U\>

The main archive struct, generic over chromosome type `U: ChromosomeT`.

| Method | Description |
|--------|-------------|
| `new(config)` | Creates an empty archive. |
| `try_insert(&mut self, &chromosome, generation)` | Tries to insert a copy of a chromosome. Returns `true` if it is admitted. |
| `would_qualify(&self, &chromosome)` | Whether the fitness is good enough. It does not check duplicates or distances. |
| `solutions(&self)`, `entries(&self)`, `iter(&self)` | The archived solutions, best first. |
| `top(&self, k)` | The best `k`. |
| `len(&self)`, `is_empty(&self)`, `capacity(&self)` | Sizes. |

### Admission Criteria

A chromosome is admitted if **all** of the following are satisfied:
1. Its fitness is not NaN.
2. The archive is not full, or its fitness is at least as good as the worst entry.
3. Its DNA is not already in the archive (the same gene ids and, for `Range` and `Binary` genes, the same values).
4. It is not closer than `min_distance` to any entry, measured with the configured `DistanceMetric`. The entry already there stays, even if the new one is better.

`Ga` judges the fitness in the direction of its `ProblemSolving`. An archive created with `HallOfFame::new` prefers the higher fitness.

### HallOfFameConfig

| Field | Type | Default | Description |
|-------|------|---------|-------------|
| `capacity` | `usize` | `100` | Maximum number of archived solutions. |
| `distance_metric` | `DistanceMetric` | `Fitness { min_distance: 0.0 }` | Diversity filtering strategy. |

### DistanceMetric

| Variant | Description |
|---------|-------------|
| `Fitness { min_distance }` | Euclidean distance in fitness space. `\|f1 - f2\|` for single-objective. |
| `Genotypic { min_distance }` | Fraction of differing gene positions (by id, and by value for `Range` and `Binary` genes). Range [0, 1]. |

### Entry\<U\>

| Field | Type | Description |
|-------|------|-------------|
| `chromosome` | `U` | The archived chromosome (clone). |
| `generation_added` | `u64` | Generation number when added. |
| `fitness_at_addition` | `f64` | Fitness value at addition time. |

## Usage Example

Give the configuration to the `Ga`. The run fills the archive with the individuals of every generation:

```rust
use genetic_algorithms::chromosomes::{Binary, ChromosomeLength};
use genetic_algorithms::configuration::ProblemSolving;
use genetic_algorithms::ga::Ga;
use genetic_algorithms::hall_of_fame::{DistanceMetric, HallOfFameConfig};
use genetic_algorithms::initializers::binary_random_initialization;
use genetic_algorithms::operations::Mutation;
use genetic_algorithms::traits::{ConfigurationT, MutationConfig, StoppingConfig};

let mut ga = Ga::<Binary>::new()
    .with_chromosome_length(ChromosomeLength::Fixed(32))
    .with_population_size(100)
    .with_initialization_fn(binary_random_initialization)
    .with_fitness_fn(|dna| dna.iter().filter(|g| g.value).count() as f64)
    .with_mutation_method(Mutation::BitFlip)
    .with_problem_solving(ProblemSolving::Maximization)
    .with_max_generations(50)
    .with_hall_of_fame(HallOfFameConfig {
        capacity: 10,
        // At least a tenth of the genes are different.
        distance_metric: DistanceMetric::Genotypic { min_distance: 0.1 },
    })
    .build()
    .unwrap();
ga.run().unwrap();

let archive = ga.hall_of_fame().expect("configured above");
for entry in archive.top(5) {
    println!("generation {}: {}", entry.generation_added, entry.fitness_at_addition);
}
```

The other engines have no hall of fame. Create one with `HallOfFame::new` and call `try_insert` on the solutions you want to keep.

## Performance Considerations

- Insertion uses binary search for O(log n) position finding with O(n) shift — acceptable for typical archive sizes (10-100 entries).
- Genotypic uniqueness check is O(n * m) where n is archive size and m is chromosome length.

## See Also

- [Constraints](constraints.md) — Constraint handling subsystem
- [Observer System](observer.md) — Hooks into the run
- [docs.rs/genetic_algorithms::hall_of_fame](https://docs.rs/genetic_algorithms/latest/genetic_algorithms/hall_of_fame/index.html) — Module API reference
- [hall_of_fame_demo example](https://github.com/leimbernon/rust_genetic_algorithms/tree/main/examples/hall_of_fame_demo.rs)
