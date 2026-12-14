/*!
# Memetic Algorithm: Travelling Salesman with Permutation Local Search

This example compares three runs of the same genetic algorithm on a travelling-salesman
instance: a plain GA, a memetic GA with `LocalSearch::PermutationHillClimbing`, and a
memetic GA with `SimulatedAnnealing` plus a user-supplied O(1) 2-opt delta hook.

## Problem

`N_CITIES` = 40 cities on the unit circle. The optimal tour is the regular polygon, with
length `n * 2 * sin(pi / n)`, so the gap to the optimum is exact without any external data.

## Representation

`UniqueChromosome<i32>`: a tour is a permutation of the city ids, and the type guarantees
that every city appears exactly once. A `Range<i32>` chromosome could not give that
guarantee, and the permutation local search operators refuse chromosomes that are not
permutation-encoded (`build()` returns an error).

## Operators

- **Order crossover (OX)** copies a slice of one parent and fills the rest in the order of
  the other parent. It keeps the relative order of cities and always yields a valid
  permutation.
- **Inversion mutation** reverses a random segment of the tour, which is a random 2-opt move.

## Local search variants

1. Plain GA: no local search.
2. `PermutationHillClimbing` with its default configuration (swap neighbourhood, first
   improvement). Every candidate move is a full fitness evaluation.
3. `SimulatedAnnealing` with its default configuration (2-opt neighbourhood) and a
   `MoveDelta` hook. The hook prices a reversal from the two boundary edges only, so most
   moves cost a delta call instead of a full fitness call. Swap and Insert moves return
   `None` and fall back to full evaluation. The hook lives here, in the example: the
   library contains no TSP code.

If you need a non-default `LocalSearchConfiguration`, call `with_local_search_configuration`
**before** `with_local_search`: it replaces the whole configuration, including `method`.
This example uses the defaults, so it does not call it.

## Notes

1. **The comparison is at equal generations, not at equal work.** The memetic runs spend
   more fitness evaluations. The example prints full and delta evaluations for every variant.
2. **Seeded runs are only reproducible on one thread.** The example pins rayon to one thread.

## Run

```sh
cargo run --example tsp_local_search --release
RUST_LOG=debug cargo run --example tsp_local_search --release   # LogObserver lines
```
*/

#[cfg(all(not(target_arch = "wasm32"), feature = "parallel"))]
fn pin_rayon_to_one_thread() {
    // Fix rayon to a single thread for reproducible RNG counter ordering.
    rayon::ThreadPoolBuilder::new()
        .num_threads(1)
        .build_global()
        .ok(); // ignore error if pool already initialized
}

use genetic_algorithms::chromosomes::UniqueChromosome;
use genetic_algorithms::configuration::ProblemSolving;
use genetic_algorithms::ga::{Ga, TerminationCause};
use genetic_algorithms::genotypes::UniqueGenotype;
use genetic_algorithms::initializers::unique_random_initialization;
use genetic_algorithms::operations::{
    Crossover, LocalSearch, Mutation, PermutationHillClimbingConfig, PermutationMove, Selection,
    SimulatedAnnealing, SimulatedAnnealingConfig, Survivor,
};
use genetic_algorithms::population::Population;
use genetic_algorithms::rng;
use genetic_algorithms::stats::GenerationStats;
use genetic_algorithms::traits::{
    ChromosomeT, ConfigurationT, CrossoverConfig, ElitismConfig, LinearChromosome, MutationConfig,
    SelectionConfig, StoppingConfig,
};
use genetic_algorithms::LogObserver;
use std::ops::ControlFlow;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

type Gene = UniqueGenotype<i32>;
type Dist = Arc<Vec<Vec<f64>>>;

const N_CITIES: usize = 40;
const POPULATION_SIZE: usize = 60;
const GENERATIONS: usize = 60;
const SEED: u64 = 42;
const REPORT_EVERY: usize = 10;

/// `n` cities on the unit circle, city `k` at angle `2 pi k / n`.
fn circle_cities(n: usize) -> Vec<(f64, f64)> {
    (0..n)
        .map(|k| {
            let a = 2.0 * std::f64::consts::PI * k as f64 / n as f64;
            (a.cos(), a.sin())
        })
        .collect()
}

fn distance_matrix(cities: &[(f64, f64)]) -> Dist {
    let n = cities.len();
    let mut d = vec![vec![0.0; n]; n];
    for (i, row) in d.iter_mut().enumerate() {
        for (j, cell) in row.iter_mut().enumerate() {
            let dx = cities[i].0 - cities[j].0;
            let dy = cities[i].1 - cities[j].1;
            *cell = (dx * dx + dy * dy).sqrt();
        }
    }
    Arc::new(d)
}

/// Cyclic tour length.
fn tour_length(dna: &[Gene], dist: &[Vec<f64>]) -> f64 {
    let n = dna.len();
    (0..n)
        .map(|k| dist[dna[k].value as usize][dna[(k + 1) % n].value as usize])
        .sum()
}

/// Gap to the optimum in percent. Clamped at zero: a tour that reaches the optimum can
/// land a few ulps below it in floating point, which would print as "-0.00".
fn gap_percent(length: f64, optimum: f64) -> f64 {
    (100.0 * (length - optimum) / optimum).max(0.0)
}

/// Length of the optimal tour of `n` cities on the unit circle.
fn circle_optimum(n: usize) -> f64 {
    n as f64 * 2.0 * (std::f64::consts::PI / n as f64).sin()
}

/// O(1) 2-opt delta for `Reverse(i, j)`: only the two boundary edges change.
///
/// Returns the change in tour length (new minus old). `None` for Swap and Insert, which
/// makes the local search fall back to a full fitness evaluation for those moves.
fn reverse_delta(dist: Dist) -> impl Fn(&[Gene], PermutationMove) -> Option<f64> + Send + Sync {
    move |dna: &[Gene], mv: PermutationMove| match mv {
        PermutationMove::Reverse(i, j) => {
            let n = dna.len();
            if i == 0 && j == n - 1 {
                // Reversing the whole tour gives the same cycle.
                return Some(0.0);
            }
            let a = dna[(i + n - 1) % n].value as usize;
            let b = dna[i].value as usize;
            let c = dna[j].value as usize;
            let d = dna[(j + 1) % n].value as usize;
            Some(dist[a][c] + dist[b][d] - dist[a][b] - dist[c][d])
        }
        _ => None,
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Variant {
    Plain,
    HillClimbing,
    AnnealingDelta,
}

impl Variant {
    fn label(self) -> &'static str {
        match self {
            Variant::Plain => "plain GA",
            Variant::HillClimbing => "memetic HC",
            Variant::AnnealingDelta => "memetic SA + 2-opt delta",
        }
    }
}

/// Builds one GA. Every variant gets the same settings and the same generations;
/// only the local search differs. `calls` counts every full fitness call.
fn build_ga(variant: Variant, dist: &Dist, calls: &Arc<AtomicU64>) -> Ga<UniqueChromosome<i32>> {
    let alphabet: Vec<i32> = (0..dist.len() as i32).collect();
    let d = dist.clone();
    let counter = calls.clone();

    let builder = Ga::<UniqueChromosome<i32>>::new()
        .with_population_size(POPULATION_SIZE)
        .with_max_generations(GENERATIONS)
        .with_problem_solving(ProblemSolving::Minimization)
        .with_selection_method(Selection::Tournament)
        .with_crossover_method(Crossover::Order)
        .with_mutation_method(Mutation::Inversion)
        .with_survivor_method(Survivor::Fitness)
        .with_initialization_fn(move |_n, _| unique_random_initialization(&alphabet))
        .with_fitness_fn(move |dna: &[Gene]| {
            counter.fetch_add(1, Ordering::Relaxed);
            tour_length(dna, &d)
        })
        .with_rng_seed(SEED)
        .with_number_of_couples(POPULATION_SIZE / 2)
        .with_elitism(2);

    let builder = match variant {
        Variant::Plain => builder,
        Variant::HillClimbing => builder
            .with_local_search(LocalSearch::PermutationHillClimbing(
                PermutationHillClimbingConfig::default(),
            ))
            .with_observer(Arc::new(LogObserver)),
        Variant::AnnealingDelta => {
            let sa = SimulatedAnnealing::new(SimulatedAnnealingConfig::default())
                .with_delta(Arc::new(reverse_delta(dist.clone())));
            builder
                .with_local_search_operator(Arc::new(sa))
                .with_observer(Arc::new(LogObserver))
        }
    };
    builder.build().expect("Invalid GA configuration")
}

struct Outcome {
    variant: Variant,
    best_length: f64,
    full_evaluations: u64,
    ls_evaluations: u64,
    delta_evaluations: u64,
    route: Vec<i32>,
}

fn run_variant(variant: Variant, dist: &Dist, optimum: f64) -> Outcome {
    let calls = Arc::new(AtomicU64::new(0));
    let mut ga = build_ga(variant, dist, &calls);
    // The initialization function draws from the global RNG before `run`.
    rng::set_seed(Some(SEED));

    println!("--- {} ---", variant.label());
    let name = variant.label();
    let population = ga
        .run_with_callback(
            Some(
                move |gen: &usize,
                      pop: &Population<UniqueChromosome<i32>>,
                      _stats: &GenerationStats,
                      _cause: &TerminationCause|
                      -> ControlFlow<()> {
                    let best = pop.best_chromosome.fitness;
                    println!(
                        "  [{name}] generation {gen:3}: best tour {best:.4} (gap {:.2} %)",
                        gap_percent(best, optimum)
                    );
                    ControlFlow::Continue(())
                },
            ),
            REPORT_EVERY,
        )
        .expect("GA run failed");
    let best_length = population.best_chromosome.fitness();
    let route: Vec<i32> = population
        .best_chromosome
        .dna()
        .iter()
        .map(|g| g.value)
        .collect();

    let (mut ls_evaluations, mut delta_evaluations) = (0u64, 0u64);
    for ls in ga.stats().iter().filter_map(|s| s.local_search.as_ref()) {
        ls_evaluations += ls.evaluations;
        delta_evaluations += ls.delta_evaluations;
    }

    Outcome {
        variant,
        best_length,
        full_evaluations: calls.load(Ordering::Relaxed),
        ls_evaluations,
        delta_evaluations,
        route,
    }
}

fn main() {
    let _ = env_logger::try_init();

    // Pin rayon to one thread for reproducible seeded runs.
    #[cfg(all(not(target_arch = "wasm32"), feature = "parallel"))]
    pin_rayon_to_one_thread();

    let dist = distance_matrix(&circle_cities(N_CITIES));
    let optimum = circle_optimum(N_CITIES);

    println!("=== TSP on a circle: plain GA vs memetic GA ({N_CITIES} cities) ===");
    println!(
        "Population: {POPULATION_SIZE}, generations: {GENERATIONS}, seed: {SEED}, \
         Selection=Tournament, Crossover=Order, Mutation=Inversion"
    );
    println!("Documented optimum (regular polygon perimeter): {optimum:.4}");
    println!();

    let outcomes: Vec<Outcome> = [
        Variant::Plain,
        Variant::HillClimbing,
        Variant::AnnealingDelta,
    ]
    .iter()
    .map(|&v| run_variant(v, &dist, optimum))
    .collect();

    println!();
    println!(
        "{:<26} {:>10} {:>9} {:>14} {:>14} {:>14}",
        "variant", "best tour", "gap", "full evals", "of which LS", "delta evals"
    );
    for o in &outcomes {
        println!(
            "{:<26} {:>10.4} {:>8.2}% {:>14} {:>14} {:>14}",
            o.variant.label(),
            o.best_length,
            gap_percent(o.best_length, optimum),
            o.full_evaluations,
            o.ls_evaluations,
            o.delta_evaluations
        );
    }
    println!("Optimum: {optimum:.4}");

    let best = outcomes
        .iter()
        .min_by(|a, b| a.best_length.total_cmp(&b.best_length))
        .expect("three outcomes");
    println!();
    println!(
        "Best route ({}, length {:.4}):",
        best.variant.label(),
        best.best_length
    );
    println!("{:?}", best.route);

    let plain = &outcomes[0];
    let memetic_better = outcomes[1..]
        .iter()
        .all(|o| o.best_length < plain.best_length);
    println!();
    if memetic_better {
        println!(
            "At equal generations both memetic variants found shorter tours than the plain GA, \
             but they spent more evaluations to do it: compare the full and delta evaluation \
             columns above. This is not a comparison at equal evaluations."
        );
    } else {
        println!(
            "At equal generations the memetic variants did not both beat the plain GA on this \
             run. They also spend more evaluations; compare the full and delta evaluation \
             columns above."
        );
    }
}
