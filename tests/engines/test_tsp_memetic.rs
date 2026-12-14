//! PLS-06: the memetic GA beats the plain GA on a travelling-salesman instance.
//!
//! The instance is `n` cities on the unit circle, so the optimum is known:
//! `n * 2 * sin(pi / n)`. All TSP code (distances, tour length, the 2-opt delta
//! hook) lives here on purpose; the library has no TSP-specific code.
//!
//! The comparisons never rely on an exact seeded trajectory (other tests race on
//! the process-global RNG seed). Each one retries over 10 seeds and passes on the
//! first seed where the memetic run is strictly better than the plain run.

use genetic_algorithms::chromosomes::UniqueChromosome;
use genetic_algorithms::configuration::ProblemSolving;
use genetic_algorithms::ga::Ga;
use genetic_algorithms::genotypes::UniqueGenotype;
use genetic_algorithms::initializers::unique_random_initialization;
use genetic_algorithms::operations::{
    Crossover, LocalSearch, Mutation, PermutationHillClimbingConfig, PermutationMove, Selection,
    SimulatedAnnealing, SimulatedAnnealingConfig, Survivor,
};
use genetic_algorithms::rng;
use genetic_algorithms::traits::{
    ChromosomeT, ConfigurationT, CrossoverConfig, ElitismConfig, MutationConfig, SelectionConfig,
    StoppingConfig,
};
use rand::Rng;
use std::sync::Arc;

type Gene = UniqueGenotype<i32>;
type Dist = Arc<Vec<Vec<f64>>>;

const CITIES: usize = 30;
const POPULATION_SIZE: usize = 50;
const GENERATIONS: usize = 30;
const ATTEMPTS: u64 = 10;

/// `n` cities on the unit circle, city `k` at angle `2 pi k / n`.
fn circle_cities(n: usize) -> Vec<(f64, f64)> {
    (0..n)
        .map(|k| {
            let a = 2.0 * std::f64::consts::PI * k as f64 / n as f64;
            (a.cos(), a.sin())
        })
        .collect()
}

/// Seeded uniform random cities in the unit square.
fn random_cities(n: usize, seed: u64) -> Vec<(f64, f64)> {
    let mut r = rng::make_rng_stream(Some(seed), 0, 0);
    (0..n)
        .map(|_| (r.random::<f64>(), r.random::<f64>()))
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

/// Length of the optimal tour of `n` cities on the unit circle.
fn circle_optimum(n: usize) -> f64 {
    n as f64 * 2.0 * (std::f64::consts::PI / n as f64).sin()
}

/// O(1) 2-opt delta for `Reverse(i, j)`: only the two boundary edges change.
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

/// Builder shared by every variant: same settings, same generations.
fn base_ga(seed: u64, dist: &Dist) -> Ga<UniqueChromosome<i32>> {
    let n = dist.len();
    let alphabet: Vec<i32> = (0..n as i32).collect();
    let d = dist.clone();
    Ga::<UniqueChromosome<i32>>::new()
        .with_population_size(POPULATION_SIZE)
        .with_max_generations(GENERATIONS)
        .with_problem_solving(ProblemSolving::Minimization)
        .with_selection_method(Selection::Tournament)
        .with_crossover_method(Crossover::Order)
        .with_mutation_method(Mutation::Inversion)
        .with_survivor_method(Survivor::Fitness)
        .with_initialization_fn(move |_n, _| unique_random_initialization(&alphabet))
        .with_fitness_fn(move |dna: &[Gene]| tour_length(dna, &d))
        .with_rng_seed(seed)
        .with_number_of_couples(POPULATION_SIZE / 2)
        .with_elitism(2)
}

fn run_best(mut ga: Ga<UniqueChromosome<i32>>) -> (f64, Ga<UniqueChromosome<i32>>) {
    let best = ga.run().expect("GA run failed").best_chromosome.fitness();
    (best, ga)
}

fn plain_ga(seed: u64, dist: &Dist) -> Ga<UniqueChromosome<i32>> {
    base_ga(seed, dist).build().expect("plain GA config")
}

fn memetic_hc_ga(seed: u64, dist: &Dist) -> Ga<UniqueChromosome<i32>> {
    base_ga(seed, dist)
        .with_local_search(LocalSearch::PermutationHillClimbing(
            PermutationHillClimbingConfig::default(),
        ))
        .build()
        .expect("memetic HC config")
}

fn memetic_sa_ga(seed: u64, dist: &Dist) -> Ga<UniqueChromosome<i32>> {
    let sa = SimulatedAnnealing::new(SimulatedAnnealingConfig::default())
        .with_delta(Arc::new(reverse_delta(dist.clone())));
    base_ga(seed, dist)
        .with_local_search_operator(Arc::new(sa))
        .build()
        .expect("memetic SA config")
}

/// Runs `memetic` against the plain GA for up to `ATTEMPTS` seeds and returns
/// the winning memetic GA, or panics with every observed value.
fn compare<F>(label: &str, memetic: F) -> Ga<UniqueChromosome<i32>>
where
    F: Fn(u64, &Dist) -> Ga<UniqueChromosome<i32>>,
{
    let dist = distance_matrix(&circle_cities(CITIES));
    let opt = circle_optimum(CITIES);
    let mut seen = Vec::new();
    for seed in 1..=ATTEMPTS {
        let (plain, _) = run_best(plain_ga(seed, &dist));
        let (mem, ga) = run_best(memetic(seed, &dist));
        let gap = |x: f64| 100.0 * (x - opt) / opt;
        println!(
            "{label} seed {seed}: plain {plain:.4} (gap {:.1} %), memetic {mem:.4} (gap {:.1} %)",
            gap(plain),
            gap(mem)
        );
        if mem < plain {
            return ga;
        }
        seen.push((seed, plain, mem));
    }
    panic!("{label}: memetic never beat the plain GA in {ATTEMPTS} attempts: {seen:?}");
}

#[test]
fn tsp_memetic_hill_climbing_beats_plain_ga() {
    compare("HC", memetic_hc_ga);
}

#[test]
fn tsp_memetic_simulated_annealing_with_delta_beats_plain_ga() {
    let ga = compare("SA+delta", memetic_sa_ga);
    let deltas: u64 = ga
        .stats()
        .iter()
        .filter_map(|s| s.local_search.as_ref())
        .map(|ls| ls.delta_evaluations as u64)
        .sum();
    assert!(
        deltas > 0,
        "the 2-opt hook should have been used (delta_evaluations summed to {deltas})"
    );
}

#[test]
fn tsp_memetic_reverse_delta_matches_full_evaluation() {
    let n = 12;
    let dist = distance_matrix(&random_cities(n, 7));
    let hook = reverse_delta(dist.clone());
    let mut r = rng::make_rng_stream(Some(11), 0, 0);
    let to_dna = |v: &[i32]| -> Vec<Gene> {
        v.iter()
            .enumerate()
            .map(|(k, &c)| UniqueGenotype::new(k as i32, c))
            .collect()
    };
    for _ in 0..200 {
        // Random tour (Fisher-Yates).
        let mut cities: Vec<i32> = (0..n as i32).collect();
        for k in (1..n).rev() {
            let j = r.random_range(0..=k);
            cities.swap(k, j);
        }
        let i = r.random_range(0..n - 1);
        let j = r.random_range(i + 1..n);
        let before = to_dna(&cities);
        let mut after_c = cities.clone();
        after_c[i..=j].reverse();
        let after = to_dna(&after_c);
        let full = tour_length(&after, &dist) - tour_length(&before, &dist);
        let got = hook(&before, PermutationMove::Reverse(i, j)).expect("Reverse gives Some");
        assert!(
            (got - full).abs() < 1e-9,
            "Reverse({i}, {j}): hook {got} vs full {full}"
        );
    }

    // Whole-tour reversal is the same cycle.
    let cities: Vec<i32> = (0..n as i32).collect();
    let before = to_dna(&cities);
    let mut rev = cities.clone();
    rev.reverse();
    let full = tour_length(&to_dna(&rev), &dist) - tour_length(&before, &dist);
    assert!(full.abs() < 1e-9);
    assert_eq!(hook(&before, PermutationMove::Reverse(0, n - 1)), Some(0.0));

    // Other move kinds are left to full evaluation.
    assert_eq!(hook(&before, PermutationMove::Swap(1, 4)), None);
    assert_eq!(hook(&before, PermutationMove::Insert(1, 4)), None);
}

// ---------------------------------------------------------------------------
// Parameter sweep (D-10). Run on demand:
//   cargo test --release --test test_engines tsp_parameter_sweep -- --ignored --nocapture
// ---------------------------------------------------------------------------

/// Mean best tour length, mean full evaluations and mean delta evaluations
/// (summed over generations) of one configuration over `seeds` runs.
fn sweep_cell<F>(dist: &Dist, seeds: u64, build: F) -> (f64, f64, f64)
where
    F: Fn(u64, &Dist) -> Ga<UniqueChromosome<i32>>,
{
    let (mut len, mut evals, mut deltas) = (0.0, 0.0, 0.0);
    for seed in 1..=seeds {
        let (best, ga) = run_best(build(seed, dist));
        len += best;
        for ls in ga.stats().iter().filter_map(|s| s.local_search.as_ref()) {
            evals += ls.evaluations as f64;
            deltas += ls.delta_evaluations as f64;
        }
    }
    let k = seeds as f64;
    (len / k, evals / k, deltas / k)
}

#[test]
#[ignore = "parameter sweep: run on demand with --ignored --nocapture"]
fn tsp_parameter_sweep() {
    let seeds = 5;
    let instances: Vec<(&str, Dist, Option<f64>)> = vec![
        (
            "circle n=30",
            distance_matrix(&circle_cities(30)),
            Some(circle_optimum(30)),
        ),
        ("random n=50", distance_matrix(&random_cities(50, 7)), None),
    ];
    let gap = |len: f64, opt: Option<f64>| match opt {
        Some(o) => format!("{:6.2} %", 100.0 * (len - o) / o),
        None => "     - ".to_string(),
    };

    for (name, dist, opt) in &instances {
        println!("\n=== {name} ({seeds} seeds, pop {POPULATION_SIZE}, {GENERATIONS} gens) ===");
        println!(
            "{:<44} {:>10} {:>9} {:>11} {:>11}",
            "config", "mean len", "gap", "evals", "delta evals"
        );
        let (l, e, d) = sweep_cell(dist, seeds, plain_ga);
        println!(
            "{:<44} {:>10.4} {:>9} {:>11.0} {:>11.0}",
            "plain GA",
            l,
            gap(l, *opt),
            e,
            d
        );

        for chi0 in [0.3, 0.4, 0.5] {
            for ratio in [0.01, 0.001] {
                let (l, e, d) = sweep_cell(dist, seeds, |seed, dist| {
                    let cfg = SimulatedAnnealingConfig {
                        target_acceptance: chi0,
                        final_temperature_ratio: ratio,
                        ..SimulatedAnnealingConfig::default()
                    };
                    let sa = SimulatedAnnealing::new(cfg)
                        .with_delta(Arc::new(reverse_delta(dist.clone())));
                    base_ga(seed, dist)
                        .with_local_search_operator(Arc::new(sa))
                        .build()
                        .expect("SA sweep config")
                });
                println!(
                    "{:<44} {:>10.4} {:>9} {:>11.0} {:>11.0}",
                    format!("SA chi0={chi0} ratio={ratio}"),
                    l,
                    gap(l, *opt),
                    e,
                    d
                );
            }
        }

        for max_iterations in [500, 1000, 2000] {
            for max_no_improve in [250, 500] {
                let (l, e, d) = sweep_cell(dist, seeds, |seed, dist| {
                    let cfg = PermutationHillClimbingConfig {
                        max_iterations,
                        max_no_improve,
                        ..PermutationHillClimbingConfig::default()
                    };
                    base_ga(seed, dist)
                        .with_local_search(LocalSearch::PermutationHillClimbing(cfg))
                        .build()
                        .expect("HC sweep config")
                });
                println!(
                    "{:<44} {:>10.4} {:>9} {:>11.0} {:>11.0}",
                    format!("HC max_iter={max_iterations} no_improve={max_no_improve}"),
                    l,
                    gap(l, *opt),
                    e,
                    d
                );
            }
        }
    }
}
