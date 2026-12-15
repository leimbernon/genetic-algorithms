/*!
# Memetic Algorithm: N-Queens with Custom Local Search

This example demonstrates how to use the `genetic_algorithms` library to solve the
N-Queens problem using a memetic algorithm — a GA augmented with a custom local search
operator (min-conflicts swap).

## Problem

Place N queens on an N×N chessboard so that no two queens threaten each other.
A solution requires that no two queens share the same row, column, or diagonal.

## Representation

- Chromosome: `UniqueChromosome<i32>` where each gene represents a row on the board
- Gene index = row (0 to N-1)
- Gene value = column (0 to N-1)
- Each chromosome is a permutation of column indices -- exactly one queen per row and per column
- Only diagonal conflicts are possible (since rows and columns are unique by construction)

## Custom Local Search Operator

The `MinConflictsSwap` operator implements the `ChromosomeLocalSearch` trait:

- Up to `max_swaps` iterations:
  - Stop if `ctx.expired()` or fitness is 0 (perfect solution)
  - Find the row with the most diagonal conflicts (breaking ties with `ctx.rng`)
  - Try swapping it with every other row in place
  - Evaluate each swap through `fitness_fn` and undo
  - Apply the best swap if `ctx.is_better` says it improves
  - Store the matching fitness and count the improvement
  - Otherwise stop early

This is a template for users: edit genes in place, use only `ctx.rng`, store matching fitness, return the count.

## Notes

1. **The same number of generations is not the same work** — local search adds fitness evaluations beyond the GA's own evaluations.
2. **Seeded runs are only reproducible on one thread** (D-10). This example pins rayon to one thread so the output is identical on every run.

## Run

```sh
cargo run --example memetic_nqueens
```
*/

#[cfg(all(not(target_arch = "wasm32"), feature = "parallel"))]
fn pin_rayon_to_one_thread() {
    // Fix rayon to single thread for reproducible RNG counter ordering.
    rayon::ThreadPoolBuilder::new()
        .num_threads(1)
        .build_global()
        .ok(); // ignore error if pool already initialized
}

use genetic_algorithms::chromosomes::UniqueChromosome;
use genetic_algorithms::configuration::{LocalSearchConfiguration, ProblemSolving};
use genetic_algorithms::error::GaError;
use genetic_algorithms::ga::Ga;
use genetic_algorithms::genotypes::UniqueGenotype;
use genetic_algorithms::initializers::unique_random_initialization;
use genetic_algorithms::operations::{
    Crossover, HillClimbingConfig, LocalSearch, LocalSearchApplicationStrategy, LocalSearchContext,
    LocalSearchMode, Mutation, Selection, Survivor,
};
use genetic_algorithms::rng;
use genetic_algorithms::traits::{
    ChromosomeLocalSearch, ChromosomeT, ConfigurationT, CrossoverConfig, ElitismConfig,
    LinearChromosome, LocalSearchConfig, MutationConfig, SelectionConfig, StoppingConfig,
};
use rand::Rng;
use std::sync::Arc;

const BOARD_SIZE: usize = 32;
const POPULATION_SIZE: usize = 80;
const MAX_GENERATIONS: usize = 100;
const SEED: u64 = 42;

/// N-Queens fitness: number of pairs of queens that share a diagonal.
/// Minimum is 0 (valid solution).
fn nqueens_fitness(dna: &[UniqueGenotype<i32>]) -> f64 {
    let n = dna.len();
    let mut conflicts = 0;
    for i in 0..n {
        let col_i = dna[i].value;
        #[allow(clippy::needless_range_loop)]
        for j in (i + 1)..n {
            let col_j = dna[j].value;
            // Same diagonal if |row_i - row_j| == |col_i - col_j|
            if (i as i32 - j as i32).abs() == (col_i - col_j).abs() {
                conflicts += 1;
            }
        }
    }
    conflicts as f64
}

/// Min-conflicts swap local search operator for N-Queens.
///
/// Template for users:
/// - Edit genes in place
/// - Use only `ctx.rng` for randomness
/// - Store the fitness that matches the DNA
/// - Return the count of improvements
struct MinConflictsSwap {
    max_swaps: usize,
}

impl ChromosomeLocalSearch<UniqueChromosome<i32>> for MinConflictsSwap {
    fn improve(
        &self,
        individual: &mut UniqueChromosome<i32>,
        fitness_fn: &(dyn Fn(&[UniqueGenotype<i32>]) -> f64 + Sync),
        ctx: &mut LocalSearchContext<'_>,
    ) -> Result<usize, GaError> {
        let mut improvements = 0;

        for _ in 0..self.max_swaps {
            if ctx.expired() {
                break;
            }

            let dna = individual.dna();
            let n = dna.len();
            if n < 2 {
                break;
            }

            // Current fitness
            let current_fitness = fitness_fn(dna);
            if current_fitness == 0.0 {
                break; // Already optimal
            }

            // Find row with most conflicts
            let mut max_conflicts = 0;
            let mut worst_rows = Vec::new();
            #[allow(clippy::needless_range_loop)]
            for i in 0..n {
                let col_i = dna[i].value;
                let mut conflicts = 0;
                #[allow(clippy::needless_range_loop)]
                for j in 0..n {
                    if i == j {
                        continue;
                    }
                    let col_j = dna[j].value;
                    if (i as i32 - j as i32).abs() == (col_i - col_j).abs() {
                        conflicts += 1;
                    }
                }
                if conflicts > max_conflicts {
                    max_conflicts = conflicts;
                    worst_rows.clear();
                    worst_rows.push(i);
                } else if conflicts == max_conflicts && conflicts > 0 {
                    worst_rows.push(i);
                }
            }

            if worst_rows.is_empty() || max_conflicts == 0 {
                break; // No conflicts to resolve
            }

            // Pick a worst row randomly
            let worst_row = worst_rows[ctx.rng.random_range(0..worst_rows.len())];

            // Try swapping with every other row, pick the best
            let mut best_swap: Option<(usize, f64)> = None;
            #[allow(unused_mut)]
            let mut dna_mut = individual.dna_mut();

            for other_row in 0..n {
                if other_row == worst_row {
                    continue;
                }

                // Try swap in place
                dna_mut.swap(worst_row, other_row);
                let new_fitness = fitness_fn(dna_mut);
                dna_mut.swap(worst_row, other_row); // Undo

                if ctx.is_better(new_fitness, current_fitness) {
                    match best_swap {
                        None => best_swap = Some((other_row, new_fitness)),
                        Some((_, best_fit)) if ctx.is_better(new_fitness, best_fit) => {
                            best_swap = Some((other_row, new_fitness))
                        }
                        _ => {}
                    }
                }
            }

            if let Some((best_other, best_fit)) = best_swap {
                // Apply the best swap
                dna_mut.swap(worst_row, best_other);
                individual.set_fitness(best_fit);
                improvements += 1;
            } else {
                // No improving swap found
                break;
            }
        }

        Ok(improvements)
    }
}

fn run_ga(memetic: bool) -> f64 {
    let alphabet: Vec<i32> = (0..BOARD_SIZE as i32).collect();
    let mut builder = Ga::<UniqueChromosome<i32>>::new()
        .with_population_size(POPULATION_SIZE)
        .with_max_generations(MAX_GENERATIONS)
        .with_problem_solving(ProblemSolving::Minimization)
        .with_selection_method(Selection::Tournament)
        .with_crossover_method(Crossover::Order)
        .with_mutation_method(Mutation::Swap)
        .with_survivor_method(Survivor::Fitness)
        .with_initialization_fn(move |_n, _| unique_random_initialization(&alphabet))
        .with_fitness_fn(nqueens_fitness)
        .with_rng_seed(SEED)
        .with_number_of_couples(POPULATION_SIZE / 2)
        .with_elitism(2);

    if memetic {
        builder = builder
            .with_local_search_operator(Arc::new(MinConflictsSwap { max_swaps: 50 }))
            .with_local_search_configuration(LocalSearchConfiguration {
                application_strategy: LocalSearchApplicationStrategy::BestN { n: 5 },
                mode: LocalSearchMode::Lamarckian,
                method: LocalSearch::HillClimbing,
                hill_climbing: HillClimbingConfig::default(),
            });
    }

    let mut ga = builder.build().expect("Invalid GA configuration");
    let population = ga.run().expect("GA run failed");
    population.best_chromosome.fitness()
}

fn main() {
    // Pin rayon to one thread for reproducible seeded runs (D-10)
    #[cfg(all(not(target_arch = "wasm32"), feature = "parallel"))]
    pin_rayon_to_one_thread();

    // Pre-set seed for initialization function (runs before ga.run()).
    rng::set_seed(Some(SEED));

    println!(
        "=== N-Queens: Plain GA vs Memetic GA (board={}) ===",
        BOARD_SIZE
    );
    println!(
        "Population: {}, Generations: {}, Seed: {}",
        POPULATION_SIZE, MAX_GENERATIONS, SEED
    );

    let plain_best = run_ga(false);
    println!("Plain GA best:   {} conflicts", plain_best as i32);

    let memetic_best = run_ga(true);
    println!("Memetic GA best: {} conflicts", memetic_best as i32);
}
