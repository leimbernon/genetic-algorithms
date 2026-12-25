---
phase: 92-wall-clock-limit-cooperative-stop-for-island-and-nsga-ii
plan: 01
subsystem: engines
tags: [island-model, run-control, wall-clock-limit, callback, observer, wasm32]

requires:
  - phase: 91-constraint-handling-after-generation-0
    provides: clean base at c886516 (no shared files)
provides:
  - "crate-private run_control module: RunClock (wasm32-gated wall-clock limit) and CallbackCadence (Ga's callback schedule), reused by 92-02"
  - "IslandGa wall-clock limit from the first island config's max_duration_secs (TimeLimitReached)"
  - "IslandGa::run_with_callback(callback, generations_to_callback); run() delegates to it"
  - "IslandGa::generations_evolved() and termination_cause()"
  - "IslandGaObserver::on_island_run_terminated(cause, generations_evolved) with composite and log forwarding"
  - "tests/test_run_control_determinism.rs: c886516 seeded pins of IslandGa, Nsga2Ga and IslandNsga2Ga"
affects: [92-02, 92-03, 94-island-and-nsga2-rng]

actuals:
  tokens: 11900
  tasks: 3
  commits: 7

tech-stack:
  added: []
  patterns:
    - "all clock reads live in src/engines/run_control.rs behind the wasm32 cfg; engine files hold no timing code"
    - "single exit in the island run loop: every stop is a break, then on_island_run_end(0), then on_island_run_terminated"
    - "determinism pins in a one-test binary on a one-thread pool, recorded in a detached base worktree"

key-files:
  created:
    - src/engines/run_control.rs
    - tests/test_run_control_determinism.rs
  modified:
    - src/engines/island/mod.rs
    - src/lib.rs
    - src/observe/observer/mod.rs
    - src/observe/observer/composite.rs
    - src/observe/observer/log.rs
    - tests/engines/island/test_island.rs
    - tests/observe/observer/test_composite_observer.rs

key-decisions:
  - "Check order inside a generation is callback, fitness target, time limit, then migration (Ga's order), so a coinciding Break reports CallbackRequested; a stop at any of the three skips that generation's migration"
  - "No final callback call when another criterion stops the run (the callback receives no cause); the cause is read from termination_cause()"
  - "Hook named on_island_run_terminated so it cannot clash with GaObserver::on_run_end or the NSGA-II hook of 92-02"
  - "The c886516 pins hold for both the parallel and the sequential build, so one constant set is used"

patterns-established:
  - "RunClock::start(limit) right before on_island_run_start; clock.expired() at each generation boundary"
  - "CallbackCadence::due() mirrors Ga: due every N calls, never when N is 0"

requirements-completed: []  # RUN-01, RUN-04 are done for IslandGa, RUN-06, RUN-07 partly; ready-ids blocks all four until 92-02 and 92-03 finish, and 92-03 marks them

coverage:
  - id: D1
    description: "IslandGa stops at the first generation boundary after the first config's max_duration_secs and reports TimeLimitReached; wasm32 ignores the limit"
    requirement: RUN-01
    verification:
      - kind: integration
        ref: "tests/engines/island/test_island.rs#island_time_limit_bounded_overshoot"
        status: pass
      - kind: integration
        ref: "tests/engines/island/test_island.rs#island_time_limit_comes_from_the_first_config"
        status: pass
      - kind: command
        ref: "RUSTC=$(rustup which --toolchain 1.95 rustc) rustup run 1.95 cargo check --target wasm32-unknown-unknown --lib"
        status: pass
    human_judgment: false
  - id: D2
    description: "IslandGa::run_with_callback: Break stops before the next generation and its migration; a callback that always continues equals run()"
    requirement: RUN-04
    verification:
      - kind: integration
        ref: "tests/engines/island/test_island.rs#island_break_at_generation_k"
        status: pass
      - kind: integration
        ref: "tests/test_run_control_determinism.rs#seeded_output_is_unchanged_by_run_control"
        status: pass
    human_judgment: false
  - id: D3
    description: "generations_evolved() and termination_cause() report the real values on every exit path and reset per run"
    requirement: RUN-06
    verification:
      - kind: integration
        ref: "tests/engines/island/test_island.rs#island_accessors_reset_per_run"
        status: pass
      - kind: integration
        ref: "tests/engines/island/test_island.rs#island_fitness_target_cause"
        status: pass
    human_judgment: false
  - id: D4
    description: "on_island_run_terminated fires once after on_island_run_end on every Ok exit; composite forwards it in insertion order; existing hooks keep order"
    requirement: RUN-07
    verification:
      - kind: integration
        ref: "tests/observe/observer/test_composite_observer.rs#composite_forwards_island_run_terminated"
        status: pass
      - kind: integration
        ref: "tests/engines/island/test_island.rs#island_cause_precedence_follows_ga"
        status: pass
    human_judgment: false

duration: 7min
completed: 2026-12-22
status: complete
plan_head_before: d6f53e950cd5dde0864b3a3bae5c2a6346822391
plan_head_after: a2eaa4f44980ab5f76bd79f954ae8ee621c4f505
commits: 7
---

# Phase 92 Plan 01: IslandGa wall-clock limit, cooperative stop and run-end hook Summary

**IslandGa now stops on the first island config's `max_duration_secs` and on `run_with_callback`'s `ControlFlow::Break`, reports the real cause and generation count through two accessors and a new `on_island_run_terminated` hook, with a wasm32-gated `RunClock` and seeded output unchanged from c886516.**

## Performance

- **Duration:** about 7 min of wall time
- **Started:** 2026-12-22T10:00:34Z
- **Completed:** 2026-12-22T10:07:00Z
- **Tasks:** 3 (1 tracer, 2 auto, all TDD)
- **Files modified:** 9 (2 new)

## Accomplishments

- `src/engines/run_control.rs` (new, crate-private): `RunClock` is the only clock reader, with the `Instant` import and fields behind `#[cfg(not(target_arch = "wasm32"))]`; on wasm32 it logs the warning `Ga` logs and never expires. `CallbackCadence` copies `Ga`'s schedule (due every N, never at 0). Both are shared with the NSGA-II engines in 92-02.
- `IslandGa::run()` became a one-line delegate to `run_with_callback(None, 0)`; the loop has a single exit that fires `on_island_run_end(0)` then `on_island_run_terminated(cause, generations)`.
- Check order per generation: callback, fitness target, time limit, migration. A stop skips that generation's migration. The global best for the callback is built only when a call is due.
- `generations_evolved()` and `termination_cause()` reset at the very start of every run (before validation) and read 0 / `NotTerminated` before the first run and after a run that returned `Err`.
- `CompositeObserver` forwards the new hook in insertion order, `LogObserver` logs it on `island_events`, and a type implementing all three observer traits keeps `on_run_end` and `on_island_run_terminated` unambiguous (tested).
- `tests/test_run_control_determinism.rs` pins the seeded `run()` output of `IslandGa`, `Nsga2Ga` and `IslandNsga2Ga` at c886516, and checks that `IslandGa`'s `run_with_callback(None, 0)`, always-continue callbacks (every 1, every 3) and an unreached 3600 s limit give the same bits.

## Task Commits

1. Task 1 RED: `b0156aa` test(92-01): IslandGa wall-clock limit, accessors and run-terminated hook (RED)
2. Task 1 GREEN: `ea81f53` feat(92-01): wall-clock limit, accessors and run-terminated hook for IslandGa
3. Task 2 pins: `8ab19e5` test(92-01): pin seeded output of IslandGa, Nsga2Ga and IslandNsga2Ga at c886516
4. Task 2 RED: `973be7b` test(92-01): IslandGa run_with_callback tests and always-continue equality (RED)
5. Task 2 GREEN: `cae0f08` feat(92-01): IslandGa::run_with_callback with a cooperative stop
6. Task 3 RED: `cc327c9` test(92-01): CompositeObserver and LogObserver carry on_island_run_terminated (RED)
7. Task 3 GREEN: `a2eaa4f` feat(92-01): CompositeObserver and LogObserver carry on_island_run_terminated

## RED evidence

Task 1 (before any `src/` edit), `cargo test --quiet --test test_engines engines::island::test_island::`:

```
error[E0407]: method `on_island_run_terminated` is not a member of trait `IslandGaObserver`
error[E0599]: no method named `termination_cause` found for struct `IslandGa<U>` in the current scope
error[E0599]: no method named `generations_evolved` found for struct `IslandGa<U>` in the current scope
```

Task 2 step 2: `error[E0599]: no method named `run_with_callback` found for struct `IslandGa<U>`` in both `tests/engines/island/test_island.rs` and `tests/test_run_control_determinism.rs`.

Task 3: the tests compile (the hook already exists as a default no-op) and fail at runtime because the composite drops the hook: `composite_forwards_island_run_terminated` left `[]` right `[(1, TimeLimitReached, 7), (2, TimeLimitReached, 7)]`; `composite_island_run_terminated_from_a_real_run` and `no_ambiguity_between_run_end_hooks` failed the same way.

## c886516 pins

Recorded in a detached worktree of c886516 built with the main tree's `Cargo.lock`, one-thread rayon pool, `rng::set_seed(Some(42))` before each run. HEAD gives the same values, and the sequential build (`--no-default-features`) gives the same values too, so one constant set covers both builds:

```
PIN_ISLAND_GA     0xaad0513c9bbea7d5
PIN_NSGA2         0x40afc6ef52734a25
PIN_ISLAND_NSGA2  0xb0f1ebd9faa17125
```

`git worktree list` after `git worktree remove --force` and `git worktree prune`: only `/Users/luis/PROYECTOS/genetic-algorithms ea81f53 [milestone/v3.2.0]` (one line).

## Gate results

| Gate | Result |
|------|--------|
| `cargo test --quiet --lib run_control` | 7 passed |
| `cargo test --quiet --test test_engines engines::island::test_island::` | 16 passed |
| `cargo test --quiet --test test_run_control_determinism` (parallel) | 1 passed |
| same with `--no-default-features` | 1 passed |
| `cargo test --quiet --test test_engines` | 593 passed, 5 ignored |
| `cargo test --quiet --test test_observe` | 46 passed; 36 passed with `--no-default-features`; 112 passed with `--all-features` |
| `cargo test --quiet --test golden_tests` | 4 passed |
| `cargo test --quiet` and `cargo test --quiet --features serde` (whole suite) | no failures |
| `cargo test --quiet --doc island` | 12 passed |
| `cargo clippy --all-targets` and `--all-features` | no `warning` or `error` lines |
| `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps` | clean |
| `cargo fmt --check` | clean |
| `cargo check --quiet --no-default-features` | passes (warnings in unrelated files are older than this plan) |
| wasm32 check on 1.95 (`RUSTC=$(rustup which --toolchain 1.95 rustc) rustup run 1.95 cargo check --target wasm32-unknown-unknown --lib`) | passes |
| `cargo semver-checks --version` | not installed (`no such command`); not installed by this plan |
| public lines lost vs c886516 in the five touched `src` files | none |
| new `pub` field in `src/engines/island/mod.rs` | none |
| `git diff --quiet c886516 -- Cargo.toml Cargo.lock src/engines/ga tests/golden tests/golden_tests.rs tests/test_f64_fingerprint.rs tests/test_local_search_baseline.rs` | clean |
| deleted lines in `src/engines/island/mod.rs` vs c886516 | 2 (limit 25), 141 added |
| `git diff --name-only c886516 -- src tests Cargo.toml` | exactly the nine files of `files_modified` |

Acceptance greps all met: `fn on_island_run_terminated` in observer mod, composite and log; `pub fn generations_evolved(&self) -> usize` and `pub fn termination_cause(&self) -> TerminationCause`; one `notify(|obs| obs.on_island_run_end(0))` (was 2); `RunClock::start(`; `CallbackCadence::new(`; `pub(crate) mod run_control;`; the `Instant` import gated and the only `std::time` mention in run_control.rs; no `Instant`/`elapsed(` in the island file; `par_iter` count unchanged (1); 3 `PIN_` consts and one `#[test]` in the determinism binary; the existing six island tests and the existing composite tests have no deleted lines.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 3 - Blocking] Different `ParetoFront` types in the determinism fixture**
- **Found during:** Task 2 step 1 (first build in the c886516 worktree)
- **Issue:** `Nsga2Ga::run` returns `multi_objective::pareto::ParetoFront` while `IslandNsga2Ga::run` returns `nsga2::pareto::ParetoFront`, so one `front_fingerprint(&ParetoFront<_>)` did not compile.
- **Fix:** `front_fingerprint` takes an iterator of `(objectives, chromosome)` pairs; both callers map their individuals into it. The fingerprint (objective bits then DNA bits per individual, in order) is unchanged in meaning.
- **Files modified:** tests/test_run_control_determinism.rs
- **Commit:** 8ab19e5

### Process notes (not behaviour deviations)

- The Task 1 test file keeps `Recorder::migrations()` out of the first commit and adds it with the Task 2 tests that use it, so no commit carries a dead-code warning.
- `CallbackCadence` is added in the Task 2 GREEN commit, as the plan says, not in Task 1.
- The plan commit ledger (`gsd-plan-head-before-92-01`) was written after the first RED commit, with the pre-plan HEAD `d6f53e9`, so `commits: 7` counts all seven plan commits.
- `requirements-completed` is left empty on purpose. RUN-01 and RUN-04 are done for `IslandGa`, RUN-06 and RUN-07 only partly, and `requirements ready-ids` returns all four as blocked because 92-02 and 92-03 list the same IDs. The orchestrator asked for them to stay unmarked until 92-03.
- `cargo-semver-checks` is not installed; the pub-line and no-diff gates above were the first pass, and `cargo public-api` is the full check in 92-02 and 92-03.

## Known Stubs

None.

## Threat Flags

None. The new surface is a caller-supplied callback and a caller-supplied `max_duration_secs`, both covered by T-92-01 to T-92-03 in the plan; the clock reads sit only in `run_control.rs` and the wasm32 check passes (T-92-02).

## Open for later phases

- Phase 94: `IslandGa::run` and `IslandNsga2Ga::run` call `rng::set_seed` after initialising the islands, so the initial population is not seeded by the configured seed. Not changed here (it would move seeded output); the determinism binary calls `rng::set_seed` itself before each run. The three pins are expected to move in Phase 94 and its plan re-pins them deliberately.
- 92-02 note: `Nsga2Ga::run` returns `multi_objective::pareto::ParetoFront` and `IslandNsga2Ga::run` returns `nsga2::pareto::ParetoFront`; two distinct types, relevant to the shared `RunOutcome<F>` design.

## Self-Check: PASSED

- Files exist: `src/engines/run_control.rs`, `tests/test_run_control_determinism.rs`, and the seven modified files.
- Commits `b0156aa`, `ea81f53`, `8ab19e5`, `973be7b`, `cae0f08`, `cc327c9`, `a2eaa4f` are ancestors of HEAD.
