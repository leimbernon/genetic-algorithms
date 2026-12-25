use genetic_algorithms::chromosomes::Range as RangeChromosome;
use genetic_algorithms::genotypes::Range as RangeGenotype;
use genetic_algorithms::operations::mutation::self_adaptive_gaussian::self_adaptive_gaussian_mutation;
use genetic_algorithms::rng;
use genetic_algorithms::traits::{LinearChromosome, SelfAdaptive};
use rand::rngs::SmallRng;
use rand::Rng;
use rand::SeedableRng;
use std::borrow::Cow;
use std::sync::Mutex;

/// Taken by every test that sets or reads the process-global seed or counter.
static LOCK: Mutex<()> = Mutex::new(());

/// Verifies that `SmallRng::seed_from_u64` with the same seed always
/// produces the same first random value. This tests our deterministic
/// RNG construction logic in isolation, without touching global state.
#[test]
fn seed_from_u64_is_deterministic() {
    let seed = 42u64;
    let combined = seed.wrapping_add(0).wrapping_mul(6_364_136_223_846_793_005);

    let mut r1 = SmallRng::seed_from_u64(combined);
    let mut r2 = SmallRng::seed_from_u64(combined);
    let v1: f64 = r1.random();
    let v2: f64 = r2.random();

    assert_eq!(v1, v2, "Same combined seed should produce identical values");
}

/// Verifies that different counter values produce different RNG streams.
#[test]
fn different_counters_produce_different_streams() {
    let seed = 42u64;
    let combined_0 = seed.wrapping_add(0).wrapping_mul(6_364_136_223_846_793_005);
    let combined_1 = seed.wrapping_add(1).wrapping_mul(6_364_136_223_846_793_005);

    let mut r1 = SmallRng::seed_from_u64(combined_0);
    let mut r2 = SmallRng::seed_from_u64(combined_1);
    let v1: u64 = r1.random();
    let v2: u64 = r2.random();

    assert_ne!(
        v1, v2,
        "Different counters should produce different streams"
    );
}

/// Verifies that different base seeds produce different RNG streams.
#[test]
fn different_seeds_produce_different_values() {
    let combined_a = 42u64
        .wrapping_add(0)
        .wrapping_mul(6_364_136_223_846_793_005);
    let combined_b = 99u64
        .wrapping_add(0)
        .wrapping_mul(6_364_136_223_846_793_005);

    let mut r1 = SmallRng::seed_from_u64(combined_a);
    let mut r2 = SmallRng::seed_from_u64(combined_b);
    let v1: u64 = r1.random();
    let v2: u64 = r2.random();

    assert_ne!(v1, v2, "Different seeds should produce different values");
}

/// Verifies that `set_seed(None)` causes `make_rng` to return an
/// entropy-seeded RNG (non-deterministic path). We can only test that it
/// doesn't panic; entropy values are inherently unpredictable.
#[test]
fn make_rng_without_seed_does_not_panic() {
    let _lock = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    rng::set_seed(None);
    let mut r = rng::make_rng();
    let _v: u64 = r.random();
}

/// Full integration test of `set_seed` + `make_rng` determinism.
#[test]
fn make_rng_with_seed_is_deterministic() {
    let _lock = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    rng::set_seed(Some(12345));
    let mut r1 = rng::make_rng();
    let mut r2 = rng::make_rng();
    let v1: f64 = r1.random();
    let v2: f64 = r2.random();

    // Reset and repeat -- should get the same values
    rng::set_seed(Some(12345));
    let mut r1b = rng::make_rng();
    let mut r2b = rng::make_rng();
    let v1b: f64 = r1b.random();
    let v2b: f64 = r2b.random();

    assert_eq!(v1, v1b, "First RNG should be deterministic");
    assert_eq!(v2, v2b, "Second RNG should be deterministic");

    // Clean up
    rng::set_seed(None);
}

/// The self-adaptive sigmas of one chromosome drift apart. Here and not with the other
/// mutation tests, because the mutation draws from the global seed.
#[test]
fn self_adaptive_sigma_spread_evolves() {
    let _lock = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    // All sigmas start equal. After many mutations the independent per-dimension local
    // noise (tau term) causes dimensions to diverge: some collapse toward sigma_min,
    // others grow large. The log-normal random walk has a constant median but growing
    // variance, so spread (max/min ratio >> 1) is virtually guaranteed after 200 steps
    // with tau = 0.5 (the ES default for n=8 is 1/sqrt(2n) ≈ 0.25, so 0.5 is aggressive).
    let mut c = RangeChromosome::<f64>::new();
    c.set_dna(Cow::Owned(
        (0..8)
            .map(|i| RangeGenotype::new(i, vec![(-10.0, 10.0)], 0.0))
            .collect(),
    ));
    c.set_strategy_params(vec![0.5; 8]);

    let tau = 0.5;
    let tau_prime = 0.5;
    let sigma_min = 1e-5;

    rng::set_seed(Some(1));
    for _ in 0..200 {
        let _ = self_adaptive_gaussian_mutation(&mut c, tau, tau_prime, sigma_min, None);
    }

    rng::set_seed(None);

    let sigmas = c.strategy_params();
    let final_max = sigmas.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let final_min = sigmas.iter().cloned().fold(f64::INFINITY, f64::min);

    // With 8 independent dimensions and 200 steps of log-normal evolution, the
    // spread between the highest and lowest sigma is virtually certain to exceed 10x.
    assert!(
        final_max > final_min * 10.0,
        "Sigma spread should have occurred across dimensions. Max={}, Min={}, All={:?}",
        final_max,
        final_min,
        sigmas
    );
    // sigma_min must always be enforced
    assert!(
        final_min >= sigma_min,
        "No sigma should drop below sigma_min={}. Got {}",
        sigma_min,
        final_min
    );
}

/// First 8 `u64` draws of a keyed stream.
fn stream_draws(seed: Option<u64>, generation: u64, index: u64) -> [u64; 8] {
    let mut r = rng::make_rng_stream(seed, generation, index);
    std::array::from_fn(|_| r.random::<u64>())
}

#[test]
fn make_rng_stream_same_arguments_same_draws() {
    assert_eq!(
        stream_draws(Some(42), 5, 9),
        stream_draws(Some(42), 5, 9),
        "same triple must give the same stream"
    );
}

#[test]
fn make_rng_stream_each_argument_changes_the_stream() {
    let base = stream_draws(Some(42), 5, 9);
    assert_ne!(base, stream_draws(Some(43), 5, 9), "seed");
    assert_ne!(base, stream_draws(Some(42), 6, 9), "generation");
    assert_ne!(base, stream_draws(Some(42), 5, 10), "index");
    assert_ne!(
        stream_draws(Some(42), 1, 0),
        stream_draws(Some(42), 0, 1),
        "(generation, index) must not be interchangeable"
    );
}

#[test]
fn make_rng_stream_accepts_full_u64_range() {
    // Seed 0 and u64::MAX against their neighbours.
    assert_ne!(stream_draws(Some(0), 0, 0), stream_draws(Some(1), 0, 0));
    assert_ne!(
        stream_draws(Some(u64::MAX), 0, 0),
        stream_draws(Some(u64::MAX - 1), 0, 0)
    );
    assert_ne!(
        stream_draws(Some(u64::MAX), 0, 0),
        stream_draws(Some(0), 0, 0),
        "wrap-around neighbours"
    );

    // Generation 0 and u64::MAX.
    assert_ne!(stream_draws(Some(7), 0, 0), stream_draws(Some(7), 1, 0));
    assert_ne!(
        stream_draws(Some(7), u64::MAX, 0),
        stream_draws(Some(7), u64::MAX - 1, 0)
    );
    assert_ne!(
        stream_draws(Some(7), u64::MAX, 0),
        stream_draws(Some(7), 0, 0)
    );

    // Index 0 and u64::MAX.
    assert_ne!(stream_draws(Some(7), 0, 0), stream_draws(Some(7), 0, 1));
    assert_ne!(
        stream_draws(Some(7), 0, u64::MAX),
        stream_draws(Some(7), 0, u64::MAX - 1)
    );
    assert_ne!(
        stream_draws(Some(7), 0, u64::MAX),
        stream_draws(Some(7), 0, 0)
    );
}

#[test]
fn make_rng_stream_grid_has_no_collisions() {
    let mut seen = std::collections::HashSet::new();
    for generation in 0..64u64 {
        for index in 0..64u64 {
            let first = rng::make_rng_stream(Some(42), generation, index).random::<u64>();
            assert!(
                seen.insert(first),
                "collision at generation {generation}, index {index}"
            );
        }
    }
    assert_eq!(seen.len(), 64 * 64);
}

#[test]
fn make_rng_stream_without_seed_is_not_reproducible() {
    assert_ne!(
        stream_draws(None, 0, 0),
        stream_draws(None, 0, 0),
        "two entropy-seeded streams should differ"
    );
}

/// `make_rng_stream(Some(7), 3, 12)` gives these values. They were captured at
/// commit 0820f71 (before the stream context of Phase 93) and must never change:
/// the v3.1.0 local search streams depend on them.
#[cfg(target_pointer_width = "64")]
#[test]
fn make_rng_stream_values_pinned() {
    let mut r = rng::make_rng_stream(Some(7), 3, 12);
    assert_eq!(r.random::<u64>(), 9967257126166011720);
    assert_eq!(r.random::<u64>(), 8475362192529627175);
}
