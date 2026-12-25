//! Isolation of seeded `Ga` runs inside one process (Phase 93, RNG-05 and RNG-06).
//! The binary also covers `IslandGa`, `Nsga2Ga` and `IslandNsga2Ga` (Phase 94).
//!
//! These tests read and set the legacy global seed and compare draws with the 3.1
//! formula, so they race with each other and with any test that calls `set_seed`.
//! That is why they live in their own test binary and why every test takes the same
//! static lock first (recovering from a poisoned lock, so one failed test does not
//! fail the rest). The concurrency these tests need is created inside a test, under
//! the lock.
//!
//! Coverage by requirement:
//! - RNG-05: `concurrent_runs_isolated`, `worker_caller_isolated`, `nested_run_isolated`,
//!   `no_context_leak_after_run`, `no_context_leak_after_panic`
//! - RNG-06 and D-02: `unseeded_runs_differ`, `legacy_shim_formula`
//! - D-06: `second_run_same_keys`
//! - Phase 94, RNG-03 and RNG-04: `concurrent_engine_runs_isolated`,
//!   `unseeded_engine_runs_differ`, `engine_second_run_same_keys`,
//!   `no_context_leak_after_engine_runs`
//! - Phase 98, DEF-02 and D-19: `specific_observers_do_not_change_seeded_runs`

use genetic_algorithms::chromosomes::Binary as BinaryChromosome;
use genetic_algorithms::chromosomes::Range as RangeChromosome;
use genetic_algorithms::cma::{CmaConfiguration, CmaEngine};
use genetic_algorithms::configuration::{LocalSearchConfiguration, ProblemSolving};
use genetic_algorithms::eda::{EdaConfiguration, EdaEngine, EdaRealEngine};
use genetic_algorithms::ga::Ga;
use genetic_algorithms::genotypes::Binary as BinaryGene;
use genetic_algorithms::genotypes::Range as RangeGene;
use genetic_algorithms::island::configuration::MigrationPolicy;
use genetic_algorithms::island::topology::MigrationTopology;
use genetic_algorithms::observer::{CmaObserver, EdaObserver, PsoObserver};
use genetic_algorithms::operations::{
    Crossover, GaussianParams, LocalSearch, LocalSearchApplicationStrategy, LocalSearchMode,
    Mutation, Selection, Survivor,
};
use genetic_algorithms::population::Population;
use genetic_algorithms::pso::{PsoConfiguration, PsoEngine};
use genetic_algorithms::rng;
use genetic_algorithms::traits::{
    ChromosomeT, ConfigurationT, CrossoverConfig, LinearChromosome, LocalSearchConfig,
    MutationConfig, SelectionConfig, StoppingConfig,
};
use rand::rngs::SmallRng;
use rand::Rng;
use rand::SeedableRng;
#[cfg(feature = "parallel")]
use std::ops::ControlFlow;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Barrier, Mutex};

// The multi-case fixture of the engine tests, for the lexicase loop.
#[allow(dead_code)]
mod structures;
// The fixtures of the island engines, shared with the determinism binary.
#[allow(dead_code)]
mod rng_engines;

static LOCK: Mutex<()> = Mutex::new(());

// ─── Helpers ──────────────────────────────────────────────────────────────────

/// A thread that keeps writing the legacy global seed until the value is dropped.
///
/// It stops in `drop`, so a run that panics beside it does not leave it spinning
/// and overwriting the seed of the tests that follow.
struct SeedHolder {
    stop: Arc<AtomicBool>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl SeedHolder {
    fn start() -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let stop_in = Arc::clone(&stop);
        let thread = std::thread::spawn(move || {
            while !stop_in.load(Ordering::Relaxed) {
                rng::set_seed(Some(5));
            }
        });
        SeedHolder {
            stop,
            thread: Some(thread),
        }
    }
}

impl Drop for SeedHolder {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

const FNV_OFFSET: u64 = 0xcbf29ce484222325;

fn fnv1a(h: u64, x: u64) -> u64 {
    (h ^ x).wrapping_mul(0x100000001b3)
}

/// Runs `f` on a dedicated rayon pool of `n` threads (or directly when the
/// `parallel` feature is off, where every run is sequential anyway).
#[cfg(feature = "parallel")]
fn on_pool<T: Send>(n: usize, f: impl FnOnce() -> T + Send) -> T {
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(n)
        .build()
        .expect("dedicated pool");
    pool.install(f)
}

#[cfg(not(feature = "parallel"))]
fn on_pool<T: Send>(_n: usize, f: impl FnOnce() -> T + Send) -> T {
    f()
}

/// FNV-1a over every chromosome in order (gene bits, then fitness bits), then over
/// the best chromosome the same way.
fn fingerprint<U: LinearChromosome>(
    pop: &Population<U>,
    gene_bits: impl Fn(&U::Gene) -> u64,
) -> u64 {
    let mut h = FNV_OFFSET;
    for c in &pop.chromosomes {
        for g in c.dna() {
            h = fnv1a(h, gene_bits(g));
        }
        h = fnv1a(h, c.fitness().to_bits());
    }
    for g in pop.best_chromosome.dna() {
        h = fnv1a(h, gene_bits(g));
    }
    fnv1a(h, pop.best_chromosome.fitness().to_bits())
}

fn range_bits(g: &RangeGene<f64>) -> u64 {
    g.value().to_bits()
}

fn sphere(dna: &[RangeGene<f64>]) -> f64 {
    dna.iter().map(|g| g.value() * g.value()).sum()
}

fn range_alleles() -> Vec<RangeGene<f64>> {
    vec![RangeGene::new(0, vec![(-5.0_f64, 5.0_f64)], 0.0)]
}

/// Sphere minimisation on eight genes, Tournament selection, Uniform crossover and
/// Gaussian mutation, before `build()` and without a fitness function.
fn range_base(generations: usize) -> Ga<RangeChromosome<f64>> {
    Ga::new()
        .with_population_size(30)
        .with_number_of_couples(15)
        .with_chromosome_length(genetic_algorithms::ChromosomeLength::Fixed(8))
        .with_max_generations(generations)
        .with_problem_solving(ProblemSolving::Minimization)
        .with_selection_method(Selection::Tournament)
        .with_crossover_method(Crossover::Uniform)
        .with_mutation_method(Mutation::Gaussian(GaussianParams { sigma: None }))
        .with_survivor_method(Survivor::Fitness)
        .with_alleles(range_alleles())
        .with_initialization_fn(
            genetic_algorithms::initializers::range_random_initialization::<f64>,
        )
}

fn run_range(ga: Ga<RangeChromosome<f64>>) -> u64 {
    let mut ga = ga.build().expect("GA build should succeed");
    let population = ga.run().expect("GA run should succeed");
    fingerprint(population, range_bits)
}

/// Run A: Tournament, Uniform, Gaussian.
fn run_a(seed: u64) -> u64 {
    run_range(range_base(12).with_fitness_fn(sphere).with_rng_seed(seed))
}

/// Run B: hill climbing local search with the Probabilistic strategy.
fn run_b(seed: u64) -> u64 {
    run_range(
        range_base(10)
            .with_fitness_fn(sphere)
            .with_local_search(LocalSearch::HillClimbing)
            .with_local_search_configuration(LocalSearchConfiguration {
                application_strategy: LocalSearchApplicationStrategy::Probabilistic {
                    probability: 0.5,
                },
                mode: LocalSearchMode::Lamarckian,
                ..Default::default()
            })
            .with_rng_seed(seed),
    )
}

/// Run C: the lexicase loop.
fn run_c(seed: u64) -> u64 {
    use structures::{Gene, MultiCaseChromosome};
    let alleles: Vec<Gene> = (1..=8).map(|id| Gene { id }).collect();
    let mut ga = Ga::<MultiCaseChromosome>::new()
        .with_rng_seed(seed)
        .with_selection_method(Selection::Lexicase)
        .with_number_of_couples(10)
        .with_population_size(20)
        .with_chromosome_length(genetic_algorithms::ChromosomeLength::Fixed(4))
        .with_alleles(alleles)
        .with_max_generations(12)
        .with_fitness_fn(|_dna: &[Gene]| 0.0)
        .with_initialization_fn(
            genetic_algorithms::initializers::generic_random_initialization::<MultiCaseChromosome>,
        )
        .build()
        .expect("GA build should succeed");
    let population = ga.run_lexicase().expect("run_lexicase should succeed");
    fingerprint(population, |g| g.id as u64)
}

/// Run E: crossover never fires, so the offspring work of every generation is empty.
fn run_e(seed: u64) -> u64 {
    run_range(
        range_base(12)
            .with_fitness_fn(sphere)
            .with_crossover_probability_max(0.0)
            .with_rng_seed(seed),
    )
}

/// Run U: no seed.
fn run_u() -> u64 {
    run_range(range_base(12).with_fitness_fn(sphere))
}

// ─── RNG-05: concurrent runs ──────────────────────────────────────────────────

#[derive(Clone, Copy)]
enum Job {
    A,
    B,
    C,
    E,
    U,
    Noise,
}

#[test]
fn concurrent_runs_isolated() {
    let _lock = LOCK.lock().unwrap_or_else(|e| e.into_inner());

    // Alone-results first, one run at a time.
    let (a_alone, b_alone, c_alone, e_alone) = (run_a(11), run_b(12), run_c(13), run_e(14));

    let mut order = [Job::A, Job::B, Job::C, Job::E, Job::U, Job::Noise];
    for repetition in 0..10 {
        order.rotate_left(1);
        let barrier = Arc::new(Barrier::new(order.len()));
        let stop = Arc::new(AtomicBool::new(false));
        let mut handles = Vec::new();
        let mut noise = None;
        for job in order {
            let barrier = Arc::clone(&barrier);
            let stop = Arc::clone(&stop);
            let handle = std::thread::spawn(move || {
                barrier.wait();
                match job {
                    Job::A => Some((job_id(job), run_a(11))),
                    Job::B => Some((job_id(job), run_b(12))),
                    Job::C => Some((job_id(job), run_c(13))),
                    Job::E => Some((job_id(job), run_e(14))),
                    Job::U => Some((job_id(job), run_u())),
                    Job::Noise => {
                        while !stop.load(Ordering::Relaxed) {
                            rng::set_seed(Some(99));
                            let _ = rng::make_rng().random::<u64>();
                        }
                        None
                    }
                }
            });
            if matches!(job, Job::Noise) {
                noise = Some(handle);
            } else {
                handles.push(handle);
            }
        }
        let mut results = Vec::new();
        for h in handles {
            results.push(h.join().expect("run thread must not panic").unwrap());
        }
        stop.store(true, Ordering::Relaxed);
        noise.unwrap().join().expect("noise thread");

        for (id, got) in results {
            match id {
                0 => assert_eq!(got, a_alone, "run A, repetition {repetition}"),
                1 => assert_eq!(got, b_alone, "run B, repetition {repetition}"),
                2 => assert_eq!(got, c_alone, "run C, repetition {repetition}"),
                3 => assert_eq!(got, e_alone, "run E, repetition {repetition}"),
                _ => {} // the unseeded run only has to return Ok
            }
        }
    }
    rng::set_seed(None);
}

fn job_id(job: Job) -> u8 {
    match job {
        Job::A => 0,
        Job::B => 1,
        Job::C => 2,
        Job::E => 3,
        Job::U => 4,
        Job::Noise => 5,
    }
}

#[cfg(feature = "parallel")]
#[test]
fn worker_caller_isolated() {
    use rayon::prelude::*;
    let _lock = LOCK.lock().unwrap_or_else(|e| e.into_inner());

    let alone = on_pool(4, || run_a(11));
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(4)
        .build()
        .expect("dedicated pool");
    for repetition in 0..5 {
        let (got, _) = pool.install(|| {
            rayon::join(
                || run_a(11),
                || {
                    (0..2000).into_par_iter().for_each(|_| {
                        let _ = rng::make_rng().random::<u64>();
                    })
                },
            )
        });
        assert_eq!(
            got, alone,
            "run A beside foreign jobs, repetition {repetition}"
        );
    }
    rng::set_seed(None);
}

// ─── RNG-05: a run started inside another run ────────────────────────────────

/// The inner run: a seeded sphere run, returns the best fitness.
fn inner_run(seed: u64) -> f64 {
    let mut ga = range_base(3)
        .with_population_size(8)
        .with_number_of_couples(4)
        .with_fitness_fn(sphere)
        .with_rng_seed(seed)
        .build()
        .expect("inner build");
    let pop = ga.run().expect("inner run");
    pop.best_chromosome.fitness()
}

/// The outer run: population 12, 4 generations, whose fitness function runs an inner
/// run. Returns the outer fingerprint and the (seed, inner best) pairs it saw.
fn outer_run() -> (u64, Vec<(u64, u64)>) {
    let seen: Arc<Mutex<Vec<(u64, u64)>>> = Arc::new(Mutex::new(Vec::new()));
    let seen_in = Arc::clone(&seen);
    let ga = range_base(4)
        .with_population_size(12)
        .with_number_of_couples(6)
        .with_fitness_fn(move |dna: &[RangeGene<f64>]| {
            let seed = dna[0].value().to_bits();
            let inner = inner_run(seed);
            seen_in.lock().unwrap().push((seed, inner.to_bits()));
            inner + sphere(dna)
        })
        .with_rng_seed(5);
    let fp = run_range(ga);
    let pairs = seen.lock().unwrap().clone();
    (fp, pairs)
}

#[test]
fn nested_run_isolated() {
    let _lock = LOCK.lock().unwrap_or_else(|e| e.into_inner());

    let (fp1, pairs1) = on_pool(1, outer_run);
    let (fp4, pairs4) = on_pool(4, outer_run);
    assert_eq!(fp1, fp4, "outer run: pool of 1 against pool of 4");
    assert!(!pairs1.is_empty() && !pairs4.is_empty());

    // The inner run equals its alone-result for the sampled chromosomes.
    for (seed, inner_bits) in pairs1.iter().chain(pairs4.iter()).take(6) {
        let alone = inner_run(*seed);
        assert_eq!(
            *inner_bits,
            alone.to_bits(),
            "inner run for seed {seed} against its alone-result"
        );
    }
    rng::set_seed(None);
}

// ─── RNG-05, D-03: nothing leaks out of a run ────────────────────────────────

/// Draw `k` of the legacy stream for `seed`, written out literally.
#[cfg(feature = "parallel")]
fn legacy_draw(seed: u64, k: u64) -> u64 {
    SmallRng::seed_from_u64(seed.wrapping_add(k).wrapping_mul(6_364_136_223_846_793_005))
        .random::<u64>()
}

/// After the run (or the panic): the caller's next `make_rng()` is legacy draw 0 and
/// the four workers of the pool give legacy draws 1 to 4.
#[cfg(feature = "parallel")]
fn assert_on_legacy_path(pool: &rayon::ThreadPool, seed: u64) {
    let caller = pool.install(|| rng::make_rng().random::<u64>());
    assert_eq!(caller, legacy_draw(seed, 0), "caller after the run");
    let mut workers = pool.broadcast(|_| rng::make_rng().random::<u64>());
    workers.sort_unstable();
    let mut expected: Vec<u64> = (1..=4).map(|k| legacy_draw(seed, k)).collect();
    expected.sort_unstable();
    assert_eq!(workers, expected, "workers after the run");
}

#[cfg(feature = "parallel")]
#[test]
fn no_context_leak_after_run() {
    let _lock = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(4)
        .build()
        .expect("dedicated pool");
    pool.install(|| run_a(42));
    assert_on_legacy_path(&pool, 42);
    rng::set_seed(None);
}

#[cfg(feature = "parallel")]
#[test]
fn no_context_leak_after_panic() {
    let _lock = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(4)
        .build()
        .expect("dedicated pool");
    let armed = Arc::new(AtomicBool::new(false));
    let armed_in_fitness = Arc::clone(&armed);
    let armed_in_callback = Arc::clone(&armed);
    let outcome = pool.install(|| {
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut ga = range_base(8)
                .with_fitness_fn(move |dna: &[RangeGene<f64>]| {
                    if armed_in_fitness.load(Ordering::SeqCst) {
                        panic!("fitness panics after generation 2");
                    }
                    sphere(dna)
                })
                .with_rng_seed(42)
                .build()
                .expect("GA build should succeed");
            let _ = ga.run_with_callback(
                Some(move |gen: &usize, _: &_, _: &_, _: &_| {
                    if *gen == 2 {
                        armed_in_callback.store(true, Ordering::SeqCst);
                    }
                    ControlFlow::Continue(())
                }),
                1,
            );
        }))
    });
    assert!(outcome.is_err(), "the run must have panicked");
    assert_on_legacy_path(&pool, 42);
    rng::set_seed(None);
}

// ─── RNG-06, D-02: unseeded runs ──────────────────────────────────────────────

#[test]
fn unseeded_runs_differ() {
    let _lock = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    assert_ne!(run_u(), run_u(), "two unseeded runs");

    let holder = SeedHolder::start();
    let (x, y) = (run_u(), run_u());
    drop(holder);
    assert_ne!(x, y, "two unseeded runs beside a global seed");
    rng::set_seed(None);
}

// ─── D-06: a second run starts its streams from the same keys ────────────────

#[test]
fn second_run_same_keys() {
    let _lock = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let make = || {
        range_base(6)
            .with_fitness_fn(sphere)
            .with_survivor_method(Survivor::Fitness)
            .with_rng_seed(21)
    };

    let mut engine = make().build().expect("GA build should succeed");
    let first = engine.run().expect("first run").chromosomes.clone();
    let second = fingerprint(engine.run().expect("second run"), range_bits);

    let mut fresh = make()
        .with_population(Population::new(first))
        .build()
        .expect("GA build should succeed");
    let expected = fingerprint(fresh.run().expect("fresh run"), range_bits);
    assert_eq!(
        second, expected,
        "second run against a fresh engine on the first run's population"
    );

    // Two new engines from scratch give the same result both times.
    let one = run_range(make());
    let two = run_range(make());
    assert_eq!(one, two, "fresh engines from the same seed");
    rng::set_seed(None);
}

// ─── RNG-06: the public shim keeps its 3.1 formula ───────────────────────────

#[test]
fn legacy_shim_formula() {
    let _lock = LOCK.lock().unwrap_or_else(|e| e.into_inner());

    rng::set_seed(Some(9));
    let d0 = rng::make_rng().random::<u64>();
    let d1 = rng::make_rng().random::<u64>();
    let want0 =
        SmallRng::seed_from_u64(9u64.wrapping_add(0).wrapping_mul(6_364_136_223_846_793_005))
            .random::<u64>();
    let want1 =
        SmallRng::seed_from_u64(9u64.wrapping_add(1).wrapping_mul(6_364_136_223_846_793_005))
            .random::<u64>();
    assert_eq!(d0, want0, "draw 0");
    assert_eq!(d1, want1, "draw 1");

    rng::set_seed(None);
    let e0 = rng::make_rng().random::<u64>();
    let e1 = rng::make_rng().random::<u64>();
    assert_ne!(e0, e1, "entropy draws differ");
}

/// Seeds of 2^63 and above are real seeds: they must not fall back to entropy.
#[test]
fn legacy_shim_accepts_seeds_above_i64_max() {
    let _lock = LOCK.lock().unwrap_or_else(|e| e.into_inner());

    for seed in [1u64 << 63, u64::MAX] {
        rng::set_seed(Some(seed));
        let d0 = rng::make_rng().random::<u64>();
        let d1 = rng::make_rng().random::<u64>();
        let want0 =
            SmallRng::seed_from_u64(seed.wrapping_mul(6_364_136_223_846_793_005)).random::<u64>();
        let want1 =
            SmallRng::seed_from_u64(seed.wrapping_add(1).wrapping_mul(6_364_136_223_846_793_005))
                .random::<u64>();
        assert_eq!(d0, want0, "seed {seed}, draw 0");
        assert_eq!(d1, want1, "seed {seed}, draw 1");
    }

    rng::set_seed(None);
}

// ─── Phase 94: the island and NSGA-II engines ────────────────────────────────

fn island_engine_value(
    seed: Option<u64>,
) -> genetic_algorithms::island::IslandGa<RangeChromosome<f64>> {
    rng_engines::island_engine(
        rng_engines::island_setup(MigrationPolicy::BestReplaceWorst, MigrationTopology::Ring),
        vec![rng_engines::island_ga_config(seed)],
    )
}

fn island_run(seed: Option<u64>) -> u64 {
    rng_engines::run_island(island_engine_value(seed))
}

fn nsga2_run(seed: Option<u64>) -> u64 {
    rng_engines::run_nsga2(rng_engines::nsga2_engine(24, seed))
}

fn island_nsga2_run(seed: Option<u64>) -> u64 {
    rng_engines::run_island_nsga2(rng_engines::island_nsga2_engine(seed))
}

type EngineRun = fn(Option<u64>) -> u64;

/// One run of each engine, with its name and its seed.
const ENGINE_RUNS: [(&str, EngineRun, u64); 3] = [
    ("IslandGa", island_run, 31),
    ("Nsga2Ga", nsga2_run, 32),
    ("IslandNsga2Ga", island_nsga2_run, 33),
];

/// Foreign draws that also reset the global seed. Finite, so a run thread that picks
/// one of these jobs up while it waits always gets back to its own work.
fn noise() {
    let draw = |_| {
        rng::set_seed(Some(99));
        let _ = rng::make_rng().random::<u64>();
    };
    #[cfg(feature = "parallel")]
    {
        use rayon::prelude::*;
        (0..64).into_par_iter().for_each(draw);
    }
    #[cfg(not(feature = "parallel"))]
    (0..64).for_each(draw);
}

#[test]
fn concurrent_engine_runs_isolated() {
    let _lock = LOCK.lock().unwrap_or_else(|e| e.into_inner());

    // Alone-results first, one run at a time.
    let alone: Vec<u64> = ENGINE_RUNS
        .iter()
        .map(|&(_, run, seed)| on_pool(4, || run(Some(seed))))
        .collect();

    #[cfg(feature = "parallel")]
    let pool = Arc::new(
        rayon::ThreadPoolBuilder::new()
            .num_threads(4)
            .build()
            .expect("shared pool"),
    );

    // Jobs 0 to 2 are the engines of `ENGINE_RUNS`; job 3 is the noise.
    let mut order = [0usize, 1, 2, 3];
    for repetition in 0..10 {
        order.rotate_left(1);
        let barrier = Arc::new(Barrier::new(order.len()));
        let running = Arc::new(AtomicUsize::new(ENGINE_RUNS.len()));
        let mut handles = Vec::new();
        for job in order {
            let barrier = Arc::clone(&barrier);
            let running = Arc::clone(&running);
            #[cfg(feature = "parallel")]
            let pool = Arc::clone(&pool);
            let handle = std::thread::spawn(move || {
                barrier.wait();
                let work = || match ENGINE_RUNS.get(job) {
                    Some(&(_, run, seed)) => Some(run(Some(seed))),
                    None => {
                        noise();
                        None
                    }
                };
                let on_shared = || {
                    #[cfg(feature = "parallel")]
                    return pool.install(work);
                    #[cfg(not(feature = "parallel"))]
                    return work();
                };
                if job < ENGINE_RUNS.len() {
                    // Counted down also on a panic, so the noise job always ends.
                    let _done = CountDown(&running);
                    on_shared()
                } else {
                    while running.load(Ordering::SeqCst) > 0 {
                        let _ = on_shared();
                    }
                    None
                }
            });
            handles.push((job, handle));
        }
        for (job, handle) in handles {
            let got = handle.join().expect("job thread must not panic");
            if let Some(got) = got {
                assert_eq!(
                    got, alone[job],
                    "{}, repetition {repetition}",
                    ENGINE_RUNS[job].0
                );
            }
        }
    }
    rng::set_seed(None);
}

/// Decrements the counter when dropped.
struct CountDown<'a>(&'a AtomicUsize);

impl Drop for CountDown<'_> {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}

#[test]
fn unseeded_engine_runs_differ() {
    let _lock = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    for (name, run, _) in ENGINE_RUNS {
        assert_ne!(run(None), run(None), "{name}: two unseeded runs");

        let holder = SeedHolder::start();
        let (x, y) = (run(None), run(None));
        drop(holder);
        assert_ne!(x, y, "{name}: two unseeded runs beside a global seed");
    }
    rng::set_seed(None);
}

#[test]
fn engine_second_run_same_keys() {
    let _lock = LOCK.lock().unwrap_or_else(|e| e.into_inner());

    let mut island = island_engine_value(Some(31))
        .build()
        .expect("IslandGa build should succeed");
    let mut island_print = || {
        let best = island.run().expect("IslandGa run should succeed");
        rng_engines::island_fingerprint(&island, &best)
    };
    assert_eq!(island_print(), island_print(), "IslandGa");

    let mut nsga2 = rng_engines::nsga2_engine(24, Some(32));
    let mut nsga2_print = || {
        let front = nsga2.run().expect("Nsga2Ga run should succeed");
        rng_engines::front_fingerprint(
            front
                .individuals
                .iter()
                .map(|i| (i.objectives.as_slice(), &i.chromosome)),
        )
    };
    assert_eq!(nsga2_print(), nsga2_print(), "Nsga2Ga");

    let mut island_nsga2 = rng_engines::island_nsga2_engine(Some(33));
    let mut island_nsga2_print = || {
        island_nsga2
            .run()
            .expect("IslandNsga2Ga run should succeed");
        rng_engines::island_nsga2_fingerprint(&island_nsga2)
    };
    assert_eq!(island_nsga2_print(), island_nsga2_print(), "IslandNsga2Ga");
    rng::set_seed(None);
}

#[cfg(feature = "parallel")]
#[test]
fn no_context_leak_after_engine_runs() {
    let _lock = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(4)
        .build()
        .expect("dedicated pool");
    for (_, run, seed) in ENGINE_RUNS {
        pool.install(|| run(Some(seed)));
        assert_on_legacy_path(&pool, seed);
    }
    rng::set_seed(None);
}

// Rayon inside fitness lets a waiting worker run another island's job inside the
// current item. The observer's draw must still not come from that island's stream.
#[cfg(feature = "parallel")]
#[test]
fn island_observer_draws_do_not_leak_between_islands() {
    use genetic_algorithms::initializers::range_random_initialization;
    use genetic_algorithms::island::configuration::IslandConfiguration;
    use genetic_algorithms::island::IslandGa;
    use genetic_algorithms::stats::GenerationStats;
    use genetic_algorithms::IslandGaObserver;
    use rayon::prelude::*;

    struct Draws;
    impl IslandGaObserver<RangeChromosome<f64>> for Draws {
        fn on_island_generation_end(&self, _: usize, _: usize, _: &GenerationStats) {
            let _: u64 = rng::make_rng().random();
        }
    }

    let _lock = LOCK.lock().unwrap_or_else(|e| e.into_inner());

    let run = || {
        let cfg = genetic_algorithms::configuration::GaConfiguration::new()
            .with_population_size(20)
            .with_chromosome_length(genetic_algorithms::ChromosomeLength::Fixed(8))
            .with_number_of_couples(10)
            .with_max_generations(20)
            .with_selection_method(Selection::Tournament)
            .with_crossover_method(Crossover::Uniform)
            .with_mutation_method(Mutation::Gaussian(GaussianParams { sigma: None }))
            .with_survivor_method(Survivor::Fitness)
            .with_problem_solving(ProblemSolving::Minimization)
            .with_rng_seed(42);
        let islands = IslandConfiguration::new()
            .with_num_islands(8)
            .with_migration_interval(3)
            .with_migration_count(2);
        let mut ga = IslandGa::<RangeChromosome<f64>>::new(islands, cfg)
            .with_alleles(range_alleles())
            .with_initialization_fn(range_random_initialization::<f64>)
            .with_fitness_fn(|d: &[RangeGene<f64>]| {
                let s: f64 = (0..64usize)
                    .into_par_iter()
                    .with_max_len(1)
                    .map(|i| {
                        let mut x = d[i % d.len()].value();
                        for _ in 0..(200 * (i + 1)) {
                            x = std::hint::black_box(x * 1.000_000_1);
                        }
                        x * x / 8.0
                    })
                    .collect::<Vec<_>>()
                    .iter()
                    .sum();
                s + 1e-3 * rng::make_rng().random::<f64>()
            })
            .with_observer(Arc::new(Draws));
        ga.run().expect("island run");
        ga.islands
            .iter()
            .flat_map(|i| &i.chromosomes)
            .fold(FNV_OFFSET, |h, c| fnv1a(h, c.fitness().to_bits()))
    };

    let first = on_pool(4, run);
    for _ in 0..19 {
        assert_eq!(on_pool(4, run), first, "seeded IslandGa run changed");
    }
}

// ─── Phase 98, DEF-02: specific observers and seeded results ─────────────────

/// Counts every hook of the specific observers, so a test can tell that the
/// observer was in fact called.
#[derive(Default)]
struct Hits(AtomicUsize);

impl Hits {
    fn count(&self) -> usize {
        self.0.load(Ordering::SeqCst)
    }
}

impl CmaObserver<RangeChromosome<f64>> for Hits {
    fn on_sigma_updated(&self, _: usize, _: f64) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
    fn on_covariance_updated(&self, _: usize, _: f64) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
    fn on_eigendecomposition_complete(&self, _: usize, _: f64) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

impl PsoObserver<RangeChromosome<f64>> for Hits {
    fn on_velocity_updated(&self, _: usize, _: usize) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
    fn on_personal_best_updated(&self, _: usize, _: usize, _: f64) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
    fn on_global_best_updated(&self, _: usize, _: f64) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

impl EdaObserver<RangeChromosome<f64>> for Hits {
    fn on_model_updated(&self, _: usize, _: usize) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
    fn on_offspring_sampled(&self, _: usize, _: usize) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

impl EdaObserver<BinaryChromosome> for Hits {
    fn on_model_updated(&self, _: usize, _: usize) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
    fn on_offspring_sampled(&self, _: usize, _: usize) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

/// A fixed starting population that draws nothing from the random generator.
fn fixed_range_pop(n: usize, dim: usize) -> Vec<RangeChromosome<f64>> {
    (0..n)
        .map(|i| {
            let dna: Vec<RangeGene<f64>> = (0..dim)
                .map(|j| {
                    let v = ((i * 7 + j * 3) % 11) as f64 / 11.0 - 0.5;
                    RangeGene::new(j as i32, vec![(-1.0, 1.0)], v)
                })
                .collect();
            let mut c = <RangeChromosome<f64> as Default>::default();
            c.set_dna(std::borrow::Cow::Owned(dna));
            c
        })
        .collect()
}

/// The bits of the best chromosome: its genes, then its fitness.
fn best_bits<U: LinearChromosome>(best: &U, gene_bits: impl Fn(&U::Gene) -> u64) -> Vec<u64> {
    let mut bits: Vec<u64> = best.dna().iter().map(gene_bits).collect();
    bits.push(best.fitness().to_bits());
    bits
}

fn cma_best(observer: Option<Arc<Hits>>) -> Vec<u64> {
    rng::set_seed(Some(42));
    let config = CmaConfiguration::default_for_dim(3).with_max_generations(30);
    let mut engine = CmaEngine::new(config, |n| fixed_range_pop(n, 3), sphere);
    if let Some(obs) = observer {
        engine = engine.with_cma_observer(obs);
    }
    let result = engine.run().expect("cma run");
    best_bits(&result.best, range_bits)
}

fn pso_best(observer: Option<Arc<Hits>>) -> Vec<u64> {
    rng::set_seed(Some(42));
    let config = PsoConfiguration::default()
        .with_max_generations(30)
        .with_population_size(10)
        .with_problem_solving(ProblemSolving::Minimization);
    let mut engine = PsoEngine::new(config, |n| fixed_range_pop(n, 3), sphere);
    if let Some(obs) = observer {
        engine = engine.with_pso_observer(obs);
    }
    let result = engine.run().expect("pso run");
    best_bits(&result.best, range_bits)
}

/// A fixed binary starting population that draws nothing from the random generator.
fn fixed_binary_pop(n: usize, len: usize) -> Vec<BinaryChromosome> {
    (0..n)
        .map(|i| {
            let dna: Vec<BinaryGene> = (0..len)
                .map(|j| {
                    let on = (i * 5 + j * 3) % 7 < 3;
                    BinaryGene {
                        id: i32::from(on),
                        value: on,
                    }
                })
                .collect();
            let mut c = BinaryChromosome::default();
            c.set_dna(std::borrow::Cow::Owned(dna));
            c
        })
        .collect()
}

fn eda_config() -> EdaConfiguration {
    EdaConfiguration::default()
        .with_population_size(20)
        .with_max_generations(15)
        .with_problem_solving(ProblemSolving::Minimization)
}

fn eda_best(observer: Option<Arc<Hits>>) -> Vec<u64> {
    rng::set_seed(Some(42));
    let ones = |dna: &[BinaryGene]| dna.iter().filter(|g| g.id == 1).count() as f64;
    let mut engine = EdaEngine::new(eda_config(), |n| fixed_binary_pop(n, 16), ones);
    if let Some(obs) = observer {
        engine = engine.with_eda_observer(obs);
    }
    let result = engine.run().expect("eda run");
    best_bits(&result.best, |g| g.id as u64)
}

fn eda_real_best(observer: Option<Arc<Hits>>) -> Vec<u64> {
    rng::set_seed(Some(42));
    let mut engine = EdaRealEngine::new(eda_config(), |n| fixed_range_pop(n, 3), sphere);
    if let Some(obs) = observer {
        engine = engine.with_eda_observer(obs);
    }
    let result = engine.run().expect("eda real run");
    best_bits(&result.best, range_bits)
}

/// D-19: observing never changes a seeded result. Each engine runs twice under
/// the same global seed, once without and once with its specific observer; the
/// best chromosome must agree bit for bit.
#[test]
fn specific_observers_do_not_change_seeded_runs() {
    let _lock = LOCK.lock().unwrap_or_else(|e| e.into_inner());

    let hits = Arc::new(Hits::default());
    let plain = cma_best(None);
    let observed = cma_best(Some(Arc::clone(&hits)));
    assert_eq!(plain, observed, "CmaEngine result changed by its observer");
    assert!(hits.count() > 0, "the CMA observer was not called");

    let hits = Arc::new(Hits::default());
    let plain = pso_best(None);
    let observed = pso_best(Some(Arc::clone(&hits)));
    assert_eq!(plain, observed, "PsoEngine result changed by its observer");
    assert!(hits.count() > 0, "the PSO observer was not called");

    let hits = Arc::new(Hits::default());
    let plain = eda_best(None);
    let observed = eda_best(Some(Arc::clone(&hits)));
    assert_eq!(plain, observed, "EdaEngine result changed by its observer");
    assert!(hits.count() > 0, "the EDA observer was not called");

    let hits = Arc::new(Hits::default());
    let plain = eda_real_best(None);
    let observed = eda_real_best(Some(Arc::clone(&hits)));
    assert_eq!(
        plain, observed,
        "EdaRealEngine result changed by its observer"
    );
    assert!(hits.count() > 0, "the EDA observer was not called");

    rng::set_seed(None);
}
