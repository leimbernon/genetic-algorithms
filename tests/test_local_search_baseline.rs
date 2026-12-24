#![cfg(feature = "parallel")]
//! Local-search characterisation ("fingerprint") test for Phase 87.
//!
//! Phase 87 moves the duplicated memetic block out of the two `Ga` run loops into
//! `src/engines/ga/memetic.rs`. This file pins the exact `f64::to_bits()` outcome of a
//! seeded `Ga` run with the `LocalSearch::HillClimbing` enum for every application
//! strategy under both modes (4 x 2 = 8 cases). The fingerprints were captured on the
//! UNMODIFIED tree before the first edit under `src/engines/ga/` (extraction), and
//! re-captured after Plan 06 changes the RNG from the global counter to a per-call
//! `ctx.rng` stream (locked decision 2 in ROADMAP.md), and once more in Phase 93, when
//! seeded `Ga` runs moved to per-run streams keyed by (seed, generation, stage, item).
//! If any change to existing
//! seeded local-search results is unintentional, the single test below fails and names
//! the offending case.
//!
//! # Why a dedicated test binary
//!
//! `src/rng.rs` keeps its seed and counter in process-global atomics. Any other seeded
//! test in the same binary would race with this one and make the fingerprints flaky.
//! A binary with exactly one `#[test]` is the only race-free layout, so this file must
//! NOT be folded into an aggregator such as `tests/test_engines.rs`. Each case runs
//! inside a one-thread rayon pool. Since Phase 93 the result does not depend on the
//! thread count (`tests/test_rng_determinism.rs` checks that); the pool only keeps the
//! case cheap and the capture repeatable on any host.
//!
//! # Why it is platform-pinned
//!
//! Gaussian mutation uses `ln` and `cos` from the platform libm, so the `to_bits`
//! results may differ in the last ulp between the macOS capture machine and the
//! ubuntu-latest CI runner. The fingerprints are enforced only on [`CAPTURE_PLATFORM`];
//! elsewhere the test prints a SKIPPED line and returns.
//!
//! # How to re-capture
//!
//! ```text
//! GA_LOCAL_SEARCH_CAPTURE=1 cargo test --test test_local_search_baseline -- --nocapture
//! ```
//!
//! Capture mode prints one ready-to-paste tuple per case and then panics on purpose
//! (capture mode never passes). Paste the table into [`EXPECTED`]. Only re-capture when
//! a change to existing seeded local-search results is intentional and documented.

use genetic_algorithms::chromosomes::Range as RangeChromosome;
use genetic_algorithms::configuration::{LocalSearchConfiguration, ProblemSolving};
use genetic_algorithms::ga::Ga;
use genetic_algorithms::genotypes::Range as RangeGene;
use genetic_algorithms::operations::{
    Crossover, GaussianParams, LocalSearch, LocalSearchApplicationStrategy, LocalSearchMode,
    Mutation, Selection, Survivor,
};
use genetic_algorithms::traits::{
    ChromosomeT, ConfigurationT, CrossoverConfig, LinearChromosome, LocalSearchConfig,
    MutationConfig, SelectionConfig, StoppingConfig,
};

/// The `(OS, ARCH)` pair on which `EXPECTED` was captured. Elsewhere the test skips.
const CAPTURE_PLATFORM: (&str, &str) = ("macos", "aarch64");

// ─── Hashing helpers ──────────────────────────────────────────────────────────

const FNV_OFFSET: u64 = 0xcbf29ce484222325;

fn fnv1a(h: u64, x: u64) -> u64 {
    (h ^ x).wrapping_mul(0x100000001b3)
}

// ─── Fixture ──────────────────────────────────────────────────────────────────

/// Sphere function: sum of squares, minimum at 0.0.
fn sphere_fitness(dna: &[RangeGene<f64>]) -> f64 {
    dna.iter().map(|g| g.value() * g.value()).sum()
}

fn run_case(strategy: LocalSearchApplicationStrategy, mode: LocalSearchMode) -> u64 {
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(1)
        .build()
        .expect("one-thread pool");
    pool.install(|| {
        let alleles = vec![RangeGene::new(0, vec![(-5.12_f64, 5.12_f64)], 0.0)];
        let mut ga: Ga<RangeChromosome<f64>> = Ga::new()
            .with_population_size(30)
            .with_chromosome_length(genetic_algorithms::ChromosomeLength::Fixed(10))
            .with_max_generations(10)
            .with_problem_solving(ProblemSolving::Minimization)
            .with_selection_method(Selection::Tournament)
            .with_crossover_method(Crossover::Uniform)
            .with_mutation_method(Mutation::Gaussian(GaussianParams { sigma: None }))
            .with_survivor_method(Survivor::Fitness)
            .with_alleles(alleles)
            .with_initialization_fn(
                genetic_algorithms::initializers::range_random_initialization::<f64>,
            )
            .with_fitness_fn(sphere_fitness)
            .with_rng_seed(42)
            .with_local_search(LocalSearch::HillClimbing)
            .with_local_search_configuration(LocalSearchConfiguration {
                application_strategy: strategy,
                mode,
                ..Default::default()
            })
            .build()
            .expect("GA build should succeed");

        let population = ga.run().expect("GA run should succeed");

        let mut h = FNV_OFFSET;
        for c in &population.chromosomes {
            for g in c.dna() {
                h = fnv1a(h, g.value().to_bits());
            }
            h = fnv1a(h, c.fitness().to_bits());
        }
        fnv1a(h, population.best_chromosome.fitness().to_bits())
    })
}

// ─── Cases ────────────────────────────────────────────────────────────────────

fn all_cases() -> Vec<(&'static str, u64)> {
    use LocalSearchMode::{Baldwinian, Lamarckian};
    vec![
        (
            "all_offspring_lamarckian",
            run_case(LocalSearchApplicationStrategy::AllOffspring, Lamarckian),
        ),
        (
            "all_offspring_baldwinian",
            run_case(LocalSearchApplicationStrategy::AllOffspring, Baldwinian),
        ),
        (
            "best_n_lamarckian",
            run_case(LocalSearchApplicationStrategy::BestN { n: 3 }, Lamarckian),
        ),
        (
            "best_n_baldwinian",
            run_case(LocalSearchApplicationStrategy::BestN { n: 3 }, Baldwinian),
        ),
        (
            "probabilistic_lamarckian",
            run_case(
                LocalSearchApplicationStrategy::Probabilistic { probability: 0.5 },
                Lamarckian,
            ),
        ),
        (
            "probabilistic_baldwinian",
            run_case(
                LocalSearchApplicationStrategy::Probabilistic { probability: 0.5 },
                Baldwinian,
            ),
        ),
        (
            "every_n_generations_lamarckian",
            run_case(
                LocalSearchApplicationStrategy::EveryNGenerations { interval: 2 },
                Lamarckian,
            ),
        ),
        (
            "every_n_generations_baldwinian",
            run_case(
                LocalSearchApplicationStrategy::EveryNGenerations { interval: 2 },
                Baldwinian,
            ),
        ),
    ]
}

// ─── Expected fingerprints (captured on CAPTURE_PLATFORM after parent
// selection started to follow `ProblemSolving`) ─────

const EXPECTED: &[(&str, u64)] = &[
    ("all_offspring_lamarckian", 0x0250f3cc71b8c76e),
    ("all_offspring_baldwinian", 0xc93ae47d1f1a63a4),
    ("best_n_lamarckian", 0x4e982374eb38f4fd),
    ("best_n_baldwinian", 0x555e383aa3af65c7),
    ("probabilistic_lamarckian", 0x07f4b943afd3e0ca),
    ("probabilistic_baldwinian", 0xf2e0e83c87301d6f),
    ("every_n_generations_lamarckian", 0xf2e9d1b14be97c68),
    ("every_n_generations_baldwinian", 0xcfa3934603a8d6df),
];

#[test]
fn local_search_fingerprints_unchanged() {
    let platform = (std::env::consts::OS, std::env::consts::ARCH);
    if platform != CAPTURE_PLATFORM {
        eprintln!(
            "local-search-baseline: SKIPPED on {}-{} (captured on {}-{})",
            platform.0, platform.1, CAPTURE_PLATFORM.0, CAPTURE_PLATFORM.1
        );
        return;
    }

    let actual = all_cases();

    if std::env::var_os("GA_LOCAL_SEARCH_CAPTURE").is_some() {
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

    assert_eq!(EXPECTED.len(), 8, "EXPECTED must hold all 8 fingerprints");
    assert_eq!(actual.len(), 8);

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
        "local search fingerprints changed (LS-06 violated):\n{}",
        mismatches.join("\n")
    );
}
