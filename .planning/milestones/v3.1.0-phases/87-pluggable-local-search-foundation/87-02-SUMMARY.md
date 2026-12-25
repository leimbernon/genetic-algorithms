---
phase: 87-pluggable-local-search-foundation
plan: 02
subsystem: operators
tags: [memetic, local-search, trait, rng, rust]

requires:
  - phase: 87-01
    provides: "memetic::apply_local_search single call site; seeded baseline fingerprints"
provides:
  - "traits::ChromosomeLocalSearch<U>: object-safe operator trait with a running UniqueChromosome<i32> doctest"
  - "operations::LocalSearchContext (non_exhaustive): new, is_better, expired"
  - "rng::make_rng_stream(seed, generation, index): keyed SmallRng stream independent of the global counter"
affects: [87-03, 87-04, 87-05, 88, 89]

actuals:
  tokens: 11500
  tasks: 3
  commits: 3
plan_head_before: 8d0c7bae8a5d6072df1f0ed26e1c5b88080966cb
plan_head_after: 98eba2208773c0e19ec6a83b7afd51113e0bf9b3

tech-stack:
  added: []
  patterns:
    - "Chained splitmix64 (seed, then generation, then index) for keyed streams; non-commutative, wrapping integer arithmetic only"
    - "Deadline polling gated with cfg(not(target_arch = wasm32)); expired() is false on wasm32"

key-files:
  created:
    - src/operations/local_search/context.rs
    - tests/operations/test_local_search.rs
  modified:
    - src/traits/operators.rs
    - src/traits.rs
    - src/operations/local_search.rs
    - src/operations.rs
    - tests/test_operations.rs
    - src/rng.rs
    - tests/test_rng.rs

key-decisions:
  - "FixedFitness is minimisation in LocalSearchContext::is_better (RESEARCH A1, flagged assumption, not confirmed by the user)"
  - "ChromosomeLocalSearch is not added to the prelude, to avoid an `improve` ambiguity with LocalSearchOperator"

requirements-completed: []

coverage:
  - id: D1
    description: "User-written operator for UniqueChromosome<i32> runs through &dyn ChromosomeLocalSearch and improves the individual, using public API only"
    requirement: LS-01
    verification:
      - kind: doctest
        ref: "src/traits/operators.rs ChromosomeLocalSearch (line 309)"
        status: pass
    human_judgment: false
  - id: D2
    description: "Context direction, NaN and deadline rules; trait object is Send + Sync"
    requirement: LS-02
    verification:
      - kind: unit
        ref: "tests/operations/test_local_search.rs#context_is_better_follows_direction, context_expired, contract_types_are_object_safe_and_send_sync"
        status: pass
    human_judgment: false
  - id: D3
    description: "Keyed RNG stream: full u64 range, neighbours differ, 64x64 grid collision free, splitmix64 reference value"
    requirement: LS-03
    verification:
      - kind: unit
        ref: "tests/test_rng.rs#make_rng_stream_* (5 tests); src/rng.rs#splitmix64_matches_reference; doctest make_rng_stream"
        status: pass
    human_judgment: false

duration: 15min
completed: 2026-12-11
status: complete
---

# Phase 87 Plan 02: Operator Contract Summary

**Object-safe `ChromosomeLocalSearch<U>` trait, `#[non_exhaustive]` `LocalSearchContext` with direction-aware `is_better` and wasm-safe `expired`, and a collision-free `make_rng_stream` keyed by seed, generation and index**

## Performance

- **Duration:** about 15 min
- **Tasks:** 3
- **Files modified:** 9 (2 created)

## Accomplishments

- A user can write an operator, call it as `&dyn ChromosomeLocalSearch<U>` and test it without a `Ga`; the trait rustdoc holds a running swap operator for a reversed permutation of 0..8.
- Context rules are pinned: strict comparison per direction, NaN on either side gives false, no deadline gives `expired() == false`.
- `make_rng_stream` never reads or writes the global seed or counter. Tests compare raw `u64` draws, so no tolerance enters the contract.

## Task Commits

1. **Task 1 (tracer): trait and context** - `4ac7d12` (feat)
2. **Task 2: deadline helper and context tests** - `c54603a` (feat)
3. **Task 3: keyed RNG streams** - `98eba22` (feat)

**Plan metadata:** not committed. `.planning/` is gitignored; recorded as skipped_gitignored.

## Verification Results

- `cargo test --doc ChromosomeLocalSearch`: 1 passed. `cargo test --doc make_rng_stream`: 1 passed.
- `cargo test --test test_operations test_local_search`: 3 passed.
- `cargo test --test test_rng make_rng_stream`: 5 passed; `--no-default-features --test test_rng`: 9 passed, 1 ignored.
- `cargo test --lib splitmix64`: 1 passed.
- Full gate: `--lib` 10, `--doc` 300, `test_operations` 444 (1 ignored), `test_rng` 9, `test_local_search_baseline` 1; all pass, baseline fingerprints unchanged.
- `cargo check --no-default-features --lib` ok (8 pre-existing warnings); wasm32 check ok (rustup toolchain); `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps` ok.
- `cargo clippy --all-targets --all-features`: no warning in files this plan touched.
- Acceptance greps: `pub trait ChromosomeLocalSearch` 1, `ChromosomeLocalSearch` in traits.rs 1, `mod test_local_search;` 1, `pub fn make_rng_stream` 1. Legacy `impl LocalSearchOperator` blocks, `make_rng` and `set_seed` untouched (diff is additions only).

## Decisions Made

None beyond the plan.

## Deviations from Plan

None - plan executed exactly as written.

Notes (not deviations): the plan names `RangeChromosome<f64>`; the type is `chromosomes::Range<f64>` (aliased as `RangeChromosome` only in lib docs), so the contract test uses `Range<f64>`. Commit trailers use the attribution named by the harness (Claude Sonnet 5.5) rather than the "Opus 5.5" line in the executor brief; Plan 01 commits carry the Opus line.

## Issues Encountered

- The `rtk` output filter condenses cargo output to lines like `5 passed`, so the plan's `awk '/[1-9][0-9]* passed/'` gate still matches, but a trailing `grep "^test "` does not. Results above come from the condensed lines and from the raw run of the three Task 2 tests.

## Known Stubs

None.

## Threat Flags

None. T-87-06 (accept) is met: the `make_rng_stream` rustdoc says it is not for security use. No dependency added.

## Next Phase Readiness

- Plan 03 builds `LocalSearchContext::new(&mut rng, generation, deadline, problem_solving)` with `rng::make_rng_stream(configuration.rng_seed, generation as u64, index as u64)` per candidate, and replaces the body of `memetic::apply_local_search`.
- `ChromosomeLocalSearch` is not in the prelude. Import it from `traits`.
- LS-01, LS-02 and LS-03 stay unchecked in REQUIREMENTS.md: the registration on `Ga` and the thread-count-independent step land in later plans.

## Self-Check: PASSED

- `src/operations/local_search/context.rs`, `tests/operations/test_local_search.rs` present on disk.
- Commits `4ac7d12`, `c54603a`, `98eba22` are ancestors of HEAD; `git rev-list --count 8d0c7ba..HEAD` = 3.

---
*Phase: 87-pluggable-local-search-foundation*
*Completed: 2026-12-11*
