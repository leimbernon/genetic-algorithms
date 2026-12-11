//! RNG — seedable random number generation for reproducible GA runs.
//!
//! This module provides a thread-local RNG seeding mechanism. When a seed is set
//! via [`set_seed`], subsequent calls to [`make_rng`] produce deterministic
//! [`SmallRng`] instances derived from that seed. When no seed is set, each call
//! returns a randomly-seeded `SmallRng` (equivalent to the previous `rand::rng()`
//! behaviour).
//!
//! # Reproducibility
//!
//! Two single-threaded runs with the same seed will produce identical results. In
//! multi-threaded (rayon) contexts, reproducibility additionally requires
//! deterministic work partitioning — typically achieved by fixing the rayon thread
//! pool size.
//!
//! # Usage
//!
//! ```
//! use genetic_algorithms::rng;
//!
//! rng::set_seed(Some(42));      // enable deterministic mode
//! let mut r = rng::make_rng();  // SmallRng seeded from 42 + counter
//!
//! rng::set_seed(None);          // revert to random seeding
//! ```

use rand::rngs::SmallRng;
use rand::SeedableRng;
use std::sync::atomic::{AtomicI64, AtomicU64, Ordering};

/// Global seed value. Negative means "no seed" (entropy-based).
/// Non-negative values are interpreted as `u64` seeds.
static SEED: AtomicI64 = AtomicI64::new(-1);

/// Global monotonic counter used to derive unique but deterministic seeds
/// from the base seed. Each call to [`make_rng`] increments this counter.
static COUNTER: AtomicU64 = AtomicU64::new(0);

/// Sets the RNG seed for the current thread.
///
/// - `Some(seed)`: subsequent [`make_rng`] calls on this thread return
///   deterministic `SmallRng` instances derived from `seed`.
/// - `None`: revert to entropy-based seeding (non-deterministic).
///
/// Also resets the global counter to zero so that repeated runs with the
/// same seed produce the same sequence.
///
/// # Examples
///
/// ```rust
/// use genetic_algorithms::rng;
///
/// // Enable deterministic mode
/// rng::set_seed(Some(42));
///
/// // Revert to entropy-based seeding
/// rng::set_seed(None);
/// ```
pub fn set_seed(seed: Option<u64>) {
    match seed {
        Some(s) => {
            SEED.store(s as i64, Ordering::Release);
            COUNTER.store(0, Ordering::Release);
        }
        None => {
            SEED.store(-1, Ordering::Release);
        }
    }
}

/// Creates a new [`SmallRng`].
///
/// When a seed has been set via [`set_seed`], the returned RNG is seeded
/// deterministically from `seed ⊕ counter` (where `counter` is a global
/// monotonically increasing value). This guarantees that every call site gets
/// a unique but reproducible stream.
///
/// When no seed is set, the RNG is seeded from operating-system entropy
/// (equivalent to the default `rand::rng()` behaviour).
///
/// # Examples
///
/// ```rust
/// use genetic_algorithms::rng;
///
/// rng::set_seed(Some(99));
/// let _rng = rng::make_rng(); // deterministic SmallRng
/// rng::set_seed(None); // restore entropy mode
/// ```
pub fn make_rng() -> SmallRng {
    let raw = SEED.load(Ordering::Acquire);
    if raw >= 0 {
        let base_seed = raw as u64;
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        // Combine base seed with counter via a simple mixing function
        // to avoid correlated streams.
        let combined = base_seed
            .wrapping_add(n)
            .wrapping_mul(6_364_136_223_846_793_005);
        SmallRng::seed_from_u64(combined)
    } else {
        SmallRng::from_os_rng()
    }
}

/// Creates a [`SmallRng`] for one `(seed, generation, index)` triple.
///
/// With `Some(seed)` the stream depends only on the three arguments: the same
/// triple always gives the same stream, and a different value in any one of
/// them gives a different stream. The full `u64` range is valid for all three,
/// and `(generation, index)` is not interchangeable with `(index, generation)`.
/// The global seed and counter used by [`make_rng`] are neither read nor
/// written, so the stream does not depend on call order or on thread
/// scheduling.
///
/// With `None` the stream comes from operating-system entropy and is not
/// reproducible.
///
/// `SmallRng` is a different algorithm on 32-bit targets, so the same triple
/// gives different streams on `wasm32` and on a 64-bit host.
///
/// This is not a source of secrets and must not be used for security purposes.
///
/// # Examples
///
/// ```rust
/// use genetic_algorithms::rng;
/// use rand::Rng;
///
/// let mut a = rng::make_rng_stream(Some(7), 3, 12);
/// let mut b = rng::make_rng_stream(Some(7), 3, 12);
/// assert_eq!(a.random::<u64>(), b.random::<u64>());
///
/// let mut c = rng::make_rng_stream(Some(7), 3, 13);
/// let mut d = rng::make_rng_stream(Some(7), 3, 12);
/// assert_ne!(c.random::<u64>(), d.random::<u64>());
/// ```
pub fn make_rng_stream(seed: Option<u64>, generation: u64, index: u64) -> SmallRng {
    match seed {
        Some(s) => {
            SmallRng::seed_from_u64(splitmix64(splitmix64(splitmix64(s) ^ generation) ^ index))
        }
        None => SmallRng::from_os_rng(),
    }
}

/// SplitMix64 finaliser. Wrapping integer arithmetic only.
fn splitmix64(z: u64) -> u64 {
    let mut z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

#[cfg(test)]
mod tests {
    use super::splitmix64;

    #[test]
    fn splitmix64_matches_reference() {
        assert_eq!(splitmix64(0), 0xe220a8397b1dcdaf);
    }
}
