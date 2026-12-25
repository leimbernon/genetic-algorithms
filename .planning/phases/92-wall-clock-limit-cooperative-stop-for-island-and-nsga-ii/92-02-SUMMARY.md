---
phase: 92-wall-clock-limit-cooperative-stop-for-island-and-nsga-ii
plan: 02
subsystem: engines
tags: [nsga2, island-nsga2, run-control, wall-clock-limit, callback, run-outcome, observer, wasm32]

requires:
  - phase: 92-wall-clock-limit-cooperative-stop-for-island-and-nsga-ii
    provides: "crate-private RunClock and CallbackCadence (src/engines/run_control.rs), the c886516 determinism pins and tests/test_run_control_determinism.rs"
provides:
  - "public multi_objective::RunOutcome<F>: front, generations_evolved(), termination_cause(), into_front()"
  - "Nsga2Ga::with_max_duration_secs and run_with_callback returning RunOutcome<ParetoFront<U>>; run() delegates"
  - "IslandNsga2Ga::with_max_duration_secs and run_with_callback returning RunOutcome<ParetoFront<U>>; run() delegates"
  - "Nsga2Observer::on_nsga2_run_terminated(cause, generations_evolved) with CompositeObserver forwarding and LogObserver logging"
  - "NSGA-II half of the determinism binary: always-continue, run_with_callback(None, 0) and an unreached limit equal the c886516 pins"
affects: [92-03, 94-island-and-nsga2-rng]

actuals:
  tokens: 12100
  tasks: 3
  commits: 6

tech-stack:
  added: []
  patterns:
    - "outcome travels with the return value (RunOutcome) because every field of the NSGA-II engines is public"
    - "RunOutcome<F> is generic over the front type because Nsga2Ga and IslandNsga2Ga use two distinct ParetoFront definitions"
    - "Nsga2Ga hands the callback the rank-0 prefix of the sorted population (partition_point), no copy; IslandNsga2Ga builds the global front only on a due call"

key-files:
  created:
    - src/engines/multi_objective/run_outcome.rs
  modified:
    - src/engines/multi_objective/mod.rs
    - src/engines/nsga2/mod.rs
    - src/engines/island/nsga2.rs
    - src/observe/observer/mod.rs
    - src/observe/observer/composite.rs
    - src/observe/observer/log.rs
    - tests/engines/nsga2/test_nsga2.rs
    - tests/engines/island/test_island_nsga2.rs
    - tests/test_run_control_determinism.rs
    - tests/observe/observer/test_composite_observer.rs

key-decisions:
  - "RunOutcome<F> has private fields and accessor methods (what #[non_exhaustive] would give) and derives Debug and Clone; each engine returns RunOutcome of its own ParetoFront, the two ParetoFront types are not unified"
  - "Order inside a generation is callback, then time limit, then (IslandNsga2Ga) migration; a stop skips that generation's migration; no final callback call when another criterion stops the run"
  - "No field, accessor or observer was added to Nsga2Ga, IslandNsga2Ga or Nsga2Configuration; the struct bodies are byte-equal to c886516"
  - "RunClock starts after initialisation and the objective-count check in Nsga2Ga, and after the initial ranking in IslandNsga2Ga, both mirroring Ga (after generation-0 scoring)"

patterns-established:
  - "run() = run_with_callback(None::<fn(..)>, 0).map(RunOutcome::into_front) on both NSGA-II engines"
  - "run-end hooks named per trait: on_run_end (Ga), on_island_run_terminated, on_nsga2_run_terminated, so a type implementing all three has no ambiguous call"

requirements-completed: []  # RUN-02, RUN-03, RUN-05 done for both NSGA-II engines; RUN-06, RUN-07 NSGA-II part done; ready-ids and the orchestrator keep them unmarked until 92-03

coverage:
  - id: D1
    description: "Nsga2Ga and IslandNsga2Ga honour max_duration_secs from ga_config (settable with with_max_duration_secs), return within one generation of the limit and report TimeLimitReached; wasm32 ignores the limit"
    requirement: RUN-02
    verification:
      - kind: integration
        ref: "tests/engines/nsga2/test_nsga2.rs#nsga2_time_limit_bounded_overshoot"
        status: pass
      - kind: integration
        ref: "tests/engines/nsga2/test_nsga2.rs#nsga2_run_honours_the_time_limit"
        status: pass
      - kind: integration
        ref: "tests/engines/island/test_island_nsga2.rs#island_nsga2_time_limit_bounded_overshoot"
        status: pass
      - kind: integration
        ref: "tests/engines/island/test_island_nsga2.rs#island_nsga2_run_honours_the_time_limit"
        status: pass
      - kind: command
        ref: "RUSTC=$(rustup which --toolchain 1.95 rustc) rustup run 1.95 cargo check --target wasm32-unknown-unknown --lib"
        status: pass
    human_judgment: false
  - id: D2
    description: "A zero limit stops both engines after the first generation; the same limit field is used by Ga, so Nsga2Configuration gained no field"
    requirement: RUN-03
    verification:
      - kind: integration
        ref: "tests/engines/nsga2/test_nsga2.rs#nsga2_zero_limit_stops_after_one_generation"
        status: pass
      - kind: integration
        ref: "tests/engines/island/test_island_nsga2.rs#island_nsga2_zero_limit_stops_after_one_generation"
        status: pass
    human_judgment: false
  - id: D3
    description: "run_with_callback on both engines: callback every N generations, never at 0, Break at generation k means no generation after k (and no migration for IslandNsga2Ga); the slice is the current first front"
    requirement: RUN-05
    verification:
      - kind: integration
        ref: "tests/engines/nsga2/test_nsga2.rs#nsga2_break_at_generation_k"
        status: pass
      - kind: integration
        ref: "tests/engines/nsga2/test_nsga2.rs#nsga2_callback_cadence"
        status: pass
      - kind: integration
        ref: "tests/engines/island/test_island_nsga2.rs#island_nsga2_break_at_generation_k"
        status: pass
      - kind: integration
        ref: "tests/test_run_control_determinism.rs#seeded_output_is_unchanged_by_run_control"
        status: pass
    human_judgment: false
  - id: D4
    description: "RunOutcome carries the generations fully executed and the real cause (GenerationLimitReached, TimeLimitReached, CallbackRequested); run() keeps its signature"
    requirement: RUN-06
    verification:
      - kind: integration
        ref: "tests/engines/nsga2/test_nsga2.rs#nsga2_generation_limit_outcome"
        status: pass
      - kind: integration
        ref: "tests/engines/island/test_island_nsga2.rs#island_nsga2_generation_limit_outcome"
        status: pass
      - kind: unit
        ref: "src/engines/multi_objective/run_outcome.rs#accessors_return_what_new_received"
        status: pass
      - kind: command
        ref: "cargo public-api diff c886516..HEAD --deny changed --deny removed"
        status: pass
    human_judgment: false
  - id: D5
    description: "on_nsga2_run_terminated fires once at the end of every Ok Nsga2Ga run after every per-generation hook; composite forwards it in insertion order; existing hooks keep order"
    requirement: RUN-07
    verification:
      - kind: integration
        ref: "tests/engines/nsga2/test_nsga2.rs#nsga2_break_at_generation_k"
        status: pass
      - kind: integration
        ref: "tests/observe/observer/test_composite_observer.rs#composite_forwards_nsga2_run_terminated"
        status: pass
      - kind: integration
        ref: "tests/observe/observer/test_composite_observer.rs#composite_nsga2_run_terminated_from_a_real_run"
        status: pass
      - kind: integration
        ref: "tests/observe/observer/test_composite_observer.rs#no_ambiguity_between_the_three_run_end_hooks"
        status: pass
    human_judgment: false

duration: 8min
completed: 2026-12-22
status: complete
plan_head_before: 9594334483222d8c8c3b96ba9dd9570e746cf018
plan_head_after: 9d4338e72829a2c7fa04490fb0238134608c9127
commits: 6
---

# Phase 92 Plan 02: Nsga2Ga and IslandNsga2Ga wall-clock limit, cooperative stop and outcome Summary

**Both NSGA-II engines now stop on `ga_config.max_duration_secs` (new `with_max_duration_secs` builder) and on `run_with_callback`'s `ControlFlow::Break`, and return a new `multi_objective::RunOutcome<F>` with the front, the generations fully executed and the real cause, while `run()`, every struct body and `Nsga2Configuration` stay as they were and seeded output is unchanged from c886516.**

## Performance

- **Duration:** about 8 min of wall time
- **Completed:** 2026-12-22
- **Tasks:** 3 (1 tracer, 2 auto, all TDD)
- **Files modified:** 11 (1 new)

## Accomplishments

- `RunOutcome<F>` (new, public, in `crate::multi_objective`): private fields, `front()`, `into_front()`, `generations_evolved()`, `termination_cause()`, `Debug + Clone`. Generic because `Nsga2Ga` and `IslandNsga2Ga` have two different `ParetoFront` types; the two types are not unified.
- `Nsga2Ga::with_max_duration_secs` and `IslandNsga2Ga::with_max_duration_secs` set the `ga_config` field `Ga` already uses (D-01). `RunClock` and `CallbackCadence` from 92-01 are reused; the engine files hold no clock code (`Instant` count in nsga2/mod.rs is the 7 of c886516, 0 in island/nsga2.rs).
- `Nsga2Ga::run_with_callback`: after `population.truncate(pop_size)` the callback receives `&population[..partition_point(rank == 0)]`, a borrow of the sorted population and the same individuals in the same order as the front the run returns. `IslandNsga2Ga::run_with_callback` builds `global_pareto_front()` only on a due call; its rustdoc states the merge-and-re-sort cost.
- Check order per generation: callback, then time limit, then (island) migration; a stop skips that generation's migration. `run()` is `run_with_callback(None::<fn(..)>, 0).map(RunOutcome::into_front)` on both engines, with its signature line untouched.
- `Nsga2Observer::on_nsga2_run_terminated(cause, generations_evolved)` fires once after the loop on every `Ok` run of `Nsga2Ga`, after every per-generation hook; the three existing hooks keep place and order. `CompositeObserver` forwards it in insertion order and `LogObserver` logs it on `nsga2_events`. `IslandNsga2Ga` still has no observer.
- `tests/test_run_control_determinism.rs` now also compares, for `Nsga2Ga` and `IslandNsga2Ga`, `run_with_callback(None, 0)`, an always-continue callback every 1 and every 3 generations and an unreached 3600 s limit with the c886516 pins, each with `GenerationLimitReached` and the configured generation count. The pin constants were not touched.

## Task Commits

1. Task 1 RED: `758f0fd` test(92-02): Nsga2Ga time limit, Break, cadence, outcome and run-end hook (RED)
2. Task 1 GREEN: `28f8279` feat(92-02): Nsga2Ga wall-clock limit, run_with_callback and run-terminated hook
3. Task 2 RED: `d21748c` test(92-02): IslandNsga2Ga run control and NSGA-II always-continue equality (RED)
4. Task 2 GREEN: `edebf44` feat(92-02): IslandNsga2Ga wall-clock limit and run_with_callback with an outcome
5. Task 3 RED: `39556e1` test(92-02): CompositeObserver and LogObserver carry on_nsga2_run_terminated (RED)
6. Task 3 GREEN: `9d4338e` feat(92-02): CompositeObserver and LogObserver carry on_nsga2_run_terminated

## RED evidence

Task 1 (before any `src/` edit), `cargo test --quiet --test test_engines engines::nsga2::test_nsga2::`, 8 compile errors, among them:

```
error[E0407]: method `on_nsga2_run_terminated` is not a member of trait `Nsga2Observer`
error[E0599]: no method named `with_max_duration_secs` found for struct `Nsga2Ga<U>` in the current scope
error[E0599]: no method named `run_with_callback` found for struct `Nsga2Ga<U>` in the current scope
```

Task 2: `error[E0599]: no method named `with_max_duration_secs` found for struct `IslandNsga2Ga<U>`` and `no method named `run_with_callback` found for struct `IslandNsga2Ga<U>`` in both `tests/engines/island/test_island_nsga2.rs` (6 errors) and `tests/test_run_control_determinism.rs` (3 errors).

Task 3: the tests compile (the hook already exists as a default no-op) and fail at runtime because the composite drops it: `composite_forwards_nsga2_run_terminated` left `[]` right `[(1, TimeLimitReached, 9), (2, TimeLimitReached, 9)]`; `composite_nsga2_run_terminated_from_a_real_run` left `[]`; `no_ambiguity_between_the_three_run_end_hooks` left one entry, expected two.

## Gate results

| Gate | Result |
|------|--------|
| `cargo test --quiet --lib run_outcome` | 1 passed |
| `cargo test --quiet --test test_engines engines::nsga2::test_nsga2::` | 10 passed |
| `cargo test --quiet --test test_engines engines::island::test_island_nsga2::` | 13 passed |
| `cargo test --quiet --test test_engines` | 604 passed, 5 ignored |
| `cargo test --quiet --test test_run_control_determinism` (parallel) and with `--no-default-features` | 1 passed each |
| `cargo test --quiet --test golden_tests` | 4 passed |
| `cargo test --quiet --test test_observe` | 50 passed; 39 with `--no-default-features`; 116 with `--all-features` |
| `cargo test --quiet`, `--no-default-features` and `--features serde` (whole suite, exit code) | all exit 0, no failures |
| `cargo test --quiet --doc multi_objective` | 1 passed (the `no_run` RunOutcome example compiles) |
| `cargo clippy --all-targets` and `--all-features` | no `warning` or `error` lines |
| `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps` | clean |
| `cargo fmt --check` | clean |
| wasm32 on 1.95 (`RUSTC=$(rustup which --toolchain 1.95 rustc) rustup run 1.95 cargo check --target wasm32-unknown-unknown --lib`) | passes after each task and at the end |
| `-W missing-docs` gate | OK: 0 hits in nsga2/mod.rs, island/nsga2.rs, run_outcome.rs, observer/mod.rs; island/mod.rs 3 and multi_objective/mod.rs 2, the c886516 counts |
| public lines lost vs c886516 in the eight listed `src` files | none |
| composite test file: deleted lines vs c886516 | 0; `test_sub_trait_observers.rs` and `test_observer.rs` untouched |
| `git diff --quiet c886516 -- Cargo.toml Cargo.lock src/engines/ga src/engines/nsga2/configuration.rs src/engines/nsga2/pareto.rs src/engines/multi_objective/pareto.rs tests/golden tests/golden_tests.rs tests/test_f64_fingerprint.rs tests/test_local_search_baseline.rs` | clean |
| deleted lines vs c886516 | nsga2/mod.rs 1, island/nsga2.rs 1 (limit 25); 96 and 98 added |
| struct bodies of `Nsga2Ga` and `IslandNsga2Ga` vs c886516 | byte-equal |
| `par_iter` in nsga2/mod.rs / island/nsga2.rs | 2 / 3 (limits 2 / 3, unchanged) |
| `git diff --name-only c886516 -- src tests Cargo.toml` | the files of 92-01 and 92-02 only |

### Public API diff (`cargo +nightly public-api diff c886516..HEAD --deny changed --deny removed`, exit 0)

Run in a throwaway worktree of HEAD with the main tree's `Cargo.lock` and `PATH="$HOME/.cargo/bin:$PATH"`; worktree removed and pruned, `git worktree list` shows only the main tree.

```
Removed items from the public API
(none)

Changed items in the public API
(none)

Added items to the public API
```

Added, grouped (the tool prints blanket-trait impls per type and some lines twice):

- `multi_objective::RunOutcome<F>` and the `multi_objective::run_outcome` module: the struct, `front`, `into_front`, `generations_evolved`, `termination_cause`, `Debug`, `Clone`, auto traits and blanket impls (`Borrow`, `From`, `Pointable`, `VZip`, ...)
- `nsga2::Nsga2Ga::{with_max_duration_secs, run_with_callback}`
- `island::nsga2::IslandNsga2Ga::{with_max_duration_secs, run_with_callback}`
- `observer::Nsga2Observer::on_nsga2_run_terminated`, `CompositeObserver`, `LogObserver` and `NoopObserver` impls of it
- from 92-01, in the same range: `island::IslandGa::{run_with_callback, generations_evolved, termination_cause}` and `IslandGaObserver::on_island_run_terminated` with its composite, log and noop impls

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 3 - Blocking] Separate recorder type for `MoBinaryChromosome` in the composite tests**
- **Found during:** Task 3 step 1 (first build)
- **Issue:** The plan says to extend the 92-01 `TerminationRecorder` to `MoBinaryChromosome`. Adding `GaObserver<MoBinaryChromosome>` to that type made `a.on_run_end(..)` in the existing 92-01 test `no_ambiguity_between_run_end_hooks` fail with E0283 (type annotations needed), and that test must not be edited.
- **Fix:** `TerminationRecorder` keeps its `BinaryChromosome` impls and gains the new hook for them; a new `MoTerminationRecorder` (with `two_mo_recorders()`) covers `MoBinaryChromosome`. The two NSGA-II composite tests use it.
- **Files modified:** tests/observe/observer/test_composite_observer.rs
- **Commit:** 39556e1

### Plan gate defect (no behaviour deviation)

- The Task 1 acceptance gate for hook order uses `grep -oE 'obs\.on_[a-z_]+'`, which stops at the digit in `on_nsga2_run_terminated`, so the filter `grep -v '^obs\.on_nsga2_run_terminated$'` cannot match and the gate fails regardless of the code. The same gate with `[a-z0-9_]+` passes (exit 0): the existing three hooks (`on_non_dominated_sort_complete`, `on_crowding_distance_calculated`, `on_pareto_front_assigned`) appear in the same order as at c886516.

### Process notes (not behaviour deviations)

- `requirements-completed` is left empty on purpose, as the orchestrator asked; 92-03 marks RUN-01 to RUN-07.
- The plan commit ledger (`gsd-plan-head-before-92-02`) holds `9594334`, the HEAD before the first RED commit, so `commits: 6` counts the six plan commits.
- `MetricsObserver` and `TracingObserver` also implement `Nsga2Observer`; they inherit the default no-op for the new hook. Forwarding there is outside this plan's file list and not required by RUN-07.
- No flaky test in tests/operations/test_local_search.rs failed in any full run.

## Known Stubs

None.

## Threat Flags

None. The new surface is a caller callback and a caller-supplied `max_duration_secs`, covered by T-92-05 to T-92-08. The clock reads sit only in `run_control.rs` and the wasm32 check passes. The `IslandNsga2Ga` callback builds the global front only when due and the rustdoc states the cost (T-92-06).

## Open for later phases

- Phase 94: both NSGA-II `run()` bodies call `rng::set_seed` after initialising (as noted in 92-01); not changed here. The c886516 pins are expected to move in Phase 94, which re-pins them deliberately.
- `Nsga2Ga::run_with_callback` and `IslandNsga2Ga::run_with_callback` can be reused as the pattern for #301 (NSGA-III, MOEA/D, SPEA2, SMS-EMOA, IBEA); `RunOutcome<F>` is generic for that reason.

## Self-Check: PASSED

- Files exist: `src/engines/multi_objective/run_outcome.rs` and the ten modified files.
- Commits `758f0fd`, `28f8279`, `d21748c`, `edebf44`, `39556e1`, `9d4338e` are ancestors of HEAD.
