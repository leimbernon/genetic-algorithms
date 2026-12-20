---
phase: 87-pluggable-local-search-foundation
plan: 04
subsystem: operators
tags: [memetic, local-search, validation, deadline, checkpoint, rust]

requires:
  - phase: 87-03
    provides: "refine_offspring / local_search_step single path, StepContext, concrete adapters"
provides:
  - "generic_validator::local_search_check: build() rejects local search without a fitness function (also with a batch evaluator only) and HillClimbing on unsupported chromosome types; custom operators are not type-checked"
  - "HillClimbingConfig::supports::<U>() and HILL_CLIMBING_TYPES: the single place that knows the supported types"
  - "refine_offspring contract: debug-only stale-fitness check, revert of worse or non-finite results, untouched-individual exemption"
  - "memetic::search_deadline and StepContext.deadline: no operator call starts after max_duration_secs"
  - "Checkpoint resume keeps the builder's local search configuration in run() and run_lexicase()"
affects: [87-05, 87-06, 87-07, 88, 89]

actuals:
  tokens: 13500
  tasks: 3
  commits: 3
plan_head_before: 128579e2c01e4a290ca46f7a9ba8bba374506f85
plan_head_after: 77a32bd61d28c7e142e6c86f1dcd1da9f6e3b7b4

tech-stack:
  added: []
  patterns:
    - "Build-time check with an exhaustive match and no wildcard, so new built-in variants force a decision"
    - "D-05 check lives inside debug_assert!, so release builds compile it but never evaluate it"
    - "Deadline computed once per run next to start_time; the only clock check inside the step is ctx.expired()"

key-files:
  created: []
  modified:
    - src/validators/generic_validator.rs
    - src/operations/local_search/adapter.rs
    - src/engines/ga/mod.rs
    - src/engines/ga/memetic.rs
    - src/traits/operators.rs
    - tests/engines/local_search.rs
    - tests/operations/test_local_search.rs

key-decisions:
  - "local_search_step and refine_offspring now require U::Gene: Debug, because the stale-fitness exemption hashes DNA through fitness::cache::hash_dna; both run loops already carry that bound"
  - "The D-05 check is skipped only for an individual whose fitness bits and DNA hash both equal the original's"
  - "ChromosomeLocalSearch already had a '# Contract' section; its bullets were extended instead of adding a second section"

requirements-completed: [LS-05, LS-08]

coverage:
  - id: D1
    description: "build() rejects HillClimbing on unsupported types (message names the type) and local search without a fitness function, including batch-evaluator mode; custom operators are not type-checked; a Ga that skips build() gets ConfigurationError from run()"
    requirement: LS-08
    verification:
      - kind: integration
        ref: "tests/engines/local_search.rs#ls_build_rejects_hill_climbing_on_binary, ls_build_rejects_batch_evaluator_without_fitness_fn, ls_build_accepts_custom_operator_on_any_type, ls_error_missing_fitness_fn_without_build"
        status: pass
    human_judgment: false
  - id: D2
    description: "An operator error stops run() and run_lexicase() with the same GaError and leaves every chromosome with the fitness of its own DNA, in both modes"
    requirement: LS-08
    verification:
      - kind: integration
        ref: "tests/engines/local_search.rs#ls_error_stops_run_and_keeps_population_consistent, ls_error_stops_lexicase_run"
        status: pass
    human_judgment: false
  - id: D3
    description: "Worse and non-finite results are reverted under every ProblemSolving and both modes; equal fitness is kept; a finite result beats a NaN baseline"
    requirement: LS-08
    verification:
      - kind: unit
        ref: "src/engines/ga/memetic.rs#step_reverts_worse_result, step_reverts_non_finite_result, step_keeps_equal_fitness_move, step_accepts_finite_result_over_nan_baseline"
        status: pass
    human_judgment: false
  - id: D4
    description: "In debug builds a stale stored fitness fails a debug_assert (Ok(1) and Ok(0)); an operator that changes nothing never trips it, in run() and run_lexicase(), even when the chromosome ignores the fitness function"
    requirement: LS-08
    verification:
      - kind: unit
        ref: "src/engines/ga/memetic.rs#step_stale_fitness_fails_debug_assert_on_ok_one, step_stale_fitness_fails_debug_assert_on_ok_zero, step_untouched_individual_is_exempt"
        status: pass
      - kind: integration
        ref: "tests/operations/test_local_search.rs#guard_noop_operator_under_both_run_loops"
        status: pass
    human_judgment: false
  - id: D5
    description: "No operator call starts once max_duration_secs has elapsed; invalid limits give no deadline; limit 0.0 makes zero calls and ends with TimeLimitReached; the operator sees ctx.deadline"
    requirement: LS-05
    verification:
      - kind: unit
        ref: "src/engines/ga/memetic.rs#search_deadline_rejects_invalid_values, step_after_deadline_calls_nothing, step_stops_starting_calls_mid_step"
        status: pass
      - kind: integration
        ref: "tests/operations/test_local_search.rs#guard_zero_duration_makes_no_calls, guard_operator_sees_deadline"
        status: pass
    human_judgment: false
  - id: D6
    description: "Resuming from a checkpoint keeps the builder's local search configuration (operator registered on the builder runs after resume); a builder without local search keeps the checkpoint's"
    requirement: LS-08
    verification:
      - kind: integration
        ref: "tests/engines/local_search.rs#ls_resume_keeps_builder_operator, ls_resume_without_builder_config_uses_checkpoint (feature serde)"
        status: pass
    human_judgment: false

duration: 55min
completed: 2026-12-11
status: complete
---

# Phase 87 Plan 04: Safe Local Search Step Summary

**Local search fails at `build()` when misconfigured, stops both run loops on any operator error, reverts worse or non-finite results, checks stale fitness in debug builds, respects `max_duration_secs`, and survives a checkpoint resume**

## Performance

- **Duration:** about 55 min
- **Tasks:** 3
- **Files modified:** 7 (none created)

## Accomplishments

- `local_search_check` runs in `build()` right after `operator_compat_check`. No fitness function (including batch-evaluator mode) is an error for every operator; `HillClimbing` on a type other than `Range<f64>` is an error naming the type; a custom operator skips the type check. The match over `LocalSearch` has no wildcard arm.
- `refine_offspring` now checks each Ok result: the debug-only D-05 assert (message says the stored fitness "does not match" its DNA), then the D-04 revert (non-finite or strictly worse per `ProblemSolving` keeps the original DNA and fitness). Both happen before any Baldwinian handling.
- The deadline is computed once per run next to `start_time`, passed through `StepContext`, and checked with `ctx.expired()` before each operator call. On wasm32 it is `None`.
- Checkpoint resume saves the builder's `local_search_configuration` before the checkpoint configuration replaces `self.configuration` and restores it when it was `Some`, in both run loops.
- The `ChromosomeLocalSearch` "Contract" documents stored fitness, the untouched-individual exemption, the revert rule, DNA length, lexicase per-case scores and the non-trusted return count.

## Task Commits

1. **Task 1 (tracer): build-time check and error propagation** - `b6d6e62` (feat)
2. **Task 2: verify and revert local search results** - `52a676e` (feat)
3. **Task 3: deadline and checkpoint resume** - `77a32bd` (feat)

**Plan metadata:** not committed. `.planning/` is gitignored; recorded as skipped_gitignored.

## Verification Results

- Task 1: `cargo test --test test_engines ls_build_` 3 passed; `ls_error_` 3 passed; `grep -c local_search_check src/engines/ga/mod.rs` = 1. The commit's `generic_validator.rs` hunk is only the new function (no import line); the user's import reorder is still present and unstaged afterwards.
- Task 2: `cargo test --lib memetic` all pass (16 tests at that point incl. both debug-assert tests); `test_operations test_local_search::guard_` passes; `test_local_search_baseline` passes with no SKIPPED line, EXPECTED table untouched; `cargo check --release --lib` shows no warning for memetic.rs; `grep -c exempt src/traits/operators.rs` = 1.
- Task 3: `cargo test --lib memetic` 17 passed; `guard_` 3 passed; `cargo test --features serde --test test_engines ls_resume_` 2 passed; `cargo check --target wasm32-unknown-unknown --lib` ok (rustup toolchain); `cargo test --no-default-features --test test_operations --test test_engines` 452 and 531 passed; `golden_tests` 4 passed; `grep -n builder_local_search` shows save and restore in both loops.
- Full gate: `--lib` 27, `--doc` 300, `test_operations` 452 (1 ignored), `test_engines` 535 (4 ignored), `--features serde --test test_engines` 543, `test_validators` 33, `golden_tests` 4, `test_local_search_determinism` 1; all pass. `cargo clippy --all-targets --all-features`: no warning in the touched files. `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps` ok.
- Mutation checks (acceptance): forcing `reverted = false` makes `step_reverts_worse_result` and `step_reverts_non_finite_result` fail, then restored; disabling the resume restore (`if false && ...`) makes `ls_resume_keeps_builder_operator` fail, then restored.

## Decisions Made

- `Ga::local_search_step` and `refine_offspring` gained `U::Gene: Debug`, needed by `hash_dna` for the untouched-individual exemption. Both run loops are in impl blocks that already require it, so no caller changed.
- Stale-fitness tests are two tests (`..._on_ok_one`, `..._on_ok_zero`), one per return value as the plan says.
- `ls_resume_without_builder_config_uses_checkpoint` compares counted fitness evaluations after resuming a checkpoint saved with HillClimbing against one saved without; it passes with and without the restore mutation, as designed (the checkpoint's config is used when the builder has none).

## Deviations from Plan

None - plan executed exactly as written.

Notes (not deviations):
- Importing `ChromosomeLocalSearch` into `tests/engines/local_search.rs` made existing `.improve(...)` calls on `HillClimbingConfig` ambiguous, so the new impls there use the full trait path and the import was dropped.
- The enum adapters still ignore the context and use the global RNG, so under `Maximization` the legacy `HillClimbing` (which minimises) would have its moves reverted by D-04. No baseline fingerprint changed, so none of the 8 captured cases hit this. Plan 06 replaces the adapter bodies.
- Commit trailers use the attribution named by the harness (Claude Sonnet 5.5). The ledger file `gsd-plan-head-before-87-04` was written after the first commit from `HEAD~1` (= `128579e`), the same value.

## Issues Encountered

- The `rtk` output filter hides cargo details; raw results came from `rtk proxy`. zsh does not word-split `$c`, so a loop over cargo argument strings was rerun through `bash -c`.

## Known Stubs

None.

## Threat Flags

None. T-87-07 (corrupt fitness) is mitigated and pinned by the `step_reverts_*` and `step_stale_*` tests; T-87-08 by `step_after_deadline_calls_nothing`; T-87-10 by the `ConfigurationError` paths and `try_from_secs_f64` / `checked_add`; T-87-11 by the `ls_error_*` tests. T-87-09 (an operator call that never returns) is accepted. No dependency added.

## Next Phase Readiness

- Plan 05 and 06: `HillClimbingConfig::supports` and `HILL_CLIMBING_TYPES` must gain `Range<f32>` together when Plan 06 adds the f32 implementation.
- The enum adapter bodies still ignore `LocalSearchContext`; when Plan 06 makes them follow `ProblemSolving` and the context RNG, the 8 fingerprints must stay or be re-captured deliberately.
- `Ga::local_search_step` now takes `(offspring, generation, deadline)`.
- LS-05 and LS-08 are marked complete in REQUIREMENTS.md on disk (the file is tracked but holds the user's uncommitted edits, so nothing under `.planning/` was committed).

## Self-Check: PASSED

- Commits `b6d6e62`, `52a676e`, `77a32bd` are ancestors of HEAD; `git rev-list --count 128579e..HEAD` = 3.
- All seven files listed in key-files.modified exist and were changed by these commits.

---
*Phase: 87-pluggable-local-search-foundation*
*Completed: 2026-12-11*
