---
phase: 92-wall-clock-limit-cooperative-stop-for-island-and-nsga-ii
reviewed: 2026-12-22T10:33:13Z
depth: standard
files_reviewed: 15
files_reviewed_list:
  - src/engines/run_control.rs
  - src/engines/island/mod.rs
  - src/engines/nsga2/mod.rs
  - src/engines/island/nsga2.rs
  - src/engines/multi_objective/mod.rs
  - src/engines/multi_objective/run_outcome.rs
  - src/lib.rs
  - src/observe/observer/mod.rs
  - src/observe/observer/composite.rs
  - src/observe/observer/log.rs
  - tests/test_run_control_determinism.rs
  - tests/engines/island/test_island.rs
  - tests/engines/island/test_island_nsga2.rs
  - tests/engines/nsga2/test_nsga2.rs
  - tests/observe/observer/test_composite_observer.rs
findings:
  critical: 0
  warning: 1
  info: 6
  total: 7
  necessity: 0
status: issues_found
---

# Phase 92: Code Review Report

**Reviewed:** 2026-12-22T10:33:13Z
**Depth:** standard, with cross-file tracing of the three run loops against `Ga::run_with_callback`
**Files Reviewed:** 15 source/test files, plus the doc claims in CHANGELOG.md, MIGRATION.md, README.md and docs/
**Status:** issues_found

## Summary

I compared the three new run loops (`IslandGa`, `Nsga2Ga`, `IslandNsga2Ga`) with `Ga::run_with_callback` (`src/engines/ga/mod.rs:1361-2190`) and checked them against D-01 to D-07. I found no defect in the run-control logic. These items checked out, by reading the code and with a throwaway crate in `/private/tmp/claude-501/s/275830219659/scratchpad/p92`:

- **Exit paths.** Every exit was traced: the old early fitness-target return (now a `break`), callback `Break` (including at generation 0), time limit, generation limit, `max_generations == 0`, and errors before and inside the loop. Each `Ok` path fires `on_island_run_end(0)` once, then `on_island_run_terminated` once with the real cause. `Nsga2Ga` fires `on_nsga2_run_terminated` once, after every per-generation hook. No hook fires on `Err`, as documented.
- **Generation count and cause.** Scratch run on IslandGa: Break at generation 0 gives `CallbackRequested, 1`. An error after a successful run gives `NotTerminated, 0`, so the reset runs before `validate()`. Zero generations gives `GenerationLimitReached, 0`.
- **Limit values.** NaN, `+inf` and `f64::MAX` never fire. `-0.0`, `-inf` and `1e-300` stop after generation 1. This matches `Ga`'s `>=` comparison.
- **Callback cadence.** A cadence of 0 never calls the callback and 1 calls it every generation. The counter only advances when a callback is given, which matches `Ga`. With no callback the only extra cost is one `Instant::now()` per run; with no limit, `expired()` never reads the clock.
- **Clock start.** The clock starts after initialisation and the initial evaluation or ranking in all three engines, like `Ga`, so D-02 holds. IN-02 covers the docs.
- **Nsga2Ga front slice.** After `sort_by(rank asc, crowding desc)` and `truncate(pop_size)`, the rank-0 prefix is exactly the non-dominated set of the surviving population. If rank 0 overflows `pop_size`, everything that survives is rank 0. Otherwise every surviving rank ≥ 1 individual is dominated by a rank-0 survivor. It is also the same set, in the same order, as the final `filter(rank == 0)`.
- **IslandNsga2Ga front.** `global_pareto_front()` is built only inside `cadence.due()`. It takes `&self` and uses no RNG, so an always-continue callback cannot change seeded output. The determinism pins confirm this.
- **Builds.** `cargo check --target wasm32-unknown-unknown --lib` passes on the 1.95 toolchain. `cargo check --no-default-features` adds no new warnings in the touched files.
- **Tests.** The new tests pass. The whole `test_engines` binary passed 3 times each with `RAYON_NUM_THREADS=2 RUST_TEST_THREADS=2` and with `RAYON_NUM_THREADS=1 RUST_TEST_THREADS=16`.

What I found is one undocumented behaviour change for the two NSGA-II engines, gaps where docs or rustdoc do not match the code, and some tests that cannot fail. Defects older than this phase are listed separately at the end.

## Narrative Findings (AI reviewer)

## Warnings

### WR-01: The NSGA-II engines now honour a `max_duration_secs` they used to ignore, and the migration notes call this "opt-in, no change needed"

**File:** `MIGRATION.md:924`, `MIGRATION.md:930-932`, `CHANGELOG.md:33` (code: `src/engines/nsga2/mod.rs:382`, `src/engines/island/nsga2.rs:437`)
**Issue:** At d6f53e9, neither `src/engines/nsga2/mod.rs` nor `src/engines/island/nsga2.rs` read `max_duration_secs` (0 references; checked with `git show`). Both now apply `ga_config.max_duration_secs()` on every `run()`.

Here is how it fails. A user builds one `GaConfiguration` with `.with_max_duration_secs(5.0)` for a `Ga` run and reuses it as the `ga_config` of an `Nsga2Ga` or `IslandNsga2Ga`. Before 3.2.0 the NSGA-II run used every generation. After the upgrade it stops at about 5 s. `run()` still returns `Ok`, the front is less converged, and `run()` has no signal that the run was cut short. Only `run_with_callback` exposes the cause.

`cargo public-api` cannot catch this. The docs treat the change as one that only affects `IslandGa`:
- MIGRATION.md has a "Who is affected" section for `IslandGa` only.
- MIGRATION.md lists "A limit set on the `GaConfiguration` you pass to these engines is honoured too" under **"New and opt-in, no change needed"**.
- "What to check after upgrading" names only `IslandGa`.
- CHANGELOG line 32 marks the `IslandGa` change "Behaviour change"; line 33, the NSGA-II entry, does not.

This is the same kind of change as the one documented for `IslandGa`, and it is undocumented here, in a minor release.

**Fix:** Document it with the same weight as the `IslandGa` change. D-01 is locked, so the code stays.
```markdown
## `IslandGa`, `Nsga2Ga` and `IslandNsga2Ga` now apply `max_duration_secs`

**Who is affected:** ... and `Nsga2Ga` / `IslandNsga2Ga` runs whose `ga_config` (the
`GaConfiguration` passed to `new`) sets `max_duration_secs`. These engines ignored it
until now; `run()` now stops at the first generation boundary after the limit.

What to check after upgrading:
- `IslandGa` runs that set `max_duration_secs` on the first island configuration.
- `Nsga2Ga` / `IslandNsga2Ga` runs whose `GaConfiguration` sets `max_duration_secs`
  (for example a configuration shared with a `Ga` run).
```
Also add "Behaviour change: a limit already set on the `GaConfiguration` used to be ignored and now stops the run" to CHANGELOG.md:33.

## Info

### IN-01: The rustdoc of `IslandGa::termination_cause()` leaves out `CallbackRequested`

**File:** `src/engines/island/mod.rs:439-444`
**Issue:** The doc says the method "Returns why the last run stopped: `GenerationLimitReached`, `FitnessTargetReached` or `TimeLimitReached`". `run_with_callback` sets `TerminationCause::CallbackRequested` (`src/engines/island/mod.rs:598`), and tests `island_break_at_generation_k` and `island_accessors_reset_per_run` assert it. `docs/engines.md` lists all four causes, so the rustdoc and the guide disagree.
**Fix:** List all four causes: "`GenerationLimitReached`, `FitnessTargetReached`, `TimeLimitReached` or `CallbackRequested` (from `run_with_callback`)".

### IN-02: "Overshoots the limit by at most one generation" leaves out initialisation and the final front build

**File:** `src/engines/nsga2/mod.rs:201-209`, `src/engines/island/nsga2.rs:147-155`, `CHANGELOG.md:32`, `docs/configuration.md` (new paragraph), `docs/engines.md` (both Run control sections)
**Issue:** The clock starts after population initialisation and evaluation: `src/engines/island/mod.rs:584`, `src/engines/nsga2/mod.rs:382`, and `src/engines/island/nsga2.rs:437`, which also comes after the initial ranking of every island. D-02 requires this and it matches `Ga`. The final `global_pareto_front()` merge and re-sort in `IslandNsga2Ga` also runs after the last check.

From the caller's side, `run()` takes initialisation + limit + up to one generation + the final front build. Every doc says only "overshoots the limit by at most one generation". GitHub #300 asks for a hard wall-clock budget. If evaluating the initial population costs as much as several generations (common with an expensive fitness, because initialisation evaluates the whole population), the overshoot callers see is larger than the bound the docs state. No doc says where the clock starts.
**Fix:** Keep the behaviour and add one sentence everywhere the bound appears: "The clock starts once the initial population has been evaluated (as in `Ga`), so initialisation time is not counted against the limit."

### IN-03: `island_error_run_fires_no_end_hook` cannot catch a broken reset

**File:** `tests/engines/island/test_island.rs:570-582`
**Issue:** The test checks `NotTerminated` / `0` after a failed run, but on a fresh engine those are already the constructor values (`src/engines/island/mod.rs:217-218`). If the reset at `src/engines/island/mod.rs:568-569` were moved below `self.validate()?` or deleted, the test would still pass. Then the rustdoc promise ("`NotTerminated` ... when a run returned an error") would fail silently after a successful run. The scratch run confirms the current code is correct; the test does not protect it.
**Fix:** Run once successfully, then make the configuration invalid, run again, and assert the reset:
```rust
let mut ga = island_engine(vec![island_cfg(3)], 0, &rec);
ga.run().unwrap();
assert_eq!(ga.termination_cause(), TerminationCause::GenerationLimitReached);
ga.island_config.num_islands = 0;
assert!(ga.run().is_err());
assert_eq!(ga.termination_cause(), TerminationCause::NotTerminated);
assert_eq!(ga.generations_evolved(), 0);
```

### IN-04: The `LogObserver` hook tests assert nothing

**File:** `tests/observe/observer/test_composite_observer.rs:548-556`, `tests/observe/observer/test_composite_observer.rs:657-665`
**Issue:** `log_observer_island_run_terminated_returns` and `log_observer_nsga2_run_terminated_returns` only call the hook. They would still pass if the overrides in `src/observe/observer/log.rs:218-220` and `:239-241` were deleted and the empty trait defaults ran instead. So the CHANGELOG/observer.md claim "`LogObserver` logs them" has no test behind it.
**Fix:** Capture the output with a test logger (or the capture pattern other LogObserver tests use, if there is one) and assert the `island_events` / `nsga2_events` record. Otherwise rename the tests to say they only check that the call compiles and does not panic.

### IN-05: `island_nsga2_run_honours_the_time_limit` takes its bound from a different run

**File:** `tests/engines/island/test_island_nsga2.rs:331-348`
**Issue:** The other three time-limit tests take their bound from the measured run itself (`first` + `2 * longest_gap`). This one times a separate 2-generation calibration run and allows `1 s + 2 * t2 + 500 ms`. The fitness sleeps 2 ms inside rayon workers, and the binary runs about 600 tests concurrently on the shared global pool. If that pool is busier during the measured run than during the calibration run, the measured run's initialisation and last generation can exceed `2 * t2 + 0.5 s` and the test fails spuriously. Three runs each under `RAYON_NUM_THREADS=1/2` did not reproduce it, so this is a robustness note, not a confirmed flake.
**Fix:** Measure the real run directly. For example, have `SleepyChromosome::calculate_fitness` push `Instant::now()` into a `static Mutex<Vec<Instant>>`, take `longest_gap` from those times, and use the same formula as the sibling tests.

### IN-06: `pub mod run_outcome` adds a second, permanent public path

**File:** `src/engines/multi_objective/mod.rs:52-54`
**Issue:** `pub mod run_outcome;` plus `pub use run_outcome::RunOutcome;` make both `multi_objective::RunOutcome` and `multi_objective::run_outcome::RunOutcome` public. Every doc and example uses only the first. The module path is API surface that would take a major release to remove later.
**Fix:** Make the module private (`mod run_outcome;`) and keep only the `pub use`. Otherwise, record that the extra path is intended.

## Pre-existing (not introduced by Phase 92)

1. **`Ga` never resets `termination_cause` between runs. Confirmed.** No code path sets `self.termination_cause` back to `NotTerminated` (`src/engines/ga/mod.rs:313`, `:2169`). A scratch run did `run_with_callback` with `Break` and then a plain `run()` that used all 5 generations. The second run still reported `CallbackRequested`. `on_run_end` also receives the stale cause, and the final `GenerationLimitReached` callback (`:2176-2189`) is skipped. Phase 92's `IslandGa` resets correctly, so the new engines are now more correct than `Ga`. This is worth a fix issue.
2. **`IslandGa` checks the fitness target differently from `Ga`.** `IslandGa` stops only when `|best - target| < 1e-10` (`src/engines/island/mod.rs:607-609`). For Maximization, `Ga` stops when `fitness >= target` (`src/engines/ga/stopping.rs:40`). A maximisation `IslandGa` run whose best jumps past the target (for example target 9.5 with an integer fitness) never reports the new `FitnessTargetReached` and ends with `GenerationLimitReached`.
3. **The island engines seed the RNG after initialising the islands.** This affects `IslandGa` and `IslandNsga2Ga`. It is already noted for Phase 94.
4. **The NSGA-II environmental-selection comparator is not a total order when crowding distance is NaN.** The code uses `partial_cmp(..).unwrap_or(Equal)` at `src/engines/nsga2/mod.rs:476-480`. This only happens with NaN objectives. The Rust standard sorts may then produce an unspecified order or panic. The new `partition_point(rank == 0)` assumes the population is sorted by rank; the old `filter` does not. Unverified. Rank is the primary key, so in practice the rank order should hold.
5. **`cargo check --no-default-features` warns about an unused `island_idx`** at `src/engines/island/nsga2.rs:250`. The warning was there before this phase.

---

_Reviewed: 2026-12-22T10:33:13Z_
_Reviewer: Claude (gsd-code-reviewer)_
_Depth: standard_
