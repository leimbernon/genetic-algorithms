---
phase: 87-pluggable-local-search-foundation
plan: 03
subsystem: operators
tags: [memetic, local-search, adapter, determinism, rayon, rust]

requires:
  - phase: 87-01
    provides: "memetic step extracted from both run loops; seeded baseline fingerprints"
  - phase: 87-02
    provides: "ChromosomeLocalSearch trait, LocalSearchContext, make_rng_stream"
provides:
  - "Ga::with_local_search_operator(Arc<dyn ChromosomeLocalSearch<U>>): custom operator wins over the enum, last registration wins"
  - "memetic::{select_candidates, refine_offspring, StepContext} and Ga::local_search_step: one clone-and-merge path for every operator"
  - "operations::local_search::adapter: concrete ChromosomeLocalSearch impls for LocalSearch, HillClimbingConfig, LegacyLocalSearch<T>; LocalSearchConfiguration::built_in_operator"
  - "tests/test_local_search_determinism.rs: seeded whole-run determinism on one thread (D-10 scope)"
affects: [87-04, 87-05, 87-06, 88, 89]

actuals:
  tokens: 8650
  tasks: 3
  commits: 3
plan_head_before: 98eba2208773c0e19ec6a83b7afd51113e0bf9b3
plan_head_after: 128579e2c01e4a290ca46f7a9ba8bba374506f85

tech-stack:
  added: []
  patterns:
    - "Parallel candidates each work on their own clone; results are collected in order and merged only after all succeed (all-or-nothing)"
    - "One keyed RNG stream per candidate: make_rng_stream(rng_seed, generation, offspring index)"
    - "Concrete adapter impls per type, never a blanket impl over LocalSearchOperator"

key-files:
  created:
    - src/operations/local_search/adapter.rs
    - tests/test_local_search_determinism.rs
  modified:
    - src/engines/ga/memetic.rs
    - src/engines/ga/mod.rs
    - src/operations/local_search.rs
    - src/operations.rs
    - tests/operations/test_local_search.rs

key-decisions:
  - "The old apply_local_search function is gone; the built-in enum runs through the same refine_offspring path via its adapter, and the adapter forwards to the legacy impl so the 8 fingerprints still match"
  - "First error is chosen by smallest offspring index among failures, without sorting candidates, so the make_rng() draw order that the fingerprints rely on is untouched"
  - "Ga::local_search_step needs only U: LinearChromosome (the plan's U::Gene: Debug bound was not required)"

requirements-completed: []

coverage:
  - id: D1
    description: "A user operator registered only with with_local_search_operator runs end to end on UniqueChromosome<i32> and under AllOffspring, BestN, Probabilistic and EveryNGenerations"
    requirement: LS-01
    verification:
      - kind: integration
        ref: "tests/operations/test_local_search.rs#contract_custom_operator_runs_end_to_end, contract_runs_under_every_strategy"
        status: pass
    human_judgment: false
  - id: D2
    description: "Each call gets its own RNG stream, the absolute generation and the configured ProblemSolving"
    requirement: LS-02
    verification:
      - kind: integration
        ref: "tests/operations/test_local_search.rs#contract_custom_operator_runs_end_to_end (max generation 4), contract_runs_under_every_strategy (EveryN max generation 3)"
        status: pass
    human_judgment: false
  - id: D3
    description: "Step is bit-identical at 1 and 4 threads; seeded whole runs identical on one thread; whole runs on several threads documented as not reproducible"
    requirement: LS-03
    verification:
      - kind: unit
        ref: "src/engines/ga/memetic.rs#step_identical_on_1_and_4_threads, step_repeated_on_same_input_is_identical"
        status: pass
      - kind: integration
        ref: "tests/test_local_search_determinism.rs#seeded_runs_are_identical_on_one_thread"
        status: pass
    human_judgment: false
  - id: D4
    description: "Lamarckian stores DNA and fitness; Baldwinian stores fitness only and leaves genes, age and strategy_params untouched"
    requirement: LS-04
    verification:
      - kind: unit
        ref: "src/engines/ga/memetic.rs#step_lamarckian_keeps_dna_and_fitness, step_baldwinian_keeps_original_dna"
        status: pass
    human_judgment: false
  - id: D5
    description: "Enum, HillClimbingConfig and LegacyLocalSearch each implement the contract through their own impl; enum fingerprints unchanged; operator precedence and error-order/no-partial-merge rules"
    requirement: LS-06
    verification:
      - kind: integration
        ref: "tests/operations/test_local_search.rs#contract_enum_and_legacy_adapters_run, contract_operator_beats_enum_in_both_call_orders, contract_last_registered_operator_wins; tests/test_local_search_baseline.rs"
        status: pass
      - kind: unit
        ref: "src/engines/ga/memetic.rs#step_returns_first_error_by_index_and_merges_nothing"
        status: pass
    human_judgment: false

duration: 40min
completed: 2026-12-11
status: complete
---

# Phase 87 Plan 03: Operators Run Inside Ga Summary

**`Ga::with_local_search_operator` plus one clone-and-merge step with a keyed RNG stream per candidate; the built-in enum now runs through the same path via concrete adapters, with all 8 baseline fingerprints unchanged**

## Performance

- **Duration:** about 40 min
- **Tasks:** 3
- **Files modified:** 7 (2 created)

## Accomplishments

- A user can implement `ChromosomeLocalSearch<U>` and register it with one builder call; it runs under every application strategy and both modes. The operator wins over `LocalSearchConfiguration.method` in either call order, and the last registration wins.
- `refine_offspring` refines each candidate on its own clone, collects results in order, returns the error of the smallest failing offspring index before merging anything, and only then writes back (Lamarckian: the clone; Baldwinian: only its fitness).
- `LocalSearch`, `HillClimbingConfig` and `LegacyLocalSearch<T>` each implement the contract directly. The first two forward to the legacy arithmetic, which is why the fingerprints still match.
- The determinism scope of D-10 is written into the `with_local_search_operator` rustdoc and the test module doc: the step is reproducible for any thread count, whole runs only on one thread.

## Task Commits

1. **Task 1 (tracer): custom operator inside Ga** - `c8ced7d` (feat)
2. **Task 2: adapters, single path, contract tests** - `909a7fc` (feat)
3. **Task 3: determinism tests** - `128579e` (test)

**Plan metadata:** not committed. `.planning/` is gitignored; recorded as skipped_gitignored.

## Verification Results

- Tracer: `contract_custom_operator_runs_end_to_end` ok; baseline test ok (no SKIPPED line); `cargo check --target wasm32-unknown-unknown --lib` ok (rustup toolchain); `cargo check --no-default-features --lib` ok (8 pre-existing warnings).
- Task 2: `cargo test --lib memetic` 6 passed; `test_operations test_local_search` 8 passed; `test_local_search_baseline` 1 passed; `test_engines local_search` 15 passed. `grep -c "fn apply_local_search"` = 0; the two legacy `impl LocalSearchOperator` blocks and the EXPECTED table are untouched (`local_search.rs` diff is the two `mod`/`pub use` lines only).
- Task 3: `memetic::tests::step_identical_on_1_and_4_threads` ok (also `--no-default-features --lib memetic`: 6 passed, the thread test is cfg-gated out); `test_local_search_determinism` 1 passed with and without default features; `git diff --quiet 0768d91 -- src/engines/ga/generation.rs` exits 0; the determinism file has exactly one `#[test]` and no `#[ignore]`.
- Full gate: `--lib` 17, `--doc` 300, `test_operations` 449 (1 ignored), `test_engines` 529 (4 ignored), `golden_tests` 4, all pass. `cargo clippy --all-targets --all-features`: no warning in files this plan touched. `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps` ok. The only `rayon::` line added under `src/` has a cfg directly above it.
- Mutation check (Task 3 acceptance): replacing `make_rng_stream(...)` with `make_rng()` in `refine_offspring` makes `step_identical_on_1_and_4_threads` fail (`left == right` assertion on the thread count; the 1-thread and 4-thread bit vectors differ). Reverted; the committed code uses `make_rng_stream`.

## Decisions Made

- Candidates are not sorted for the first-error rule; the smallest failing index is tracked while draining the ordered results (plan's flagged assumption).
- `local_search_step` is declared on `impl<U: LinearChromosome> Ga<U>` without the plan's extra `U::Gene: Debug` bound, since nothing in the step needs it.

## Deviations from Plan

None - plan executed exactly as written.

Notes (not deviations):
- Behaviour changes the plan asked for: an enum local search error (for example HillClimbing on a non-`Range<f64>` chromosome) now stops the run instead of being dropped, and a missing fitness function gives `GaError::ConfigurationError` instead of a panic. `contract_operator_beats_enum_in_both_call_orders` includes a control run showing the enum alone fails on permutations. The existing `test_engines local_search` tests and the golden tests still pass, so no existing suite relied on the dropped errors.
- `Ga`'s unused `LocalSearchOperator` import was removed (it became unused when `apply_local_search` was deleted).
- The ledger file `gsd-plan-head-before-87-03` was written after the first commit from `HEAD~1` (= `98eba22`), because the first commit had already happened; the value is the same.
- Commit trailers use the attribution named by the harness (Claude Sonnet 5.5).

## Issues Encountered

- macOS `sed -i` needs a suffix; one early `sed` edit failed harmlessly and was redone with Python. The `rtk` filter condenses cargo output, so raw results above come from `rtk proxy`.

## Known Stubs

None.

## Threat Flags

None. T-87-03 (parallel tampering) is mitigated and pinned by `step_returns_first_error_by_index_and_merges_nothing`; T-87-04 (timing-dependent results) by `step_identical_on_1_and_4_threads` plus the mutation check. No dependency added.

## Next Phase Readiness

- `LocalSearchContext::new(.., None, ..)` is built with no deadline in `refine_offspring`; Plan 04 supplies it through `StepContext`.
- The improvement count returned by operators is discarded (`.map(|_| individual)`); Phase 88 adds statistics.
- The enum adapters ignore the context and use the global `make_rng()`; Plan 06 replaces those two bodies. Any change there must keep the 8 fingerprints, or re-capture them deliberately as the baseline file explains.
- `HillClimbingConfig` stored in `LocalSearchConfiguration.hill_climbing` is still unused by the engine (pre-existing: the enum runs `HillClimbingConfig::default()`).
- LS-01 to LS-04 and LS-06 stay unchecked in REQUIREMENTS.md; later plans in the phase complete their remaining parts (deadline, enum context, docs).

## Self-Check: PASSED

- `src/operations/local_search/adapter.rs`, `tests/test_local_search_determinism.rs` present on disk.
- Commits `c8ced7d`, `909a7fc`, `128579e` are ancestors of HEAD; `git rev-list --count 98eba22..HEAD` = 3.

---
*Phase: 87-pluggable-local-search-foundation*
*Completed: 2026-12-11*
