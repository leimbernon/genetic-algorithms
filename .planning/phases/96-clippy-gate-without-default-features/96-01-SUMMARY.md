---
phase: 96-clippy-gate-without-default-features
plan: 01
subsystem: ci-lint
tags: [clippy, github-actions, macro_rules, build-perf-gate, logging-feature]

requires:
  - phase: 95-operator-compatibility-checks
    provides: baseline test suite and the 7bd8e5a source state this plan lints
provides:
  - "cargo clippy --all-targets --no-default-features -- -D warnings exits 0"
  - "crate-private log_disabled! macro behind log_debug/log_info/log_trace/log_warn when logging is off"
  - "CI job clippy_no_default in rust-clippy.yml (own PR check, no SARIF, contents: read)"
  - "test_suite_s printed as REPORT-ONLY in build-perf-gate, never a failure"
affects: [96-02, 104-build-perf-gate-metrics]

actuals:
  tokens: 2292
  tasks: 2
  commits: 2

tech-stack:
  added: []
  patterns:
    - "Disabled log macros type-check and use their arguments inside if false, so nothing is evaluated and no unused-variable warning appears"
    - "Report-only metrics in the perf gate via a REPORT_ONLY set"

key-files:
  created: []
  modified:
    - src/lib.rs
    - src/operations/survivor/age.rs
    - src/engines/gp/engine.rs
    - .github/workflows/rust-clippy.yml
    - .github/workflows/build-perf-gate.yml

key-decisions:
  - "One log_disabled! macro with three arms (target:, key = value ;, plain format args) and recursion handles all four call forms; the four log_* names are re-exports of it"
  - "Only the reported line in age.rs changed (sequential branch); the parallel line has no finding and Phase 90 D-07 rules out idiom sweeps"
  - "test_suite_s is printed before any tolerance logic; missing and zero-baseline warnings stay as they were"

patterns-established:
  - "Lint fixes at the cause: no allow/expect attribute, no [lints] table, no flag in the CI command"

requirements-completed: [GATE-03, GATE-04]

coverage:
  - id: D1
    description: "Clippy without default features passes with -D warnings on lib, tests, benches and examples"
    requirement: GATE-03
    verification:
      - kind: other
        ref: "cargo clippy --all-targets --no-default-features -- -D warnings (exit 0; was 9 errors before)"
        status: pass
      - kind: other
        ref: "cargo clippy --all-targets -- -D warnings and --all-features (exit 0)"
        status: pass
    human_judgment: false
  - id: D2
    description: "Disabled log macros accept the four call forms and evaluate no argument"
    requirement: GATE-03
    verification:
      - kind: unit
        ref: "src/lib.rs#disabled_log_macro_tests::arguments_are_accepted_in_every_form_and_never_evaluated"
        status: pass
      - kind: integration
        ref: "tests/test_rng_determinism.rs#cross_build_pin (default and --no-default-features)"
        status: pass
    human_judgment: false
  - id: D3
    description: "clippy_no_default CI job runs the exact command, has its own concurrency group, contents: read only, no SARIF"
    requirement: GATE-03
    verification:
      - kind: other
        ref: "yaml assertion over rust-clippy.yml (workflow ok)"
        status: pass
    human_judgment: true
    rationale: "The job has not run on GitHub; only the file contents and the command were verified locally"
  - id: D4
    description: "build-perf-gate prints test_suite_s as REPORT-ONLY and passes; the other four metrics still fail it"
    requirement: GATE-04
    verification:
      - kind: other
        ref: "ten-case fixture check extracted from the workflow (gate checks: 10 passed)"
        status: pass
    human_judgment: false

duration: 6min
completed: 2026-12-24
status: complete
plan_head_before: 1bd08006bc14b125f1484ca52a6a7384e597543c
plan_head_after: 7021ff553f437d4148b4933a2230242a381ad470
commits: 2
---

# Phase 96 Plan 01: Clippy Gate Without Default Features Summary

**Clippy passes with no default features through one crate-private `log_disabled!` macro that uses its arguments without evaluating them, a new `clippy_no_default` CI job, and `test_suite_s` reported but never failing `build-perf-gate`.**

## Performance

- **Duration:** about 6 min
- **Started:** 2026-12-24T18:13Z (approx; first command logged 18:16:40Z)
- **Completed:** 2026-12-24T18:19Z
- **Tasks:** 2
- **Files modified:** 5

## Accomplishments

- The nine findings of `cargo clippy --all-targets --no-default-features -- -D warnings` (seven unused variables, `sort_by_key`, `&mut Vec`) are fixed at the cause. Nothing is silenced.
- `log_disabled!` replaces the four empty disabled macros. Arms: `target: $t, rest`, `k = v, ... ; rest`, and plain format args. Each arm is one `if false` block, so it works as a statement and as a `()` expression. The fourth call form (`target: "x", method = "y"; "fmt", args`) works through recursion.
- `rust-clippy.yml` has a second job, `clippy_no_default`, with its own concurrency group and `contents: read` only. `clippy_check` is untouched.
- `build-perf-gate.yml` prints `REPORT-ONLY: test_suite_s: base -> cur (delta)` and never fails on it. `dev_build_s`, `wasm_check_s`, `dep_count` and `public_api_hash` still fail the gate.

## Task Commits

1. **Task 1: Clippy without default features passes and a CI job runs it (tracer)** - `c75d83d` (fix)
2. **Task 2: `test_suite_s` is report-only in build-perf-gate** - `7021ff5` (ci)

**Plan metadata:** committed after this file (docs: complete plan)

## Verification Results

Task 1 (all run after the final edit to src/lib.rs):

| Check | Result |
|-------|--------|
| Command read from the workflow equals `cargo clippy --all-targets --no-default-features -- -D warnings`, and runs | exit 0 (before the change: 9 errors, lib and lib test) |
| `cargo test --quiet --no-default-features --lib disabled_log` | `test result: ok. 1 passed` |
| Workflow YAML assertion | `workflow ok` |
| `cross_build_pin` without default features, then with | both `1 passed` |
| `cargo clippy --all-targets -- -D warnings` | exit 0 |
| `cargo clippy --all-targets --all-features -- -D warnings` | exit 0 |
| `cargo test --lib` default and `--no-default-features` | 102 passed each |
| `cargo fmt --check` | clean |

Task 1 acceptance criteria: `clippy_no_default:` count 1; no removed or edited line in rust-clippy.yml; `log_disabled` count 9 (>= 4); `macro_export` count 0; `sort_by_key(` count 1; old `&mut Vec<GpChromosome<N>>` signature count 0; no added allow/expect attribute. All pass.

Task 2 verify (ten fixture cases, extracted from the workflow file):

- **Before the change:** failed at the first case, `GATE CHECK FAILED: exit 1, wanted 0 ...`, with `REGRESSION: test_suite_s regressed 125.0% (was 400, now 900)` in the output.
- **After the change:** `gate checks: 10 passed`.

Task 2 acceptance criteria: `REPORT_ONLY = {"test_suite_s"}` count 1; `all gated metrics within tolerance` count 1; `TOLERANCE = 0.02 ` count 1; `git diff --quiet 7bd8e5a -- bench/build_perf.sh .planning/baselines` exit 0; workflow still parses as YAML. All pass.

## Files Created/Modified

- `src/lib.rs` - `log_disabled!` macro, cfg-gated re-exports, inline test module `disabled_log_macro_tests`
- `src/operations/survivor/age.rs` - sequential sort uses stable `sort_by_key`
- `src/engines/gp/engine.rs` - `evaluate_population` takes `&mut [GpChromosome<N>]`
- `.github/workflows/rust-clippy.yml` - new job `clippy_no_default`
- `.github/workflows/build-perf-gate.yml` - `REPORT_ONLY` handling and the final message

## Decisions Made

See key-decisions. The plan was followed as specified.

## Deviations from Plan

None - plan executed exactly as written. One small adjustment inside Task 1: the first draft of the comment above the macros mentioned `#[macro_export]`, which made the `macro_export` acceptance count 1. The comment was reworded ("crate-private and never exported") and the count is 0.

## Issues Encountered

- `cargo check --target wasm32-unknown-unknown` cannot run with the Homebrew cargo on this machine: the wasm32 target is not installed (`can't find crate for core`, in dependencies such as `cfg-if`). The plan does not list it as a verify for this plan. The phase gate in 96-02 needs it, so the target must be available there or the check run elsewhere.
- Plan start time was not captured at the very start; the duration is an estimate.

## Known Stubs

None.

## Threat Flags

None. No new endpoints, auth paths or file access. T-96-01 to T-96-04 are mitigated as the plan specifies (command compared with the workflow, `contents: read` asserted, fixture cases for the other four metrics, `if false` plus counter test).

## User Setup Required

None - no external service configuration required.

## Next Phase Readiness

Ready for 96-02 (CHANGELOG and contributor docs, phase gate). Open points: the new job has not run on GitHub yet, and the wasm32 check needs the target installed.

---
*Phase: 96-clippy-gate-without-default-features*
*Completed: 2026-12-24*

## Self-Check: PASSED

- FOUND: src/lib.rs, src/operations/survivor/age.rs, src/engines/gp/engine.rs, .github/workflows/rust-clippy.yml, .github/workflows/build-perf-gate.yml
- FOUND: c75d83d, 7021ff5 (ancestors of HEAD)
