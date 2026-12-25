# Population Management

> The set of chromosomes of a generation, its best individual and two aggregate statistics.

## Overview

`Population<U>` holds the current chromosomes and the best one found so far. `Ga::run()` returns a
reference to it, and `ga.population` stays available afterwards. You can also build one by hand and
start a run from it with `Ga::with_population`.

`U` is any `ChromosomeT`.

| Field | Type | Description |
|-------|------|-------------|
| `chromosomes` | `Vec<U>` | Current individuals |
| `best_chromosome` | `U` | Best individual so far, according to `ProblemSolving` |
| `f_avg` | `f64` | Average fitness, updated by `recalculate_aga` (adaptive GA) |
| `f_max` | `f64` | Largest fitness, updated by `recalculate_aga` (adaptive GA) |

| Method | Description |
|--------|-------------|
| `new(chromosomes)` / `new_empty()` | Create a population |
| `add_chromosomes(&mut vec)` | Move the chromosomes of `vec` into the population |
| `size()` | Number of individuals |
| `fitness_calculation(threads, problem_solving)` | Evaluate the individuals whose fitness is NaN and update the best. `threads` is ignored: rayon's pool decides |
| `decide_best_chromosome(&candidate, problem_solving)` | Keep `candidate` as the best if it is better |
| `recalculate_aga()` | Recompute `f_avg` and `f_max` |

`Population` also implements `Clone`, `Display`, `Default`, `IntoIterator`, `FromIterator`, `Index`
and `IndexMut`, and `Serialize` / `Deserialize` with the `serde` feature.

## Usage

```rust
use genetic_algorithms::chromosomes::Binary;
use genetic_algorithms::configuration::ProblemSolving;
use genetic_algorithms::fitness::count_true;
use genetic_algorithms::population::Population;
use genetic_algorithms::traits::{ChromosomeT, LinearChromosome};

let mut population: Population<Binary> = ["1010", "1110", "0000"]
    .iter()
    .map(|bits| {
        let mut chromosome = Binary::new();
        chromosome.dna_from_string(bits).expect("only 0 and 1");
        chromosome.set_fitness_fn(count_true);
        chromosome
    })
    .collect();

// New chromosomes have a NaN fitness, so all three are evaluated here.
population.fitness_calculation(1, ProblemSolving::Maximization);
assert_eq!(population.best_chromosome.fitness(), 3.0);

population.recalculate_aga();
assert_eq!(population.f_max, 3.0);
assert_eq!(population.f_avg, 5.0 / 3.0);
assert_eq!(population.size(), 3);
```

## Related

- [chromosomes.md](chromosomes.md) — Chromosome types
- [fitness.md](fitness.md) — Fitness functions
- [initializers.md](initializers.md) — Building the first population
- [Source: src/population.rs](../src/population.rs)
