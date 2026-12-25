//! f64 characterisation ("fingerprint") test for Phase 85.
//!
//! Phase 85 adds f32 support beside the f64 code paths. This file pins the exact
//! `f64::to_bits()` output of every real-valued mutation, crossover and engine path
//! that the phase touches, captured on the UNMODIFIED tree before the first `src/`
//! edit. If any later change alters an observable f64 result (even by one ulp), the
//! single test below fails and names the offending case.
//!
//! # Why a dedicated test binary
//!
//! `src/rng.rs` keeps its seed and counter in process-global atomics. Any other test
//! in the same binary that calls `rng::set_seed` or `rng::make_rng` concurrently would
//! perturb the stream and make the fingerprints flaky. A binary with exactly one
//! `#[test]` is the only race-free layout, so this file must NOT be folded into an
//! aggregator such as `tests/test_operations.rs`.
//!
//! # Why it is platform-pinned
//!
//! Box-Muller, Cauchy, Levy, SBX and polynomial mutation use `ln`, `cos`, `tan` and
//! `powf`. Their `to_bits` results come from the platform libm and may differ in the
//! last ulp between the macOS capture machine and the ubuntu-latest CI runner. The
//! fingerprints are therefore enforced only on [`CAPTURE_PLATFORM`]; elsewhere the test
//! prints a SKIPPED line and returns. The 4 golden tests remain the cross-platform
//! guard for f64 behaviour.
//!
//! # How to re-capture
//!
//! ```text
//! GA_F64_FINGERPRINT_CAPTURE=1 cargo test --test test_f64_fingerprint -- --nocapture
//! ```
//!
//! Capture mode prints one ready-to-paste tuple per case and then panics on purpose
//! (capture mode never passes). Paste the table into [`EXPECTED`]. Only re-capture
//! when an f64 behaviour change is intentional and documented.
//!
//! `Ga` is fingerprinted since Phase 93 (`engine_ga`, appended after the other engines):
//! its seeded runs no longer depend on thread scheduling, so the case runs on the default
//! rayon pool. The 20 entries before it were not touched by that phase.

use std::borrow::Cow;

use genetic_algorithms::chromosomes::{MultiRangeChromosome, Range as RangeChromosome};
use genetic_algorithms::cma::{CmaConfiguration, CmaEngine};
use genetic_algorithms::configuration::{CrossoverConfiguration, ProblemSolving};
use genetic_algorithms::de::{DeConfiguration, DeEngine};
use genetic_algorithms::eda::{EdaConfiguration, EdaRealEngine};
use genetic_algorithms::ga::Ga;
use genetic_algorithms::genotypes::{MultiRangeGenotype, Range as RangeGenotype};
use genetic_algorithms::operations::crossover;
use genetic_algorithms::operations::mutation;
use genetic_algorithms::operations::mutation::differential::differential_mutation;
use genetic_algorithms::operations::mutation::non_uniform::non_uniform_mutation;
use genetic_algorithms::operations::{
    CauchyParams, Crossover, GaussianParams, LevyFlightParams, Mutation, PolynomialParams,
    Selection, SelfAdaptiveGaussianParams, Survivor,
};
use genetic_algorithms::pso::{PsoConfiguration, PsoEngine};
use genetic_algorithms::rng;
use genetic_algorithms::scatter::{ScatterConfiguration, ScatterEngine};
use genetic_algorithms::traits::{
    ChromosomeT, ConfigurationT, CrossoverConfig, LinearChromosome, MutationConfig,
    SelectionConfig, StoppingConfig,
};
use rand::Rng;

/// The `(OS, ARCH)` pair on which `EXPECTED` was captured. Elsewhere the test skips.
const CAPTURE_PLATFORM: (&str, &str) = ("macos", "aarch64");

// ─── Hashing helpers ──────────────────────────────────────────────────────────

const FNV_OFFSET: u64 = 0xcbf29ce484222325;

fn fnv1a(h: u64, x: u64) -> u64 {
    (h ^ x).wrapping_mul(0x100000001b3)
}

fn fold_range(mut h: u64, c: &RangeChromosome<f64>) -> u64 {
    for g in c.dna() {
        h = fnv1a(h, g.value.to_bits());
    }
    h
}

fn fold_multi(mut h: u64, c: &MultiRangeChromosome<f64>) -> u64 {
    for g in c.dna() {
        h = fnv1a(h, g.value.to_bits());
    }
    h
}

// ─── Fixtures ─────────────────────────────────────────────────────────────────

fn range4(values: [f64; 4]) -> RangeChromosome<f64> {
    let dna: Vec<RangeGenotype<f64>> = values
        .iter()
        .enumerate()
        .map(|(j, &v)| RangeGenotype::new(j as i32, vec![(-5.0, 5.0)], v))
        .collect();
    let mut c = RangeChromosome::<f64>::new();
    c.set_dna(Cow::Owned(dna));
    c
}

fn multi4() -> MultiRangeChromosome<f64> {
    let values = [-1.5, -0.5, 0.5, 1.5];
    let dna: Vec<MultiRangeGenotype<f64>> = values
        .iter()
        .enumerate()
        .map(|(j, &v)| MultiRangeGenotype::new(j as i32, -5.0, 5.0, v, 0.5))
        .collect();
    let mut c = MultiRangeChromosome::<f64>::default();
    c.set_dna(Cow::Owned(dna));
    c
}

fn p1() -> RangeChromosome<f64> {
    range4([-1.5, -0.5, 0.5, 1.5])
}

fn p2() -> RangeChromosome<f64> {
    range4([1.0, 2.0, -2.0, 0.0])
}

fn p3() -> RangeChromosome<f64> {
    range4([0.25, -1.25, 3.0, -3.0])
}

fn pop6() -> Vec<RangeChromosome<f64>> {
    (0..6)
        .map(|i| {
            let mut c = RangeChromosome::<f64>::new();
            let dna: Vec<_> = (0_i32..3)
                .map(|j| RangeGenotype::new(j, vec![(0.0, 100.0)], (i as f64 * 10.0).min(90.0)))
                .collect();
            c.set_dna(Cow::Owned(dna));
            c
        })
        .collect()
}

fn sphere(dna: &[RangeGenotype<f64>]) -> f64 {
    dna.iter().map(|g| g.value * g.value).sum()
}

fn random_pop(n: usize, dim: usize, lo: f64, hi: f64, seed: u64) -> Vec<RangeChromosome<f64>> {
    rng::set_seed(Some(seed));
    let mut r = rng::make_rng();
    (0..n)
        .map(|_| {
            let dna: Vec<RangeGenotype<f64>> = (0..dim)
                .map(|j| {
                    let v = r.random::<f64>() * (hi - lo) + lo;
                    RangeGenotype::new(j as i32, vec![(lo, hi)], v)
                })
                .collect();
            let mut c = <RangeChromosome<f64> as Default>::default();
            c.set_dna(Cow::Owned(dna));
            c
        })
        .collect()
}

// ─── Mutation cases ───────────────────────────────────────────────────────────

fn mutation_range(m: Mutation) -> u64 {
    rng::set_seed(Some(42));
    let mut c = p1();
    let mut h = FNV_OFFSET;
    for _ in 0..50 {
        mutation::factory(m, &mut c).unwrap();
        h = fold_range(h, &c);
    }
    rng::set_seed(None);
    h
}

fn mutation_gaussian() -> u64 {
    mutation_range(Mutation::Gaussian(GaussianParams { sigma: Some(0.5) }))
}

fn mutation_gaussian_multi_range() -> u64 {
    rng::set_seed(Some(42));
    let mut c = multi4();
    let mut h = FNV_OFFSET;
    for _ in 0..50 {
        mutation::factory(
            Mutation::Gaussian(GaussianParams { sigma: Some(0.5) }),
            &mut c,
        )
        .unwrap();
        h = fold_multi(h, &c);
    }
    rng::set_seed(None);
    h
}

fn mutation_cauchy() -> u64 {
    mutation_range(Mutation::Cauchy(CauchyParams { scale: Some(0.5) }))
}

fn mutation_levy_flight() -> u64 {
    mutation_range(Mutation::LevyFlight(LevyFlightParams { alpha: Some(1.5) }))
}

fn mutation_uniform() -> u64 {
    mutation_range(Mutation::Uniform)
}

fn mutation_polynomial() -> u64 {
    mutation_range(Mutation::Polynomial(PolynomialParams { eta: Some(20.0) }))
}

fn mutation_self_adaptive_gaussian() -> u64 {
    mutation_range(Mutation::SelfAdaptiveGaussian(
        SelfAdaptiveGaussianParams::default(),
    ))
}

fn mutation_non_uniform() -> u64 {
    rng::set_seed(Some(42));
    let mut c = p1();
    let mut h = FNV_OFFSET;
    for g in 0..50 {
        non_uniform_mutation(&mut c, g, 100, 3.0).unwrap();
        h = fold_range(h, &c);
    }
    rng::set_seed(None);
    h
}

fn mutation_differential() -> u64 {
    rng::set_seed(Some(42));
    let pop = pop6();
    let mut target = pop[0].clone();
    let mut h = FNV_OFFSET;
    for _ in 0..50 {
        differential_mutation(&mut target, &pop, 0, 0.8).unwrap();
        h = fold_range(h, &target);
    }
    rng::set_seed(None);
    h
}

// ─── Crossover cases ──────────────────────────────────────────────────────────

fn crossover_two_parent(cfg: CrossoverConfiguration) -> u64 {
    rng::set_seed(Some(42));
    let (a, b) = (p1(), p2());
    let mut h = FNV_OFFSET;
    for _ in 0..50 {
        let children = crossover::factory(&a, &b, cfg).unwrap();
        for ch in &children {
            h = fold_range(h, ch);
        }
    }
    rng::set_seed(None);
    h
}

fn crossover_sbx() -> u64 {
    crossover_two_parent(CrossoverConfiguration {
        method: Crossover::Sbx,
        sbx_eta: Some(15.0),
        ..Default::default()
    })
}

fn crossover_blend_alpha() -> u64 {
    crossover_two_parent(CrossoverConfiguration {
        method: Crossover::BlendAlpha,
        blend_alpha: Some(0.5),
        ..Default::default()
    })
}

fn crossover_arithmetic() -> u64 {
    crossover_two_parent(CrossoverConfiguration {
        method: Crossover::Arithmetic,
        arithmetic_alpha: Some(0.3),
        ..Default::default()
    })
}

fn crossover_multi_parent(method: Crossover) -> u64 {
    rng::set_seed(Some(42));
    let (a, b, c) = (p1(), p2(), p3());
    let mut h = FNV_OFFSET;
    for _ in 0..50 {
        let cfg = CrossoverConfiguration {
            method,
            ..Default::default()
        };
        let children = crossover::factory_multi_parent_dispatch(&[&a, &b, &c], cfg).unwrap();
        for ch in &children {
            h = fold_range(h, ch);
        }
    }
    rng::set_seed(None);
    h
}

fn crossover_undx() -> u64 {
    crossover_multi_parent(Crossover::Undx { num_parents: 3 })
}

fn crossover_spx() -> u64 {
    crossover_multi_parent(Crossover::Spx { num_parents: 3 })
}

fn crossover_pcx() -> u64 {
    crossover_multi_parent(Crossover::Pcx { num_parents: 3 })
}

// ─── Engine cases ─────────────────────────────────────────────────────────────

fn fold_best(best: &RangeChromosome<f64>, best_fitness: f64) -> u64 {
    let h = fold_range(FNV_OFFSET, best);
    fnv1a(h, best_fitness.to_bits())
}

fn engine_de() -> u64 {
    rng::set_seed(Some(42));
    let config = DeConfiguration::default()
        .with_population_size(20)
        .with_max_generations(30)
        .with_problem_solving(ProblemSolving::Minimization);
    let mut engine = DeEngine::new(config, |n| random_pop(n, 3, -5.0, 5.0, 42), sphere);
    let result = engine.run();
    let h = fold_best(&result.best, result.best_fitness);
    rng::set_seed(None);
    h
}

fn engine_scatter() -> u64 {
    rng::set_seed(Some(42));
    let config = ScatterConfiguration::default()
        .with_population_size(20)
        .with_reference_set_size(6)
        .with_max_iterations(10)
        .with_problem_solving(ProblemSolving::Minimization);
    let mut engine = ScatterEngine::new(config, |n| random_pop(n, 3, -5.0, 5.0, 42), sphere);
    let result = engine.run();
    let h = fold_best(&result.best, result.best_fitness);
    rng::set_seed(None);
    h
}

fn engine_cma_es() -> u64 {
    rng::set_seed(Some(42));
    let config = CmaConfiguration::default_for_dim(3)
        .with_max_generations(40)
        .with_sigma0(0.5)
        .with_problem_solving(ProblemSolving::Minimization);
    let mut engine = CmaEngine::new(config, |n| random_pop(n, 3, -5.0, 5.0, 42), sphere);
    let result = engine.run().unwrap();
    let h = fold_best(&result.best, result.best_fitness);
    rng::set_seed(None);
    h
}

fn engine_pso() -> u64 {
    rng::set_seed(Some(42));
    let config = PsoConfiguration::default()
        .with_population_size(20)
        .with_max_generations(30)
        .with_problem_solving(ProblemSolving::Minimization);
    let mut engine = PsoEngine::new(config, |n| random_pop(n, 3, -5.0, 5.0, 42), sphere);
    let result = engine.run().unwrap();
    let h = fold_best(&result.best, result.best_fitness);
    rng::set_seed(None);
    h
}

fn engine_eda_real() -> u64 {
    rng::set_seed(Some(42));
    let config = EdaConfiguration::default()
        .with_population_size(30)
        .with_max_generations(20)
        .with_problem_solving(ProblemSolving::Minimization);
    let mut engine = EdaRealEngine::new(config, |n| random_pop(n, 3, -5.0, 5.0, 42), sphere);
    let result = engine.run().unwrap();
    let h = fold_best(&result.best, result.best_fitness);
    rng::set_seed(None);
    h
}

fn engine_ga() -> u64 {
    let alleles = vec![RangeGenotype::new(0, vec![(-5.12_f64, 5.12_f64)], 0.0)];
    let mut ga: Ga<RangeChromosome<f64>> = Ga::new()
        .with_population_size(30)
        .with_chromosome_length(genetic_algorithms::ChromosomeLength::Fixed(5))
        .with_max_generations(20)
        .with_problem_solving(ProblemSolving::Minimization)
        .with_selection_method(Selection::Tournament)
        .with_crossover_method(Crossover::Uniform)
        .with_mutation_method(Mutation::Gaussian(GaussianParams { sigma: None }))
        .with_survivor_method(Survivor::Fitness)
        .with_alleles(alleles)
        .with_initialization_fn(
            genetic_algorithms::initializers::range_random_initialization::<f64>,
        )
        .with_fitness_fn(sphere)
        .with_rng_seed(42)
        .build()
        .expect("GA build should succeed");
    let population = ga.run().expect("GA run should succeed");
    let mut h = FNV_OFFSET;
    for c in &population.chromosomes {
        h = fold_range(h, c);
        h = fnv1a(h, c.fitness().to_bits());
    }
    fold_best(
        &population.best_chromosome,
        population.best_chromosome.fitness(),
    ) ^ h.rotate_left(17)
}

// ─── Expected fingerprints (captured on CAPTURE_PLATFORM, pre-f32 edit) ───────

const EXPECTED: &[(&str, u64)] = &[
    ("mutation_gaussian", 0x9fa035e56bc41496),
    ("mutation_gaussian_multi_range", 0x26846c593b51e6fa),
    ("mutation_cauchy", 0xa4e3426aeec5217b),
    ("mutation_levy_flight", 0xeece3b9ba1b8c353),
    ("mutation_uniform", 0x7cb66e86f06e7ecc),
    ("mutation_polynomial", 0x25cd96edb9a0694e),
    ("mutation_self_adaptive_gaussian", 0xb4eb963182897ede),
    ("mutation_non_uniform", 0x76794a0a3f60116b),
    ("mutation_differential", 0x1eaf61ed2939f27d),
    ("crossover_sbx", 0xce7657aee4afcd03),
    ("crossover_blend_alpha", 0x3ee29d51facd23f4),
    ("crossover_arithmetic", 0x877062c292c940e5),
    ("crossover_undx", 0x44b47cd906e3850d),
    ("crossover_spx", 0x1bbbbae15be7fa2d),
    ("crossover_pcx", 0x920379a5596054e1),
    ("engine_de", 0xd51bba980a9a2ae1),
    ("engine_scatter", 0xff707c7db4cbc1af),
    ("engine_cma_es", 0x9bb44c81fca1322a),
    ("engine_pso", 0xd797263cf3241b2c),
    ("engine_eda_real", 0xa6b4dbe7221f013f),
    ("engine_ga", 0xe2f87a9de1e5d638),
];

fn all_cases() -> Vec<(&'static str, u64)> {
    vec![
        ("mutation_gaussian", mutation_gaussian()),
        (
            "mutation_gaussian_multi_range",
            mutation_gaussian_multi_range(),
        ),
        ("mutation_cauchy", mutation_cauchy()),
        ("mutation_levy_flight", mutation_levy_flight()),
        ("mutation_uniform", mutation_uniform()),
        ("mutation_polynomial", mutation_polynomial()),
        (
            "mutation_self_adaptive_gaussian",
            mutation_self_adaptive_gaussian(),
        ),
        ("mutation_non_uniform", mutation_non_uniform()),
        ("mutation_differential", mutation_differential()),
        ("crossover_sbx", crossover_sbx()),
        ("crossover_blend_alpha", crossover_blend_alpha()),
        ("crossover_arithmetic", crossover_arithmetic()),
        ("crossover_undx", crossover_undx()),
        ("crossover_spx", crossover_spx()),
        ("crossover_pcx", crossover_pcx()),
        ("engine_de", engine_de()),
        ("engine_scatter", engine_scatter()),
        ("engine_cma_es", engine_cma_es()),
        ("engine_pso", engine_pso()),
        ("engine_eda_real", engine_eda_real()),
        ("engine_ga", engine_ga()),
    ]
}

#[test]
fn f64_fingerprints_unchanged() {
    let platform = (std::env::consts::OS, std::env::consts::ARCH);
    if platform != CAPTURE_PLATFORM {
        eprintln!(
            "f64-fingerprint: SKIPPED on {}-{} (captured on {}-{})",
            platform.0, platform.1, CAPTURE_PLATFORM.0, CAPTURE_PLATFORM.1
        );
        return;
    }

    let actual = all_cases();

    if std::env::var_os("GA_F64_FINGERPRINT_CAPTURE").is_some() {
        println!(
            "// captured on {}-{}",
            std::env::consts::OS,
            std::env::consts::ARCH
        );
        for (name, value) in &actual {
            println!("    (\"{}\", {:#018x}),", name, value);
        }
        panic!("capture mode: paste the table into EXPECTED");
    }

    assert_eq!(EXPECTED.len(), 21, "EXPECTED must hold all 21 fingerprints");
    assert_eq!(actual.len(), 21);

    let mut mismatches: Vec<String> = Vec::new();
    for ((name, got), (exp_name, exp)) in actual.iter().zip(EXPECTED.iter()) {
        assert_eq!(
            name, exp_name,
            "case order drifted between EXPECTED and all_cases"
        );
        if got != exp {
            mismatches.push(format!("{name}: expected {exp:#018x}, actual {got:#018x}"));
        }
    }
    assert!(
        mismatches.is_empty(),
        "f64 fingerprints changed (F32-05 violated):\n{}",
        mismatches.join("\n")
    );
}
