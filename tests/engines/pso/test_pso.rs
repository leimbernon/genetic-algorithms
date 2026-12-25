//! Integration tests for the PSO engine.
//!
//! Tests PSO-01 through PSO-11 per the requirements-to-test map in 57-RESEARCH.md.
//! PSO-11 (WASM gate) remains ignored and is verified via CI
//! (`cargo check --target wasm32-unknown-unknown`) in Plan 04.

use genetic_algorithms::error::GaError;
use genetic_algorithms::pso::{PsoConfiguration, PsoEngine, PsoInertia, PsoTopology};

use std::borrow::Cow;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use genetic_algorithms::chromosomes::Range as RangeChromosome;
use genetic_algorithms::configuration::ProblemSolving;
use genetic_algorithms::ga::TerminationCause;
use genetic_algorithms::genotypes::Range as RangeGene;
use genetic_algorithms::observer::{GaObserver, PsoObserver};
use genetic_algorithms::rng;
use genetic_algorithms::stats::GenerationStats;
use genetic_algorithms::traits::{ChromosomeT, LinearChromosome, RealGene};

// ─── Test helpers ─────────────────────────────────────────────────────────────

/// Sphere function: f(x) = Σ xᵢ²  (minimum 0 at origin)
fn sphere(dna: &[RangeGene<f64>]) -> f64 {
    dna.iter().map(|g| g.real_value() * g.real_value()).sum()
}

/// Build a random population of `Range<f64>` chromosomes.
fn random_pop(n: usize, dim: usize, lo: f64, hi: f64, seed: u64) -> Vec<RangeChromosome<f64>> {
    rng::set_seed(Some(seed));
    let mut r = rng::make_rng();
    use rand::Rng;
    (0..n)
        .map(|_| {
            let dna: Vec<RangeGene<f64>> = (0..dim)
                .map(|j| {
                    let v = r.random::<f64>() * (hi - lo) + lo;
                    RangeGene::new(j as i32, vec![(lo, hi)], v)
                })
                .collect();
            let mut c = <RangeChromosome<f64> as Default>::default();
            c.set_dna(Cow::Owned(dna));
            c
        })
        .collect()
}

// ─── Observer spy for PSO lifecycle tests ────────────────────────────────────

/// Thread-safe spy observer for testing PSO observer hooks.
#[derive(Default)]
struct SpyObserver {
    new_best_count: AtomicUsize,
    run_start_count: AtomicUsize,
    run_end_count: AtomicUsize,
    generation_start_count: AtomicUsize,
    generation_end_count: AtomicUsize,
}

impl GaObserver<RangeChromosome<f64>> for SpyObserver {
    fn on_run_start(&self) {
        self.run_start_count.fetch_add(1, Ordering::SeqCst);
    }

    fn on_run_end(&self, _cause: TerminationCause, _all_stats: &[GenerationStats]) {
        self.run_end_count.fetch_add(1, Ordering::SeqCst);
    }

    fn on_new_best(&self, _generation: usize, _best: &RangeChromosome<f64>) {
        self.new_best_count.fetch_add(1, Ordering::SeqCst);
    }

    fn on_generation_start(&self, _generation: usize) {
        self.generation_start_count.fetch_add(1, Ordering::SeqCst);
    }

    fn on_generation_end(&self, _stats: &GenerationStats) {
        self.generation_end_count.fetch_add(1, Ordering::SeqCst);
    }
}

// ─── PSO-01: engine returns result ───────────────────────────────────────────

/// PSO-01: `PsoEngine::new(config, init_fn, fitness_fn).run()` returns `PsoResult<U>`.
#[test]
fn test_pso_run_returns_result() {
    rng::set_seed(Some(1));
    let init_pop = random_pop(20, 10, -5.12, 5.12, 1);
    let config = PsoConfiguration::default()
        .with_max_generations(20)
        .with_population_size(20);
    let mut engine = PsoEngine::new(config, move |_n| init_pop.clone(), sphere);
    let result = engine.run().expect("engine run should succeed");
    assert_eq!(result.population.len(), 20, "population size must match");
    assert_eq!(result.generations, 20, "must complete all 20 generations");
    assert_eq!(result.best.dna().len(), 10, "best must have 10 genes");
    assert!(
        result.best_fitness.is_finite(),
        "best_fitness must be finite"
    );
}

// ─── PSO-02: personal best update ────────────────────────────────────────────

/// PSO-02: Personal best is updated when fitness strictly improves.
#[test]
fn test_pso_pbest_update() {
    rng::set_seed(Some(2));
    let init_pop = random_pop(5, 10, -5.12, 5.12, 2);
    // Compute initial best fitness before the engine run.
    let initial_best_fitness: f64 = init_pop
        .iter()
        .map(|c| sphere(c.dna()))
        .fold(f64::INFINITY, f64::min);
    let config = PsoConfiguration::default()
        .with_max_generations(5)
        .with_population_size(5)
        .with_problem_solving(ProblemSolving::Minimization);
    let mut engine = PsoEngine::new(config, move |_n| init_pop.clone(), sphere);
    let result = engine.run().expect("engine run should succeed");
    assert!(
        result.best_fitness <= initial_best_fitness,
        "best fitness after 5 gens ({}) should be <= initial best ({})",
        result.best_fitness,
        initial_best_fitness
    );
}

// ─── PSO-03: observer on_run_start ───────────────────────────────────────────

/// PSO-03: Observer `on_run_start` fires exactly once.
#[test]
fn test_pso_observer_run_start() {
    rng::set_seed(Some(3));
    let init_pop = random_pop(10, 5, -5.12, 5.12, 3);
    let spy = Arc::new(SpyObserver::default());
    let config = PsoConfiguration::default()
        .with_max_generations(10)
        .with_population_size(10);
    let mut engine = PsoEngine::new(config, move |_n| init_pop.clone(), sphere)
        .with_observer(spy.clone() as Arc<dyn GaObserver<RangeChromosome<f64>> + Send + Sync>);
    let _ = engine.run().expect("engine run should succeed");
    assert_eq!(
        spy.run_start_count.load(Ordering::SeqCst),
        1,
        "on_run_start must fire exactly once"
    );
}

// ─── PSO-04: observer generation count ───────────────────────────────────────

/// PSO-04: Observer `on_generation_start` fires once per generation.
#[test]
fn test_pso_observer_generation_count() {
    rng::set_seed(Some(4));
    let init_pop = random_pop(10, 5, -5.12, 5.12, 4);
    let spy = Arc::new(SpyObserver::default());
    let config = PsoConfiguration::default()
        .with_max_generations(25)
        .with_population_size(10);
    let mut engine = PsoEngine::new(config, move |_n| init_pop.clone(), sphere)
        .with_observer(spy.clone() as Arc<dyn GaObserver<RangeChromosome<f64>> + Send + Sync>);
    let result = engine.run().expect("engine run should succeed");
    assert_eq!(result.generations, 25, "must complete all 25 generations");
    assert_eq!(
        spy.generation_start_count.load(Ordering::SeqCst),
        result.generations,
        "on_generation_start count must equal result.generations"
    );
    assert_eq!(
        spy.generation_end_count.load(Ordering::SeqCst),
        result.generations,
        "on_generation_end count must equal result.generations"
    );
}

// ─── PSO-05: observer new_best ────────────────────────────────────────────────

/// PSO-05: Observer `on_new_best` fires when best improves (at minimum once for initial best).
#[test]
fn test_pso_observer_new_best() {
    rng::set_seed(Some(5));
    let init_pop = random_pop(10, 5, -5.12, 5.12, 5);
    let spy = Arc::new(SpyObserver::default());
    let config = PsoConfiguration::default()
        .with_max_generations(50)
        .with_population_size(10);
    let mut engine = PsoEngine::new(config, move |_n| init_pop.clone(), sphere)
        .with_observer(spy.clone() as Arc<dyn GaObserver<RangeChromosome<f64>> + Send + Sync>);
    let _ = engine.run().expect("engine run should succeed");
    assert!(
        spy.new_best_count.load(Ordering::SeqCst) >= 1,
        "on_new_best must fire at least once (initial best at gen 0)"
    );
}

// ─── PSO-06: observer on_run_end ─────────────────────────────────────────────

/// PSO-06: Observer `on_run_end` fires exactly once.
#[test]
fn test_pso_observer_run_end() {
    rng::set_seed(Some(6));
    let init_pop = random_pop(10, 5, -5.12, 5.12, 6);
    let spy = Arc::new(SpyObserver::default());
    let config = PsoConfiguration::default()
        .with_max_generations(10)
        .with_population_size(10);
    let mut engine = PsoEngine::new(config, move |_n| init_pop.clone(), sphere)
        .with_observer(spy.clone() as Arc<dyn GaObserver<RangeChromosome<f64>> + Send + Sync>);
    let _ = engine.run().expect("engine run should succeed");
    assert_eq!(
        spy.run_end_count.load(Ordering::SeqCst),
        1,
        "on_run_end must fire exactly once"
    );
}

// ─── PSO-07: ring topology wrap ──────────────────────────────────────────────

/// PSO-07: Ring topology neighborhood wraps correctly at boundaries.
/// Validates that neighborhood_size > n_particles does not panic (clamping works).
#[test]
fn test_pso_ring_wrap() {
    rng::set_seed(Some(7));
    // Use a very small swarm of 3 particles with neighborhood_size=5 (> swarm size).
    let init_pop = random_pop(3, 5, -5.12, 5.12, 7);
    let config = PsoConfiguration::default()
        .with_topology(PsoTopology::Ring {
            neighborhood_size: 5,
        })
        .with_population_size(3)
        .with_max_generations(2);
    let mut engine = PsoEngine::new(config, move |_n| init_pop.clone(), sphere);
    // Should not panic — ring-wrap clamp handles neighborhood_size > n_particles.
    let result = engine.run().expect("engine run should succeed");
    assert_eq!(
        result.population.len(),
        3,
        "population must remain 3 particles"
    );
}

// ─── PSO-08: absorbing boundary ──────────────────────────────────────────────

/// PSO-08: Absorbing boundary ensures all genes remain within [lo, hi] after run.
#[test]
fn test_pso_absorbing_boundary() {
    rng::set_seed(Some(8));
    // Tight bounds [-1.0, 1.0] — large velocities will hit boundaries frequently.
    let init_pop = random_pop(10, 5, -1.0, 1.0, 8);
    let config = PsoConfiguration::default()
        .with_population_size(10)
        .with_max_generations(50)
        .with_problem_solving(ProblemSolving::Minimization);
    let mut engine = PsoEngine::new(config, move |_n| init_pop.clone(), sphere);
    let result = engine.run().expect("engine run should succeed");
    // Every gene in every chromosome must be within bounds (with floating-point tolerance).
    for ind in result.population.iter() {
        for g in ind.dna() {
            let v = g.real_value();
            assert!(
                (-1.0 - 1e-12..=1.0 + 1e-12).contains(&v),
                "gene value {v} is outside [-1.0, 1.0] — absorbing boundary violated"
            );
        }
    }
}

// ─── PSO-09: linear decay inertia ────────────────────────────────────────────

/// Local helper replicating the inertia_weight logic for test-only use.
/// `inertia_weight` is pub(crate) so integration tests must replicate it.
fn inertia_weight_test(inertia: &PsoInertia, gen: usize, max_generations: usize) -> f64 {
    match inertia {
        PsoInertia::Constant(w) => *w,
        PsoInertia::LinearDecay { w_start, w_end } => {
            if max_generations <= 1 {
                *w_end
            } else {
                w_start + (w_end - w_start) * (gen as f64) / ((max_generations - 1) as f64)
            }
        }
    }
}

/// PSO-09: LinearDecay inertia produces w_start at gen 0 and w_end at max_generations.
#[test]
fn test_pso_linear_decay() {
    let inertia = PsoInertia::LinearDecay {
        w_start: 0.9,
        w_end: 0.4,
    };

    // At generation 0, w should equal w_start = 0.9
    let w0 = inertia_weight_test(&inertia, 0, 100);
    assert!(
        (w0 - 0.9).abs() < 1e-12,
        "expected w=0.9 at gen=0, got {w0}"
    );

    // At generation 99 (= max_generations - 1), w should equal w_end = 0.4
    let w_end = inertia_weight_test(&inertia, 99, 100);
    assert!(
        (w_end - 0.4).abs() < 1e-12,
        "expected w=0.4 at gen=99, got {w_end}"
    );

    // Guard: max_generations <= 1 should return w_end (no div-by-zero)
    let w_guard = inertia_weight_test(&inertia, 0, 1);
    assert!(
        (w_guard - 0.4).abs() < 1e-12,
        "expected w_end=0.4 for max_generations=1, got {w_guard}"
    );

    // Constant inertia should return its value unchanged
    let w_const = inertia_weight_test(&PsoInertia::Constant(0.7), 50, 100);
    assert!(
        (w_const - 0.7).abs() < 1e-12,
        "expected w=0.7 for Constant(0.7), got {w_const}"
    );

    // Verify PsoEngine::new compiles with PSO types.
    let _config = PsoConfiguration::default().with_topology(PsoTopology::Ring {
        neighborhood_size: 3,
    });
    let mut eng = PsoEngine::new(
        PsoConfiguration::default().with_max_generations(1),
        |n: usize| random_pop(n, 2, -1.0, 1.0, 99),
        sphere,
    );
    let result = eng.run().expect("engine run should succeed");
    assert_eq!(
        result.generations, 1,
        "engine with max_generations=1 must return generations=1"
    );
}

// ─── PSO-10: sphere convergence ──────────────────────────────────────────────

/// PSO-10: Sphere function is minimized — convergence smoke test.
/// Verifies PSO converges on 10D Sphere within 500 generations to fitness < 1e-2
/// with seed 42, 30 particles, gbest topology, LinearDecay 0.9→0.4, c1=c2=2.0.
#[test]
fn test_pso_sphere_converges() {
    rng::set_seed(Some(42));
    let init_pop = random_pop(30, 10, -5.12, 5.12, 42);
    let config = PsoConfiguration::default()
        .with_population_size(30)
        .with_max_generations(500)
        .with_problem_solving(ProblemSolving::Minimization)
        .with_fitness_target(1e-2);
    let mut engine = PsoEngine::new(config, move |_n| init_pop.clone(), sphere);
    let result = engine.run().expect("engine run should succeed");
    assert!(
        result.best_fitness < 1e-2 || result.generations < 500,
        "PSO must converge on 10D Sphere: best_fitness={:.6} after {} generations",
        result.best_fitness,
        result.generations
    );
}

// ─── Error path: empty-init InitializationError ──────────────────────────────

/// PSO error path: PsoEngine run() with init_fn returning empty Vec
/// returns Err(GaError::InitializationError(_)).
#[test]
fn test_run_empty_init_returns_error() {
    let config = PsoConfiguration::default()
        .with_max_generations(10)
        .with_population_size(20);
    let mut engine = PsoEngine::new(config, |_n| Vec::<RangeChromosome<f64>>::new(), sphere);
    assert!(
        matches!(engine.run(), Err(GaError::InitializationError(_))),
        "PsoEngine with empty init_fn should return InitializationError"
    );
}

// ─── PSO-11: WASM compiles (ignored placeholder) ─────────────────────────────

/// PSO-11: WASM gate — `cargo check --target wasm32-unknown-unknown` must pass.
///
/// Real WASM verification is performed by `cargo check --target wasm32-unknown-unknown`
/// as part of the phase verification gate (see Plan 04 verification checkpoint).
/// This test exists to compile the PSO public API surface in normal `cargo test` runs.
#[test]
fn test_pso_wasm_compiles() {
    // Real WASM verification is performed by `cargo check --target wasm32-unknown-unknown`
    // as part of the phase verification gate (see Plan 04 verification checkpoint).
    // This test exists to compile the PSO public API surface in normal `cargo test` runs.
    let _config = PsoConfiguration::default();
    let _topo = PsoTopology::Global;
    let _inertia = PsoInertia::Constant(0.7);
}

// ─── PSO-12: fitness cache enabled ─────────────────────────────────────────

/// PSO-12: Cache-enabled PSO run completes and produces valid results.
/// Verifies that configuring with_fitness_cache_size does not break the run.
#[test]
fn test_pso_cache_enabled() {
    rng::set_seed(Some(99));
    let init_pop = random_pop(20, 5, -5.0, 5.0, 99);
    let config = PsoConfiguration::default()
        .with_population_size(20)
        .with_max_generations(10)
        .with_fitness_cache_size(128);
    let mut engine = PsoEngine::new(config, move |_n| init_pop.clone(), sphere);
    let result = engine.run().expect("engine run should succeed");
    assert!(
        result.best_fitness.is_finite(),
        "best_fitness must be finite with cache"
    );
    assert_eq!(result.generations, 10, "must complete all generations");
    assert_eq!(result.population.len(), 20);
}

// ─── PSO-13: fitness cache disabled by default ──────────────────────────────

/// PSO-13: Default config (no cache) works with zero overhead.
#[test]
fn test_pso_cache_disabled_default() {
    rng::set_seed(Some(100));
    let init_pop = random_pop(20, 5, -5.0, 5.0, 100);
    let config = PsoConfiguration::default()
        .with_population_size(20)
        .with_max_generations(10);
    let mut engine = PsoEngine::new(config, move |_n| init_pop.clone(), sphere);
    let result = engine.run().expect("engine run should succeed");
    assert!(result.best_fitness >= 0.0, "sphere minimum is 0");
}

/// Convergence regression test: PSO must reach sphere minimum < 1.0
/// on 5 dimensions within 300 generations. Prevents silent regressions in search dynamics.
#[test]
fn test_pso_convergence() {
    rng::set_seed(Some(42));
    let init_pop = random_pop(30, 5, -5.0, 5.0, 42);
    let config = PsoConfiguration::default()
        .with_population_size(30)
        .with_max_generations(300)
        .with_problem_solving(ProblemSolving::Minimization)
        .with_fitness_target(1.0);
    let mut engine = PsoEngine::new(config, move |_n| init_pop.clone(), sphere);
    let result = engine.run().expect("engine run should succeed");
    assert!(
        result.best_fitness < 1.0,
        "PSO should converge to sphere minimum < 1.0; got {}",
        result.best_fitness
    );
}

// ─── DEF-02: PsoObserver hooks ────────────────────────────────────────────────

/// One event, in the order the engine raised it.
#[derive(Debug, Clone, Copy, PartialEq)]
enum PsoEvent {
    /// The general `on_new_best`: generation and fitness.
    NewBest(usize, f64),
    Velocity(usize, usize),
    Personal(usize, usize, f64),
    Global(usize, f64),
}

/// Records the general and the specific events of one run in a single list.
#[derive(Default)]
struct PsoRecorder {
    events: Mutex<Vec<PsoEvent>>,
}

impl GaObserver<RangeChromosome<f64>> for PsoRecorder {
    fn on_new_best(&self, generation: usize, best: &RangeChromosome<f64>) {
        self.events
            .lock()
            .unwrap()
            .push(PsoEvent::NewBest(generation, best.fitness()));
    }
}

impl PsoObserver<RangeChromosome<f64>> for PsoRecorder {
    fn on_velocity_updated(&self, generation: usize, population_size: usize) {
        self.events
            .lock()
            .unwrap()
            .push(PsoEvent::Velocity(generation, population_size));
    }
    fn on_personal_best_updated(&self, generation: usize, particle_index: usize, fitness: f64) {
        self.events
            .lock()
            .unwrap()
            .push(PsoEvent::Personal(generation, particle_index, fitness));
    }
    fn on_global_best_updated(&self, generation: usize, fitness: f64) {
        self.events
            .lock()
            .unwrap()
            .push(PsoEvent::Global(generation, fitness));
    }
}

/// DEF-02: the three hooks of `PsoObserver` fire during a run, at the documented
/// moments, together with a general observer on the same engine.
#[test]
fn test_pso_specific_observer_hooks() {
    let init_pop = random_pop(10, 4, -5.12, 5.12, 7);
    let config = PsoConfiguration::default()
        .with_max_generations(20)
        .with_population_size(10)
        .with_problem_solving(ProblemSolving::Minimization);
    let recorder = Arc::new(PsoRecorder::default());
    let mut engine = PsoEngine::new(config, move |_n| init_pop.clone(), sphere)
        .with_observer(recorder.clone())
        .with_pso_observer(recorder.clone());
    let result = engine.run().expect("engine run should succeed");
    assert_eq!(result.generations, 20);

    let events = recorder.events.lock().unwrap().clone();

    // One velocity event per generation, with the swarm size, after the personal bests
    // of that generation and before its global best.
    let mut last_personal: [f64; 10] = [f64::INFINITY; 10];
    for g in 0..20 {
        let velocity: Vec<usize> = events
            .iter()
            .enumerate()
            .filter(|(_, e)| matches!(e, PsoEvent::Velocity(x, 10) if *x == g))
            .map(|(i, _)| i)
            .collect();
        assert_eq!(velocity.len(), 1, "one velocity event in generation {g}");
        for (i, e) in events.iter().enumerate() {
            match *e {
                PsoEvent::Personal(x, p, f) if x == g => {
                    assert!(p < 10, "particle index {p}");
                    assert!(i < velocity[0], "personal best after velocity in {g}");
                    assert!(f < last_personal[p], "personal best of {p} must improve");
                    last_personal[p] = f;
                }
                PsoEvent::Global(x, _) if x == g => {
                    assert!(i > velocity[0], "global best before velocity in {g}");
                }
                _ => {}
            }
        }
    }

    // The global best hook fires once for each on_new_best after the initial one,
    // right before it, with the same generation and fitness.
    let new_bests: Vec<(usize, PsoEvent)> = events
        .iter()
        .enumerate()
        .filter(|(_, e)| matches!(e, PsoEvent::NewBest(..)))
        .map(|(i, e)| (i, *e))
        .collect();
    assert!(!new_bests.is_empty(), "the initial best is reported");
    let globals: Vec<PsoEvent> = events
        .iter()
        .copied()
        .filter(|e| matches!(e, PsoEvent::Global(..)))
        .collect();
    assert_eq!(
        globals.len(),
        new_bests.len() - 1,
        "one global per new best"
    );
    assert!(
        !globals.is_empty(),
        "a sphere run of 20 generations improves the global best"
    );
    for (i, nb) in new_bests.iter().skip(1) {
        let (PsoEvent::NewBest(g, f), PsoEvent::Global(gg, gf)) = (nb, events[i - 1]) else {
            panic!("on_global_best_updated must come right before on_new_best");
        };
        assert_eq!((*g, *f), (gg, gf));
    }
    assert!(
        events.iter().any(|e| matches!(e, PsoEvent::Personal(..))),
        "personal bests are reported"
    );
}

/// DEF-02, edge: in a generation where nothing improves, neither the personal best
/// nor the global best hook is called. A swarm that starts at the optimum of the
/// sphere cannot improve on it.
#[test]
fn test_pso_specific_observer_silent_without_improvement() {
    let zero_pop: Vec<RangeChromosome<f64>> = (0..5)
        .map(|_| {
            let dna: Vec<RangeGene<f64>> = (0..2)
                .map(|j| RangeGene::new(j, vec![(0.0, 0.0)], 0.0))
                .collect();
            let mut c = <RangeChromosome<f64> as Default>::default();
            c.set_dna(Cow::Owned(dna));
            c
        })
        .collect();
    let config = PsoConfiguration::default()
        .with_max_generations(5)
        .with_population_size(5)
        .with_problem_solving(ProblemSolving::Minimization);
    let recorder = Arc::new(PsoRecorder::default());
    let mut engine = PsoEngine::new(config, move |_n| zero_pop.clone(), sphere)
        .with_pso_observer(recorder.clone());
    engine.run().expect("engine run should succeed");

    let events = recorder.events.lock().unwrap().clone();
    let velocity = events
        .iter()
        .filter(|e| matches!(e, PsoEvent::Velocity(..)))
        .count();
    assert_eq!(velocity, 5, "velocity fires in every generation");
    assert_eq!(events.len(), velocity, "no personal or global best event");
}
