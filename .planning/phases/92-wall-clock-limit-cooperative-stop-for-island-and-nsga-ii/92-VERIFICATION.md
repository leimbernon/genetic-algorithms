---
phase: 92-wall-clock-limit-cooperative-stop-for-island-and-nsga-ii
verified: 2026-12-22T11:30:00Z
status: passed
score: 11/11 must-haves verified
covered_files:
  - ".planning/phases/92-wall-clock-limit-cooperative-stop-for-island-and-nsga-ii/92-01-PLAN.md"
  - ".planning/phases/92-wall-clock-limit-cooperative-stop-for-island-and-nsga-ii/92-01-SUMMARY.md"
  - ".planning/phases/92-wall-clock-limit-cooperative-stop-for-island-and-nsga-ii/92-02-PLAN.md"
  - ".planning/phases/92-wall-clock-limit-cooperative-stop-for-island-and-nsga-ii/92-02-SUMMARY.md"
  - ".planning/phases/92-wall-clock-limit-cooperative-stop-for-island-and-nsga-ii/92-03-PLAN.md"
  - ".planning/phases/92-wall-clock-limit-cooperative-stop-for-island-and-nsga-ii/92-03-SUMMARY.md"
  - "CHANGELOG.md"
  - "MIGRATION.md"
  - "docs/engines.md"
  - "src/engines/island/mod.rs"
  - "src/engines/island/nsga2.rs"
  - "src/engines/multi_objective/mod.rs"
  - "src/engines/multi_objective/run_outcome.rs"
  - "src/engines/nsga2/mod.rs"
  - "src/engines/run_control.rs"
  - "src/lib.rs"
  - "src/observe/observer/composite.rs"
  - "src/observe/observer/log.rs"
  - "src/observe/observer/mod.rs"
  - "tests/engines/island/test_island.rs"
  - "tests/engines/island/test_island_nsga2.rs"
  - "tests/engines/nsga2/test_nsga2.rs"
  - "tests/observe/observer/test_composite_observer.rs"
  - "tests/test_run_control_determinism.rs"
covered_digest: "v4:sha256:632ae54e22d0c057031d482f8acd07972a1bcb2833678fc49914ae82b0675ea4"
behavior_unverified: 0
overrides_applied: 0
---

# Phase 92: Wall-Clock Limit & Cooperative Stop for Island and NSGA-II Verification Report

**Phase Goal:** Users can bound `IslandGa`, `Nsga2Ga` and island NSGA-II by a wall-clock budget or an external cancel signal, and read back how many generations ran and why the run stopped, without any `run()` signature changing.
**Verified:** 2026-12-22 (code at a4d6471, branch milestone/v3.2.0)
**Status:** passed
**Re-verification:** No, initial verification

Verification was done from the code, the tests and my own runs. The SUMMARY claims were not used as evidence.

## Goal Achievement

### Observable Truths (ROADMAP success criteria and plan must-haves)

| # | Truth | Status | Evidence |
|---|-------|--------|----------|
| 1 | SC1 / RUN-01..03: with a 1 s `max_duration_secs` each engine returns within about one generation of it; default `None` is unchanged; the check compiles away on wasm32 | VERIFIED | `RunClock` in `src/engines/run_control.rs` is the only clock read, `Instant` is imported and used behind `#[cfg(not(target_arch = "wasm32"))]`, and the wasm32 `expired()` is a constant `false`. `IslandGa` reads `base_config.max_duration_secs()` (first island config); `Nsga2Ga` and `IslandNsga2Ga` read `self.ga_config.max_duration_secs()` and have `with_max_duration_secs(f64)`. Behaviour probe, 1 s limit, 2 ms per evaluation, 100 000 generations configured: IslandGa 1.088 s / 25 gens / `TimeLimitReached`; Nsga2Ga 1.008 s / 195 gens / `TimeLimitReached` (and `run()` 1.009 s); IslandNsga2Ga 1.016 s / 25 gens / `TimeLimitReached`. Bounded-overshoot tests `island_time_limit_bounded_overshoot`, `nsga2_time_limit_bounded_overshoot`, `island_nsga2_time_limit_bounded_overshoot` pass. `cargo check --target wasm32-unknown-unknown --lib` on 1.95 passes. |
| 2 | SC2 / RUN-04, RUN-05: `run_with_callback` with `Break(())` stops before the next generation on all three engines; an always-continue callback equals `run()` | VERIFIED | Probe, callback every generation, Break at index 7: all three engines report 8 generations, 8 callback calls, `CallbackRequested`, so no generation after k. The code breaks out of the loop before migration (`IslandGa`, `IslandNsga2Ga`). Tests `island_break_at_generation_k`, `nsga2_break_at_generation_k`, `island_nsga2_break_at_generation_k`, `*_callback_cadence` pass. `run()` is `run_with_callback(None::<fn..>, 0)` on all three. The determinism binary gives `run()`, `run_with_callback(None,0)`, always-continue every 1 and every 3, and an unreached 3600 s limit the same bits and `GenerationLimitReached` (passes). |
| 3 | SC3 / RUN-06: `IslandGa::generations_evolved()` / `termination_cause()`; the NSGA-II engines return the same two values in `RunOutcome`; causes are existing variants only | VERIFIED | `IslandGa` has both accessors, reset at the start of every run (before `validate()`), set to the real cause at the single exit. `RunOutcome<F>` (`src/engines/multi_objective/run_outcome.rs`) has `front()`, `into_front()`, `generations_evolved()`, `termination_cause()` with private fields. The causes assigned are `GenerationLimitReached`, `FitnessTargetReached` (IslandGa only), `TimeLimitReached` and `CallbackRequested`; no `TerminationCause` variant was added. Probe output prints the real cause and generation count for every engine. Tests `island_accessors_*`, `island_fitness_target_cause`, `island_cause_precedence_follows_ga`, `*_generation_limit_outcome` pass. |
| 4 | SC4 / RUN-07: existing hooks fire as before; the run-end hook gets the real cause | VERIFIED | The diff shows the only removed source lines are the early-return pair in `IslandGa` (`on_island_run_end` plus `return Ok(best)`, now a `break` to the single exit, which still fires `on_island_run_end(0)` once) and the two return expressions of the NSGA-II engines. No existing test has a deleted line (`git diff --numstat` for `tests/`: 0 deletions in all five files). `on_island_run_terminated(cause, generations)` fires right after `on_island_run_end` and `on_nsga2_run_terminated` after the loop, with the values the accessors/outcome carry. `CompositeObserver` forwards both, `LogObserver` logs both (tests assert the logged text), `NoopObserver`, `MetricsObserver` and `TracingObserver` use the defaults. `assert_event_order` runs on every exit path in `test_island.rs`. |
| 5 | D-01: one knob, `GaConfiguration::max_duration_secs`, no new field on `Nsga2Configuration` | VERIFIED | `git diff c886516..HEAD` touches no configuration file. The `cargo public-api` diff adds no field and no `Nsga2Configuration` item. |
| 6 | D-02: checked once per generation at the boundary, clock start follows `Ga`, wasm32 ignores the limit | VERIFIED | `RunClock::start` is called after initialisation (and, for NSGA-II, initial evaluation and ranking), right before `on_island_run_start`, like `Ga` (`Instant::now()` at `ga/mod.rs:1519`, after init, before `on_run_start`). `expired()` is called once per generation. |
| 7 | D-03 / D-04: `run()` delegates; callback gets generation plus current best/front, built only when due | VERIFIED | `cadence.due()` guards `global_best` / `global_pareto_front()`; `Nsga2Ga` borrows the rank-0 prefix of the sorted, truncated population (`partition_point(rank == 0)`), same set and order as the final extraction. Cadence 0 is never due (unit test). |
| 8 | D-05: no new field and no accessor on `Nsga2Ga` / `IslandNsga2Ga`; `run()` returns the same types | VERIFIED | The struct bodies are not in the diff. The public-api diff lists only `run_with_callback` and `with_max_duration_secs` as new items on those two types. `run()` signatures unchanged (public-api: Removed none, Changed none). |
| 9 | D-06 / D-07: existing causes only; hook names cannot clash with `GaObserver::on_run_end`; `IslandNsga2Ga` has no observer | VERIFIED | Hooks are `on_island_run_terminated` and `on_nsga2_run_terminated`. `no_ambiguity_between_run_end_hooks` and `no_ambiguity_between_the_three_run_end_hooks` compile and pass. The `IslandNsga2Ga` struct has no observer field. |
| 10 | `run()` signatures unchanged; seeded runs without a limit or callback bit-identical to c886516 | VERIFIED | I rebuilt c886516 in a throwaway worktree with a copy of the determinism test cut down to the `run()` parts. The three pins (`PIN_ISLAND_GA`, `PIN_NSGA2`, `PIN_ISLAND_NSGA2`) pass there, so they are real baseline values. They also pass at HEAD. `tests/golden*`, `tests/test_f64_fingerprint.rs`, `tests/test_local_search_baseline.rs`, `src/engines/ga/`, `Cargo.toml` and `Cargo.lock` have no diff against c886516. Worktree removed and pruned. |
| 11 | Public API strictly additive; docs, CHANGELOG, MIGRATION match the final code; no TODO or stub; no new dependency | VERIFIED | `cargo +nightly public-api diff c886516..HEAD --deny changed --deny removed`: exit 0, Removed (none), Changed (none), additions are `run_with_callback` x3, `with_max_duration_secs` x2, `IslandGa::generations_evolved` / `termination_cause`, `multi_objective::RunOutcome`, and the two hooks with their Composite/Log/Noop impls. No `run_outcome` module path (IN-06 fix holds). Docs checked against code: `IslandConfiguration` fields and defaults (`num_islands` 4, `migration_interval` 10, `migration_count` 1, `MigrationTopology::Ring`, `BestReplaceWorst`) match; hook lists in `docs/observer.md`, `docs/api-reference.md` and README match the traits; CHANGELOG and MIGRATION state the `max_duration_secs` behaviour change for all three engines (WR-01 fix). Grep of added source lines for TODO/FIXME/XXX/HACK/todo!/unimplemented!: none. No `par_iter` added. |

**Score:** 11/11 truths verified (0 present, behavior-unverified)

The behaviour-dependent truths (stop at the limit, Break at generation k with no later generation or migration, per-run reset of the accessors, hook order on every exit path) are backed by passing named tests in the full suites below and by my probe, not by symbol presence.

### Prohibitions (judgment tier, status resolved in the plans)

| Prohibition | Verdict | Deterministic evidence |
|-------------|---------|------------------------|
| No `run()` signature change, no public field, dependency or `TerminationCause` variant; no edit under `src/engines/ga/` | Held | public-api diff (no changed/removed), no `Cargo.toml` / `Cargo.lock` / `src/engines/ga` diff |
| No change to seeded output without limit or callback; pinned files not edited | Held | pins pass on c886516 and HEAD; pinned files have no diff |
| No existing observer hook removed, reordered or skipped | Held | diff review plus unchanged existing tests |
| No rayon call site added | Held | no `par_iter` in the diff |
| No field or accessor on the NSGA-II engines, no observer on `IslandNsga2Ga` | Held | struct bodies not in diff; public-api additions |

Every one is backed by a mechanical check, so none needs a human decision.

### Required Artifacts

| Artifact | Status | Details |
|----------|--------|---------|
| `src/engines/run_control.rs` | VERIFIED | 132 lines, `pub(crate) struct RunClock`, `CallbackCadence`, 7 unit tests; wired in `src/lib.rs` as `pub(crate) mod run_control` and used by all three engines |
| `src/engines/multi_objective/run_outcome.rs` | VERIFIED | `RunOutcome<F>` with private fields; returned by both NSGA-II `run_with_callback`; re-exported as `multi_objective::RunOutcome` |
| `src/engines/island/mod.rs` | VERIFIED | `run_with_callback`, `generations_evolved`, `termination_cause`, `run()` delegating |
| `src/engines/nsga2/mod.rs`, `src/engines/island/nsga2.rs` | VERIFIED | `with_max_duration_secs`, `run_with_callback`, `run()` delegating |
| `src/observe/observer/{mod,composite,log}.rs` | VERIFIED | two default hooks, forwarding, logging |
| Tests (island, nsga2, island_nsga2, composite observer, determinism binary) | VERIFIED | all present, substantive, run in the suites below |

### Key Link Verification

| From | To | Status | Details |
|------|----|--------|---------|
| three engines | `run_control` | WIRED | `RunClock::start(` and `CallbackCadence::new(` in each run loop |
| `IslandGa::run_with_callback` | `on_island_run_terminated` | WIRED | notified once after `on_island_run_end(0)` at the single exit |
| `Nsga2Ga::run_with_callback` | `on_nsga2_run_terminated` | WIRED | notified once after the loop, before front extraction |
| `IslandNsga2Ga::run_with_callback` | `RunOutcome::new` | WIRED | `RunOutcome::new(self.global_pareto_front(), generations, cause)` |
| `CompositeObserver` | both hooks | WIRED | forwards in insertion order |

### Data-Flow Trace (Level 4)

| Artifact | Data | Source | Real data | Status |
|----------|------|--------|-----------|--------|
| `IslandGa::termination_cause` / `generations_evolved` | fields | set in the loop, reset at run start | yes (probe prints varying values) | FLOWING |
| `RunOutcome` | front, generations, cause | locals of the run loop | yes | FLOWING |
| Hook arguments | `cause`, `generations` | the same locals | yes (log and recorder tests assert real values) | FLOWING |

### Behavioral Spot-Checks (scratch crate `probe92v`, outside the repo, release build, path dependency on the repo)

2 ms sleep per fitness evaluation, 100 000 generations configured.

| Engine | Scenario | Elapsed | Generations | Cause | Callback calls |
|--------|----------|---------|-------------|-------|----------------|
| IslandGa | 1 s limit | 1.088 s | 25 | TimeLimitReached | n/a |
| IslandGa | Break at 7 | 0.402 s | 8 | CallbackRequested | 8 |
| Nsga2Ga | 1 s limit (`run_with_callback`) | 1.008 s | 195 | TimeLimitReached | n/a |
| Nsga2Ga | 1 s limit (`run()`) | 1.009 s | n/a | n/a (front of 16 returned) | n/a |
| Nsga2Ga | Break at 7 | 0.047 s | 8 | CallbackRequested | 8 |
| IslandNsga2Ga | 1 s limit | 1.016 s | 25 | TimeLimitReached | n/a |
| IslandNsga2Ga | Break at 7 | 0.338 s | 8 | CallbackRequested | 8 |

### Gates run by the verifier

| Gate | Result |
|------|--------|
| `cargo test --features serde` (toolchain 1.95, `RUSTC` set) | exit 0, 2034 passed, 0 failed (includes `seeded_output_is_unchanged_by_run_control` and the 7 `run_control` unit tests) |
| `cargo test` (default features) | exit 0, 1961 passed, 0 failed |
| clippy `--all-targets --all-features` and default | 0 warnings or errors. The 1.95 toolchain has no clippy component and `stable` is 1.94.1 (below the crate MSRV), so I ran `nightly` (1.98) clippy. |
| `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps` (1.95) | exit 0 |
| `cargo check --target wasm32-unknown-unknown --lib` (1.95, `RUSTC` set) | exit 0 |
| `cargo +nightly public-api diff c886516..HEAD --deny changed --deny removed` (throwaway worktree, main `Cargo.lock` copied) | exit 0; worktree removed and pruned |
| Debt markers in added source lines | none |
| `cargo check --no-default-features --lib` | 8 warnings, none from this phase. The one in `src/engines/island/nsga2.rs:255` (`island_idx`) is in code that exists at c886516. |

The flaky `tests/operations/test_local_search.rs` tests did not fail.

### Requirements Coverage

| Requirement | Plans | Status | Evidence |
|-------------|-------|--------|----------|
| RUN-01 | 92-01 | SATISFIED | IslandGa limit, probe 1.088 s |
| RUN-02 | 92-02 | SATISFIED | `Nsga2Ga::with_max_duration_secs`, probe 1.008 s |
| RUN-03 | 92-02 | SATISFIED | `IslandNsga2Ga` limit and builder, probe 1.016 s |
| RUN-04 | 92-01 | SATISFIED | `IslandGa::run_with_callback`, Break probe |
| RUN-05 | 92-02 | SATISFIED | both NSGA-II `run_with_callback`, Break probe |
| RUN-06 | 92-01, 92-02 | SATISFIED | accessors on `IslandGa`, `RunOutcome` on the NSGA-II engines |
| RUN-07 | 92-01, 92-02 | SATISFIED | `on_island_run_terminated`, `on_nsga2_run_terminated` |

No orphaned requirement: REQUIREMENTS.md maps exactly RUN-01..07 to Phase 92 and all seven appear in the plans.

### Anti-Patterns Found

None blocking. No TODO/FIXME/XXX/stub in the added code, no hardcoded empty data flowing to output. `RunClock {}` on wasm32 is an intentional zero-state struct.

### Notes (not gaps)

- Documented behaviour change: `IslandGa` (first island config), `Nsga2Ga` and `IslandNsga2Ga` now honour a `max_duration_secs` they previously ignored. CHANGELOG and MIGRATION say so and give the opt-out (review finding WR-01, fixed). This is a deliberate D-01 consequence, not a gap.
- Unlike `Ga`, the callback is not called a final time with the cause, because the new callbacks take no cause. The rustdoc, CHANGELOG and docs say so.
- Out of scope and unchanged: `IslandGa` and `IslandNsga2Ga` seed `rng::set_seed` after initialising islands (noted in the plan for Phase 94). The pins are expected to move in Phase 94.

### Human Verification Required

None. Everything the phase promises was exercised by a test or by the probe. Nothing is visual or external.

### Gaps Summary

No gaps. All four ROADMAP success criteria, all seven requirements, D-01 to D-07 and the additive-API, determinism, wasm32 and docs constraints are met in the code at a4d6471.

---

_Verified: 2026-12-22_
_Verifier: Claude (gsd-verifier)_
