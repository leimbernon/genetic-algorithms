//! RNG — seedable random number generation for reproducible GA runs.
//!
//! This module has three layers. Which one a call uses depends on where it is made.
//!
//! 1. **The legacy global seed and counter.** [`set_seed`] stores a seed in a
//!    process-global atomic and resets a process-global counter. Outside a seeded run
//!    of the engines named below, every [`make_rng`] call takes the next value of that
//!    counter, so the result depends on the order of the calls. Two single-threaded
//!    runs with the same seed give the same result; runs on several threads do not,
//!    because the counter is consumed in scheduling order. This layer is the only one
//!    a direct caller sees, and it behaves as it did in 3.1.
//! 2. **Per-run streams.** Inside a seeded run of `Ga`, `IslandGa`, `Nsga2Ga` or
//!    `IslandNsga2Ga`, [`make_rng`] draws from a stream keyed by what the work is: the
//!    seed, the engine, the generation, the stage and the index of the work item (the
//!    couple, the contestant, the individual or the island). The key does not depend on
//!    thread scheduling, so a seeded run gives the same result on any number of
//!    threads. Each of these engines still calls [`set_seed`] with its seed when a run
//!    starts, so code that runs outside a work item keeps the legacy behaviour.
//!    [`IslandGa::initialize`](crate::island::IslandGa::initialize) called on its own,
//!    before a run, is the exception: it opens the streams without calling [`set_seed`].
//! 3. **[`make_rng_stream`].** A stateless stream for one `(seed, generation, index)`
//!    triple. It reads and writes neither the global seed nor the counter.
//!
//! A user closure (fitness, repair, a batch evaluator) that calls [`make_rng`] while
//! the engine runs it inside a work item draws from that item's stream. That keeps a
//! seeded run reproducible even when the closure draws.
//!
//! A closure that runs inside a work item (fitness, repair, batch evaluator, local
//! search or custom operator) and starts its own rayon work is not covered. A draw
//! inside that rayon work can run on a thread that is not inside the item. Drawing
//! later is enough to be affected too, when other [`make_rng`] work shares the pool:
//! while the closure waits, its thread can pick up such a job, which then draws from
//! the stream of the item. rayon gives the engine no way to set the context of a job
//! it did not create. Run the other [`make_rng`] work in a rayon pool of its own.
//! That does not help draws inside the closure's own rayon work: keep that work
//! sequential, or give each of its jobs a generator from [`make_rng_stream`].
//!
//! # Reproducibility
//!
//! With a seed, the same result on any thread count needs the engine to key every
//! draw by what the work is. `Ga`, `IslandGa`, `Nsga2Ga` and `IslandNsga2Ga` do that
//! for their own draws. With no seed, every [`make_rng`] call of these engines draws
//! from operating-system entropy.
//!
//! `SmallRng` is a different algorithm on 32-bit targets, so `wasm32` and a 64-bit
//! host give different numbers for the same seed.
//!
//! This module is not a source of secrets and must not be used for security purposes.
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
use std::cell::Cell;
use std::marker::PhantomData;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

/// Global seed value, meaningful only while [`SEEDED`] is `true`. It keeps all
/// 64 bits, so every `u64` seed is valid.
static SEED: AtomicU64 = AtomicU64::new(0);

/// Whether a global seed is set. `false` means "no seed" (entropy-based).
static SEEDED: AtomicBool = AtomicBool::new(false);

/// Global monotonic counter used to derive unique but deterministic seeds
/// from the base seed. Each legacy call to [`make_rng`] increments this counter.
static COUNTER: AtomicU64 = AtomicU64::new(0);

// ─── Per-run stream context (crate-private) ───────────────────────────────────

/// Tag mixed into the run root, so a root never equals a `make_rng_stream` key.
const ROOT_TAG: u64 = 0x5254_0000_0000_0000;
/// Tag mixed into the key of one draw inside a stream.
const DRAW_TAG: u64 = 0x4457_0000_0000_0000;
/// Tag mixed into the base of a fork.
const FORK_TAG: u64 = 0x464B_0000_0000_0000;
/// Tag mixed into the key of one parallel work item.
const ITEM_TAG: u64 = 0x4954_0000_0000_0000;

/// Where `make_rng` takes its draws on the current thread.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Ctx {
    /// The legacy global seed and counter (3.1 behaviour).
    Legacy,
    /// Operating-system entropy: an unseeded run.
    Entropy,
    /// A keyed stream; `n` is the index of the next draw.
    Seeded { key: u64, n: u64 },
}

thread_local! {
    static CTX: Cell<Ctx> = const { Cell::new(Ctx::Legacy) };
}

/// Restores the previous stream context of the thread when it is dropped, also
/// while a panic unwinds. It is not `Send`: it must drop on the thread that made
/// it, or it would restore another thread's context.
///
/// Bind it to a named variable that lives to the end of the block (`_g`, `_item`,
/// `_fork`, `_run`). The bare underscore pattern drops it on the same line and
/// silently disables the stream.
#[must_use = "the stream context ends when the guard is dropped"]
pub(crate) struct StreamGuard {
    prev: Ctx,
    _not_send: PhantomData<*const ()>,
}

impl Drop for StreamGuard {
    fn drop(&mut self) {
        CTX.with(|c| c.set(self.prev));
    }
}

/// Sets the thread to `ctx` and returns the guard that restores the previous one.
fn enter(ctx: Ctx) -> StreamGuard {
    StreamGuard {
        prev: CTX.with(|c| c.replace(ctx)),
        _not_send: PhantomData,
    }
}

/// Puts the thread on the legacy path until the guard drops.
pub(crate) fn suspend() -> StreamGuard {
    enter(Ctx::Legacy)
}

/// What a fork hands to the work items of one parallel loop. It is `Copy`, `Send`
/// and `Sync`, so every rayon item can use it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum ItemStreams {
    /// A base key; each item derives its own stream from it and its index.
    Seeded(u64),
    /// Unseeded run: every item draws from entropy.
    Entropy,
    /// The fork was taken on the legacy path: items draw from the global counter.
    Legacy,
}

impl ItemStreams {
    /// Puts the thread on the stream of work item `index` until the guard drops.
    ///
    /// The context is always set explicitly, never inherited from the thread, so a
    /// job of another run that the thread picked up cannot leak its context in.
    pub(crate) fn enter(self, index: usize) -> StreamGuard {
        enter(match self {
            ItemStreams::Seeded(base) => Ctx::Seeded {
                key: stream_seed(base, index as u64, ITEM_TAG),
                n: 0,
            },
            ItemStreams::Entropy => Ctx::Entropy,
            ItemStreams::Legacy => Ctx::Legacy,
        })
    }
}

/// Takes one tick of the current context for a parallel loop, and puts the calling
/// thread on the legacy path until the guard drops.
///
/// While a rayon loop runs, the calling thread can execute jobs it did not create,
/// including jobs of another run on the same pool. With the caller on the legacy
/// path, a foreign job can only make the draws it made in 3.1.
///
/// On the legacy path a fork does not draw and hands out [`ItemStreams::Legacy`], so
/// engines that have no stream context keep their 3.1 draws.
pub(crate) fn fork() -> (ItemStreams, StreamGuard) {
    let (items, advanced) = CTX.with(|c| match c.get() {
        Ctx::Seeded { key, n } => (
            ItemStreams::Seeded(stream_seed(key, n, FORK_TAG)),
            Ctx::Seeded {
                key,
                n: n.wrapping_add(1),
            },
        ),
        Ctx::Entropy => (ItemStreams::Entropy, Ctx::Entropy),
        Ctx::Legacy => (ItemStreams::Legacy, Ctx::Legacy),
    });
    // The guard keeps the advanced context; the thread is on the legacy path until it drops.
    let guard = StreamGuard {
        prev: advanced,
        _not_send: PhantomData,
    };
    CTX.with(|c| c.set(Ctx::Legacy));
    (items, guard)
}

/// Identifies an engine in the run root, so two engines with the same seed never
/// share a stream. The values are at or above 2^63; `make_rng_stream` callers use
/// generations far below that, so the keys cannot meet.
#[repr(u64)]
#[derive(Clone, Copy)]
pub(crate) enum EngineTag {
    /// The single-population `Ga` engine.
    Ga = 0x8000_0000_0000_4741,
    /// The island model engine, `IslandGa`.
    IslandGa = 0x8000_0000_0000_4947,
    /// The NSGA-II engine, `Nsga2Ga`.
    Nsga2Ga = 0x8000_0000_0000_4e32,
    /// The island model NSGA-II engine, `IslandNsga2Ga`.
    IslandNsga2Ga = 0x8000_0000_0049_4e32,
}

/// Identifies a stage of a generation. The values are part of the seeded output: the
/// golden outputs pin them, and a value changes only with a deliberate re-pin.
#[repr(u64)]
#[derive(Clone, Copy)]
pub(crate) enum Stage {
    /// Initial population (and its repair). In `IslandGa` and the NSGA-II engines it
    /// also covers the evaluation of the initial population; the island engines use
    /// one item per island.
    Init = 1,
    /// Initial batch evaluation.
    InitBatch = 2,
    /// Initial scoring.
    InitScore = 3,
    /// Parent selection.
    Selection = 4,
    /// Crossover, mutation and offspring evaluation. In `Nsga2Ga` parent selection is
    /// included. In `IslandGa` and `IslandNsga2Ga` it covers one island's whole
    /// generation, parent selection included, with one item per island.
    Offspring = 5,
    /// Surrogate prescreening of the offspring.
    Surrogate = 6,
    /// Per-generation batch evaluation of the offspring.
    Batch = 7,
    /// Repair operator over the offspring.
    Repair = 8,
    /// Choice of the offspring that receive local search.
    LsPick = 9,
    /// The local search operator calls.
    LocalSearch = 10,
    /// The extension operator.
    Extension = 11,
    /// Regrowth of the population after an extension, and its rescoring.
    Regrowth = 12,
    /// Migrant choice and placement in `IslandGa`, with one generator per source island.
    Migration = 13,
}

/// The stateless root of the streams of one engine run. Keys are pure functions of
/// `(seed, engine, generation, stage, index, draw)`, so every run with the same seed
/// starts from the same keys.
#[derive(Clone, Copy)]
pub(crate) struct RunStreams {
    root: Option<u64>,
}

impl RunStreams {
    /// `Some(seed)` gives a seeded root; `None` gives an unseeded run (entropy).
    pub(crate) fn new(seed: Option<u64>, engine: EngineTag) -> Self {
        Self {
            root: seed.map(|s| stream_seed(s, engine as u64, ROOT_TAG)),
        }
    }

    /// Puts the thread on the stream of `(generation, stage)` until the guard drops.
    pub(crate) fn stage(&self, generation: usize, stage: Stage) -> StreamGuard {
        enter(match self.root {
            Some(r) => Ctx::Seeded {
                key: stream_seed(r, generation as u64, stage as u64),
                n: 0,
            },
            None => Ctx::Entropy,
        })
    }
}

/// Derives a stream key from a seed and two coordinates. [`make_rng_stream`] uses
/// the same arithmetic.
fn stream_seed(s: u64, a: u64, b: u64) -> u64 {
    splitmix64(splitmix64(splitmix64(s) ^ a) ^ b)
}

// ─── Public API ───────────────────────────────────────────────────────────────

/// Sets the global RNG seed used by the legacy [`make_rng`] path.
///
/// The seed and the counter are process-global, not per thread.
///
/// - `Some(seed)`: subsequent legacy [`make_rng`] calls return deterministic
///   `SmallRng` instances derived from `seed`.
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
            SEED.store(s, Ordering::Relaxed);
            COUNTER.store(0, Ordering::Relaxed);
            // Publishes `SEED` and `COUNTER` to readers that see the flag.
            SEEDED.store(true, Ordering::Release);
        }
        None => {
            SEEDED.store(false, Ordering::Release);
        }
    }
}

/// Creates a new [`SmallRng`].
///
/// Inside a seeded run of `Ga`, `IslandGa`, `Nsga2Ga` or `IslandNsga2Ga`, the
/// returned RNG is drawn from the stream of the current work item (a couple, a
/// contestant, an individual, an island, or the stage itself), so the result does
/// not depend on the thread that runs the item.
///
/// Outside a run, and in code that runs between stages, it behaves as before.
/// When a seed has been set via [`set_seed`], the returned RNG is seeded
/// deterministically from `seed ⊕ counter` (where `counter` is a global
/// monotonically increasing value). This guarantees that every call site gets
/// a unique but reproducible stream, as long as the calls happen in the same order.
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
    let ctx = CTX.with(|c| {
        let v = c.get();
        if let Ctx::Seeded { key, n } = v {
            c.set(Ctx::Seeded {
                key,
                n: n.wrapping_add(1),
            });
        }
        v
    });
    match ctx {
        Ctx::Seeded { key, n } => SmallRng::seed_from_u64(stream_seed(key, n, DRAW_TAG)),
        Ctx::Entropy => SmallRng::from_os_rng(),
        Ctx::Legacy => legacy_make_rng(),
    }
}

/// The 3.1 body of [`make_rng`]: the global seed and counter.
fn legacy_make_rng() -> SmallRng {
    if SEEDED.load(Ordering::Acquire) {
        let base_seed = SEED.load(Ordering::Relaxed);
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
        Some(s) => SmallRng::seed_from_u64(stream_seed(s, generation, index)),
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
    use super::*;
    use rand::Rng;

    /// The context of the current thread, read without touching the global seed.
    fn ctx_now() -> Ctx {
        CTX.get()
    }

    fn ga_streams(seed: u64) -> RunStreams {
        RunStreams::new(Some(seed), EngineTag::Ga)
    }

    #[test]
    fn splitmix64_matches_reference() {
        assert_eq!(splitmix64(0), 0xe220a8397b1dcdaf);
    }

    #[test]
    fn guard_restores_previous_context_in_order() {
        assert_eq!(ctx_now(), Ctx::Legacy);
        let outer = ga_streams(1).stage(0, Stage::Init);
        let outer_ctx = ctx_now();
        assert!(matches!(outer_ctx, Ctx::Seeded { n: 0, .. }));
        {
            let inner = suspend();
            assert_eq!(ctx_now(), Ctx::Legacy);
            {
                let _deep = ga_streams(2).stage(3, Stage::Selection);
                assert_ne!(ctx_now(), outer_ctx);
            }
            assert_eq!(ctx_now(), Ctx::Legacy);
            drop(inner);
        }
        assert_eq!(ctx_now(), outer_ctx);
        drop(outer);
        assert_eq!(ctx_now(), Ctx::Legacy);
    }

    #[test]
    fn guard_restores_context_during_panic_unwind() {
        let outer = ga_streams(5).stage(1, Stage::Offspring);
        let before = ctx_now();
        let caught = std::panic::catch_unwind(|| {
            let _inner = suspend();
            let _stage = RunStreams::new(None, EngineTag::Ga).stage(0, Stage::Init);
            assert_eq!(ctx_now(), Ctx::Entropy);
            panic!("unwind through the guards");
        });
        assert!(caught.is_err());
        assert_eq!(ctx_now(), before);
        drop(outer);
        assert_eq!(ctx_now(), Ctx::Legacy);
    }

    #[test]
    fn identical_stages_give_identical_fork_bases() {
        let first = {
            let _g = ga_streams(42).stage(7, Stage::Selection);
            let (items, _fork) = fork();
            items
        };
        let second = {
            let _g = ga_streams(42).stage(7, Stage::Selection);
            let (items, _fork) = fork();
            items
        };
        assert_eq!(first, second);
        assert!(matches!(first, ItemStreams::Seeded(_)));

        let other_stage = {
            let _g = ga_streams(42).stage(7, Stage::Offspring);
            fork().0
        };
        let other_generation = {
            let _g = ga_streams(42).stage(8, Stage::Selection);
            fork().0
        };
        let other_seed = {
            let _g = ga_streams(43).stage(7, Stage::Selection);
            fork().0
        };
        assert_ne!(first, other_stage);
        assert_ne!(first, other_generation);
        assert_ne!(first, other_seed);
    }

    #[test]
    fn fork_advances_stage_counter_and_suspends_the_thread() {
        let _g = ga_streams(9).stage(2, Stage::Selection);
        let Ctx::Seeded { key, n: 0 } = ctx_now() else {
            panic!("stage must enter a seeded context at draw 0");
        };
        let (a, fork_a) = fork();
        assert_eq!(ctx_now(), Ctx::Legacy, "thread is on the legacy path");
        drop(fork_a);
        assert_eq!(ctx_now(), Ctx::Seeded { key, n: 1 });
        let (b, fork_b) = fork();
        drop(fork_b);
        assert_eq!(ctx_now(), Ctx::Seeded { key, n: 2 });
        assert_ne!(a, b, "two forks of one stage give different bases");
    }

    #[test]
    fn item_streams_depend_only_on_the_index() {
        let _g = ga_streams(11).stage(0, Stage::Init);
        let (items, _fork) = fork();
        let draw = |index: usize| {
            let _item = items.enter(index);
            make_rng().random::<u64>()
        };
        let (a0, a1) = (draw(0), draw(1));
        let (b1, b0) = (draw(1), draw(0));
        assert_eq!((a0, a1), (b0, b1));
        assert_ne!(a0, a1);
    }

    #[test]
    fn draws_in_a_stream_are_reproducible_and_distinct() {
        let draws = |seed: u64| {
            let _g = ga_streams(seed).stage(4, Stage::Selection);
            [
                make_rng().random::<u64>(),
                make_rng().random::<u64>(),
                make_rng().random::<u64>(),
            ]
        };
        let a = draws(21);
        assert_eq!(a, draws(21));
        assert_ne!(a, draws(22));
        assert!(a[0] != a[1] && a[1] != a[2]);
    }

    #[test]
    fn legacy_fork_is_transparent() {
        assert_eq!(ctx_now(), Ctx::Legacy);
        let (items, fork_guard) = fork();
        assert_eq!(items, ItemStreams::Legacy);
        assert_eq!(ctx_now(), Ctx::Legacy);
        {
            let _item = items.enter(3);
            assert_eq!(ctx_now(), Ctx::Legacy);
        }
        drop(fork_guard);
        assert_eq!(ctx_now(), Ctx::Legacy);
    }

    #[test]
    fn item_enter_is_explicit_on_every_variant() {
        let _g = ga_streams(3).stage(0, Stage::Init);
        // Legacy items must not inherit the stage context.
        let _item = ItemStreams::Legacy.enter(0);
        assert_eq!(ctx_now(), Ctx::Legacy);
        drop(_item);
        let _item = ItemStreams::Entropy.enter(0);
        assert_eq!(ctx_now(), Ctx::Entropy);
    }

    #[test]
    fn unseeded_run_streams_use_entropy() {
        let streams = RunStreams::new(None, EngineTag::Ga);
        let _g = streams.stage(0, Stage::Init);
        assert_eq!(ctx_now(), Ctx::Entropy);
        let (items, _fork) = fork();
        assert_eq!(items, ItemStreams::Entropy);
        let _item = items.enter(5);
        assert_eq!(ctx_now(), Ctx::Entropy);
    }

    #[test]
    fn make_rng_stream_keeps_the_nested_splitmix_formula() {
        for (s, g, i) in [(7u64, 3u64, 12u64), (0, 0, 0), (u64::MAX, 1, u64::MAX)] {
            let mut expected =
                SmallRng::seed_from_u64(splitmix64(splitmix64(splitmix64(s) ^ g) ^ i));
            let mut actual = make_rng_stream(Some(s), g, i);
            assert_eq!(expected.random::<u64>(), actual.random::<u64>());
        }
    }

    #[test]
    fn engine_tags_give_distinct_roots() {
        let engines = [
            EngineTag::Ga,
            EngineTag::IslandGa,
            EngineTag::Nsga2Ga,
            EngineTag::IslandNsga2Ga,
        ]
        .map(|tag| RunStreams::new(Some(42), tag));
        let first_draw = |streams: RunStreams| {
            let _g = streams.stage(0, Stage::Init);
            make_rng().random::<u64>()
        };
        for (i, a) in engines.iter().enumerate() {
            for b in &engines[i + 1..] {
                assert_ne!(a.root, b.root);
                assert_ne!(first_draw(*a), first_draw(*b));
            }
        }
    }

    #[test]
    fn run_root_is_apart_from_local_search_keys() {
        let root = stream_seed(42, EngineTag::Ga as u64, ROOT_TAG);
        for g in 0..64u64 {
            for i in 0..64u64 {
                assert_ne!(stream_seed(42, g, i), root, "collision at ({g}, {i})");
            }
        }
    }
}
