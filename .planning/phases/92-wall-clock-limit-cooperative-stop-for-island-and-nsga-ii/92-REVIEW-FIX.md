---
phase: 92-wall-clock-limit-cooperative-stop-for-island-and-nsga-ii
fixed_at: 2026-12-22T10:45:29Z
review_path: /Users/luis/PROYECTOS/genetic-algorithms/.planning/phases/92-wall-clock-limit-cooperative-stop-for-island-and-nsga-ii/92-REVIEW.md
iteration: 1
findings_in_scope: 7
fixed: 7
skipped: 0
status: all_fixed
---

# Phase 92: Code Review Fix Report

**Fixed at:** 2026-12-22
**Source review:** /Users/luis/PROYECTOS/genetic-algorithms/.planning/phases/92-wall-clock-limit-cooperative-stop-for-island-and-nsga-ii/92-REVIEW.md
**Iteration:** 1

**Summary:**
- Findings in scope: 7 (WR-01, IN-01 to IN-06)
- Fixed: 7
- Skipped: 0

All work and all gates ran in the main checkout on `milestone/v3.2.0`. No worktree was used for the fixes. The public API diff ran in a throwaway worktree, which was then removed and pruned. The mutation runs used a scratch copy of the source with its own target directory.

No library behaviour changed. The only code change is IN-06, which makes a module private. Runs without a limit or a callback are unchanged, and no golden, fingerprint, baseline or determinism pin was touched.

The five pre-existing defects at the end of 92-REVIEW.md were out of scope.

## Fixed Issues

### WR-01: The NSGA-II engines now honour a `max_duration_secs` they used to ignore

**Files modified:** `MIGRATION.md`, `CHANGELOG.md`
**Commit:** 6c787b5
**Applied fix:** The behaviour is unchanged (D-01). The MIGRATION section now covers all three engines and is titled "`IslandGa`, `Nsga2Ga` and `IslandNsga2Ga` now apply `max_duration_secs`". It says:
- **Who is affected:** `Nsga2Ga` and `IslandNsga2Ga` runs whose `ga_config` sets `max_duration_secs`, for example a configuration shared with a `Ga` run.
- **How to see it:** call `run_with_callback`, whose `RunOutcome` reports `TimeLimitReached` and `generations_evolved()`; `into_front()` gives the front `run()` would have returned. On `Nsga2Ga` the observer hook `on_nsga2_run_terminated` reports the same; `IslandNsga2Ga` has no observer.
- **How to keep the old behaviour:** remove the limit from the configuration passed to the engine (give the engine its own copy), or raise it.

The NSGA-II line moved out of "New and opt-in, no change needed", and "What to check after upgrading" now names the two NSGA-II engines. CHANGELOG marks the NSGA-II entry "Behaviour change".

### IN-01: `IslandGa::termination_cause()` rustdoc leaves out `CallbackRequested`

**Files modified:** `src/engines/island/mod.rs`
**Commit:** adc41d2
**Applied fix:** The rustdoc lists `GenerationLimitReached`, `FitnessTargetReached`, `TimeLimitReached` and `CallbackRequested` (only from `run_with_callback`). These are every cause the run loop assigns. `NotTerminated` is still documented for before the first run and after an error.

### IN-02: the overshoot bound leaves out initialisation and the final front build

**Files modified:** `src/engines/nsga2/mod.rs`, `src/engines/island/nsga2.rs`, `src/engines/island/mod.rs`, `CHANGELOG.md`, `docs/configuration.md`, `docs/engines.md`
**Commit:** 7d2c2a4
**Applied fix:** The code was re-read to confirm where each clock starts:
- `Nsga2Ga`: after the initial population is evaluated. Ranking happens inside the loop.
- `IslandNsga2Ga`: after the evaluation and the initial ranking of every island.
- `IslandGa`: after every island's initialisation, the same as `Ga`.

Every place that states the bound now says the same three things:
1. The clock starts at that point, so initialisation is not counted against the limit.
2. The check runs at the end of each generation, after that generation's callback, so the generations stop at most one generation after the limit.
3. A call takes the initialisation, the limit, up to one generation and the time to build the result. For `IslandNsga2Ga` that is the final merge and sort of all islands. For `Nsga2Ga` it is the extraction of the front, and for `IslandGa` the scan for the global best.

MIGRATION.md (WR-01) uses the same clock-start sentence.

### IN-03: `island_error_run_fires_no_end_hook` cannot catch a broken reset

**Files modified:** `tests/engines/island/test_island.rs`
**Commit:** 5bd63e5
**Applied fix:** The new test `island_error_run_after_a_successful_run_resets_the_accessors` first runs to `GenerationLimitReached` / 3. It then sets `island_config.num_islands = 0`, runs again and asserts `Err`, `NotTerminated` / 0, and no new observer event. The old test is kept.
**Proof by mutation (scratch copy):**

| Mutation | Failing test |
|----------|--------------|
| Reset moved below `self.validate()?` | `island_error_run_after_a_successful_run_resets_the_accessors` (line 600, the cause assertion) |
| Reset deleted | the new test and `island_accessors_reset_per_run` |

### IN-04: the `LogObserver` hook tests assert nothing

**Files modified:** `tests/observe/observer/test_composite_observer.rs`
**Commit:** 4aa1c71
**Applied fix:** No test in the crate captured log output from `LogObserver`. The closest pattern was `test_tracing_observer`, which bridges `log` into `tracing` through `tracing_log::LogTracer` and uses a scoped subscriber. The new helper `capture_log_output` reuses that bridge: it installs `LogTracer` (and ignores `AlreadySet`), then makes a `tracing_subscriber::fmt` subscriber writing to an in-memory buffer the default for the current thread only. Both dev-dependencies already existed, so nothing was added.

The two tests are renamed `log_observer_logs_island_run_terminated` and `log_observer_logs_nsga2_run_terminated`. They assert the target (`island_events` / `nsga2_events`) and the full message with cause and generation count. They still need the `logging` feature. The full `test_observe` binary passes with default features (50 tests) and with `--all-features` (116 tests), so the tests do not conflict with the tracing tests in the same binary.
**Proof by mutation (scratch copy):** deleting both overrides in `src/observe/observer/log.rs` made both tests fail (lines 594 and 711).

### IN-05: `island_nsga2_run_honours_the_time_limit` takes its bound from a different run

**Files modified:** `tests/engines/island/test_island_nsga2.rs`
**Commit:** dc87d22
**Applied fix:** The separate calibration run is gone. The bound is now relative to the shortest time a run that ignored the limit could take. Each island evaluates its 16 offspring one after another, and a 2 ms sleep never ends early. So 400 generations need at least 400 x 16 x 2 ms = 12.8 s, however busy the rayon pool is. The floor holds even more without `parallel`, where the islands also run one after another.

The test asserts `wall >= 1 s` and `wall < 12.8 s / 2 = 6.4 s`. That leaves more than 5 s for initialisation, the last generation and the final merge. The tighter "about one generation" bound stays covered by `island_nsga2_time_limit_bounded_overshoot`, which measures its own callback times.
**Proof by mutation (scratch copy):** with `RunClock::start(None)` in `IslandNsga2Ga::run_with_callback`, the test failed: "limit not honoured: wall 16.11s >= 6.4s".
**Robustness:** the whole `test_engines` binary passed 3 times in a row with `RAYON_NUM_THREADS=1 RUST_TEST_THREADS=16` (605 passed each time). The `island_nsga2` tests passed 3 times with `RAYON_NUM_THREADS=2 RUST_TEST_THREADS=2`.

### IN-06: `pub mod run_outcome` adds a second public path

**Files modified:** `src/engines/multi_objective/mod.rs`
**Commit:** 158b898
**Applied fix:** `src/engines/multi_objective/run_outcome.rs` does not exist at d6f53e9 (checked with `git show`), so the module was added in this phase and no released path is lost. `pub mod run_outcome;` became `mod run_outcome;`. The `pub use run_outcome::RunOutcome;` that every doc and example uses is kept. The rustdoc sidebar for `multi_objective` now lists only the `RunOutcome` struct, not the module. The public API diff against c886516 has no `run_outcome` path.

## Verification

Final tree 158b898. The tests, clippy, rustdoc, fmt and wasm32 checks ran in the main checkout. The public API diff ran in a throwaway worktree.

| Gate | Result |
|------|--------|
| `cargo test` | 1961 passed, 0 failed, 7 ignored |
| `cargo test --features serde` | 2034 passed, 0 failed, 7 ignored |
| `cargo test --all-features` | 2119 passed, 0 failed, 7 ignored |
| `cargo test --no-default-features` | 1938 passed, 0 failed, 7 ignored |
| `cargo clippy --all-targets --all-features` | no warnings |
| `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps` | clean |
| `cargo fmt --check` | clean |
| wasm32 `--lib` check on rustc 1.95 | passes |
| `cargo +nightly public-api diff c886516..HEAD --deny changed --deny removed` | exit 0: Removed (none), Changed (none), 98 added lines, none under `multi_objective::run_outcome` |
| `golden_tests`, `test_f64_fingerprint`, `test_local_search_baseline`, `test_run_control_determinism` | pass |
| Pinned files against 7882676 | no diff |

The flaky unseeded tests in `tests/operations/test_local_search.rs` did not fail in any run, so nothing was rerun.

---

_Fixed: 2026-12-22_
_Fixer: Claude (gsd-code-fixer)_
_Iteration: 1_
