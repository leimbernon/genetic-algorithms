//! Divan benchmark: plain GA vs memetic GA on a travelling-salesman instance.
//!
//! Compares three variants at equal generations:
//!
//! - `plain_ga`: no local search,
//! - `memetic_hill_climbing`: `LocalSearch::PermutationHillClimbing` (enum variant),
//! - `memetic_simulated_annealing_delta`: `SimulatedAnnealing` with an O(1) 2-opt
//!   `Reverse` delta hook.
//!
//! Two instances: 30 cities on the unit circle and 50 seeded random cities in the
//! unit square. The TSP code (distances, tour length, 2-opt delta) lives in this
//! benchmark on purpose: the library is problem-agnostic and has no TSP code.

use genetic_algorithms::chromosomes::UniqueChromosome;
use genetic_algorithms::configuration::ProblemSolving;
use genetic_algorithms::ga::Ga;
use genetic_algorithms::genotypes::UniqueGenotype;
use genetic_algorithms::initializers::unique_random_initialization;
use genetic_algorithms::operations::{
    Crossover, LocalSearch, Mutation, PermutationHillClimbingConfig, PermutationMove, Selection,
    SimulatedAnnealing, SimulatedAnnealingConfig, Survivor,
};
use genetic_algorithms::traits::{
    ChromosomeT, ConfigurationT, CrossoverConfig, ElitismConfig, MutationConfig, SelectionConfig,
    StoppingConfig,
};
use rand::rngs::SmallRng;
use rand::{Rng, SeedableRng};
use std::sync::Arc;

const POPULATION_SIZE: usize = 50;
const MAX_GENERATIONS: usize = 30;
const SEED: u64 = 42;

type Gene = UniqueGenotype<i32>;
type Dist = Arc<Vec<Vec<f64>>>;
type TspGa = Ga<UniqueChromosome<i32>>;

/// `n` cities on the unit circle.
fn circle_cities(n: usize) -> Vec<(f64, f64)> {
    (0..n)
        .map(|k| {
            let a = 2.0 * std::f64::consts::PI * k as f64 / n as f64;
            (a.cos(), a.sin())
        })
        .collect()
}

/// `n` cities uniform in the unit square, from a fixed seed.
fn random_cities(n: usize, seed: u64) -> Vec<(f64, f64)> {
    let mut rng = SmallRng::seed_from_u64(seed);
    (0..n)
        .map(|_| (rng.random::<f64>(), rng.random::<f64>()))
        .collect()
}

fn distance_matrix(cities: &[(f64, f64)]) -> Dist {
    let n = cities.len();
    let mut d = vec![vec![0.0; n]; n];
    for i in 0..n {
        for j in 0..n {
            let dx = cities[i].0 - cities[j].0;
            let dy = cities[i].1 - cities[j].1;
            d[i][j] = (dx * dx + dy * dy).sqrt();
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

/// O(1) 2-opt delta: only the two boundary edges of a `Reverse(i, j)` change.
fn reverse_delta(dist: Dist) -> impl Fn(&[Gene], PermutationMove) -> Option<f64> + Send + Sync {
    move |dna: &[Gene], mv: PermutationMove| match mv {
        PermutationMove::Reverse(i, j) => {
            let n = dna.len();
            if i == 0 && j == n - 1 {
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

fn base_ga(dist: &Dist) -> TspGa {
    let n = dist.len();
    let alphabet: Vec<i32> = (0..n as i32).collect();
    let d = dist.clone();
    Ga::<UniqueChromosome<i32>>::new()
        .with_population_size(POPULATION_SIZE)
        .with_max_generations(MAX_GENERATIONS)
        .with_problem_solving(ProblemSolving::Minimization)
        .with_selection_method(Selection::Tournament)
        .with_crossover_method(Crossover::Order)
        .with_mutation_method(Mutation::Inversion)
        .with_survivor_method(Survivor::Fitness)
        .with_initialization_fn(move |_n, _| unique_random_initialization(&alphabet))
        .with_fitness_fn(move |dna: &[Gene]| tour_length(dna, &d))
        .with_rng_seed(SEED)
        .with_number_of_couples(POPULATION_SIZE / 2)
        .with_elitism(2)
}

fn plain(dist: &Dist) -> TspGa {
    base_ga(dist).build().expect("plain GA config")
}

fn memetic_hc(dist: &Dist) -> TspGa {
    base_ga(dist)
        .with_local_search(LocalSearch::PermutationHillClimbing(
            PermutationHillClimbingConfig::default(),
        ))
        .build()
        .expect("memetic HC config")
}

fn memetic_sa_delta(dist: &Dist) -> TspGa {
    let sa = SimulatedAnnealing::new(SimulatedAnnealingConfig::default())
        .with_delta(Arc::new(reverse_delta(dist.clone())));
    base_ga(dist)
        .with_local_search_operator(Arc::new(sa))
        .build()
        .expect("memetic SA config")
}

fn circle_30() -> Dist {
    distance_matrix(&circle_cities(30))
}

fn random_50() -> Dist {
    distance_matrix(&random_cities(50, 7))
}

fn run(mut ga: TspGa) -> f64 {
    ga.run().expect("GA run failed").best_chromosome.fitness()
}

mod plain_ga {
    use super::*;

    #[divan::bench(sample_count = 10)]
    fn circle_30(bencher: divan::Bencher) {
        let dist = super::circle_30();
        bencher.with_inputs(|| plain(&dist)).bench_local_values(run);
    }

    #[divan::bench(sample_count = 10)]
    fn random_50(bencher: divan::Bencher) {
        let dist = super::random_50();
        bencher.with_inputs(|| plain(&dist)).bench_local_values(run);
    }
}

mod memetic_hill_climbing {
    use super::*;

    #[divan::bench(sample_count = 10)]
    fn circle_30(bencher: divan::Bencher) {
        let dist = super::circle_30();
        bencher
            .with_inputs(|| memetic_hc(&dist))
            .bench_local_values(run);
    }

    #[divan::bench(sample_count = 10)]
    fn random_50(bencher: divan::Bencher) {
        let dist = super::random_50();
        bencher
            .with_inputs(|| memetic_hc(&dist))
            .bench_local_values(run);
    }
}

mod memetic_simulated_annealing_delta {
    use super::*;

    #[divan::bench(sample_count = 10)]
    fn circle_30(bencher: divan::Bencher) {
        let dist = super::circle_30();
        bencher
            .with_inputs(|| memetic_sa_delta(&dist))
            .bench_local_values(run);
    }

    #[divan::bench(sample_count = 10)]
    fn random_50(bencher: divan::Bencher) {
        let dist = super::random_50();
        bencher
            .with_inputs(|| memetic_sa_delta(&dist))
            .bench_local_values(run);
    }
}

fn main() {
    divan::main();
}
