---
phase: 96-clippy-gate-without-default-features
verified: 2026-12-24T19:30:00Z
status: human_needed
score: 14/15 must-haves verified
covered_files:
  - .github/workflows/build-perf-gate.yml
  - .github/workflows/rust-clippy.yml
  - .planning/phases/96-clippy-gate-without-default-features/96-01-PLAN.md
  - .planning/phases/96-clippy-gate-without-default-features/96-01-SUMMARY.md
  - .planning/phases/96-clippy-gate-without-default-features/96-02-PLAN.md
  - .planning/phases/96-clippy-gate-without-default-features/96-02-SUMMARY.md
  - src/engines/gp/engine.rs
  - src/lib.rs
  - src/operations/survivor/age.rs
covered_digest: "v4:sha256:cb1284609eb9aeb92460652f23795f130040cb732854e4f59cd95f53f5d7e93a"
behavior_unverified: 0
overrides_applied: 0
unverified_prohibitions:
  - statement: "MUST NOT silence a finding instead of fixing it"
    tier: judgment
    flag: "unverified-prohibition - human review recommended (non-authoritative LLM-judge verdict: held; deterministic grep evidence below)"
  - statement: "MUST NOT relax the gate for any other metric, the 2 % tolerance or the baseline file"
    tier: judgment
    flag: "unverified-prohibition - human review recommended (non-authoritative LLM-judge verdict: held; fixture cases below)"
  - statement: "MUST NOT push, edit PR #302 or close GitHub #304 (96-01)"
    tier: judgment
    flag: "unverified-prohibition - human review recommended (non-authoritative LLM-judge verdict: held; no remote branch contains HEAD)"
  - statement: "MUST NOT write that build-perf-gate is green or its baseline settled (96-02)"
    tier: judgment
    flag: "unverified-prohibition - human review recommended (non-authoritative LLM-judge verdict: held; docs diff read)"
human_verification:
  - test: "After the user pushes milestone/v3.2.0, open the checks of PR #302. Look at `clippy_no_default` in 'Rust Clippy Check' and at the log of the step 'Check regression against baseline' in `build-perf-gate`."
    expected: "`clippy_no_default` is green. The gate log has a line starting 'REPORT-ONLY: test_suite_s: 395.0 ->' and none starting 'REGRESSION: test_suite_s'. `build-perf-gate` may be red for another metric (Phase 104)."
    why_human: "The job runs on GitHub only after a push, which has not happened. ROADMAP success criterion 2 and the `verification: backstop` truth of 96-02 require this evidence; local runs cannot stand in for it (CI uses current stable clippy, local is rustc/clippy 1.100.1)."
---

# Phase 96: Clippy Gate Without Default Features Verification Report

**Phase Goal:** A lint finding in the build without default features fails CI, and the time of the test suite no longer does.
**Verified:** 2026-12-24T19:30:00Z
**Status:** human_needed
**Re-verification:** No - initial verification

## Goal Achievement

### Observable Truths

| #  | Truth | Status | Evidence |
|----|-------|--------|----------|
| 1  | `cargo clippy --all-targets --no-default-features -- -D warnings` exits 0 (ROADMAP SC1, GATE-03) | VERIFIED | Command read out of `rust-clippy.yml` equals the string exactly; run through `bash -c` with own CARGO_TARGET_DIR: exit 0 |
| 2  | Nine findings fixed at the cause, nothing silenced (D-09) | VERIFIED | `git diff 7bd8e5a -- src tests benches examples` has 0 added `allow`/`expect` attributes; no `clippy.toml`, no `[lints]` in Cargo.toml (Cargo.toml diff-free); CI command carries no lint flag. Diff read: macro rewrite, `sort_by_key`, `&mut [T]` |
| 3  | Without `logging`, the log macros accept the four call forms and evaluate no argument (D-09) | VERIFIED | `log_disabled!` has three arms, each one `if false` block, recursion covers the fourth form. `cargo test --no-default-features --lib disabled_log`: `1 passed`. Test uses a counting closure as target, method and format arg, in statement and closure-body position; asserts counter == 0 |
| 4  | Message-only log call compiles with and without `logging` (edge: empty) | VERIFIED | Test calls `log_info!("only a message")` and `log_debug!(target: "t", "no arguments")` in the no-default build; default build compiles the same sites through `::log::*`; whole crate clippy-clean in both |
| 5  | Same-age individuals keep input order without `parallel`: `cross_build_pin` passes unedited (edge: ordering) | VERIFIED | `cross_build_pin` run in `--no-default-features` and default builds: `1 passed` each, no `got 0x`. `tests/test_rng_determinism.rs` unchanged since 7bd8e5a. `sort_by_key` is stable |
| 6  | `rust-clippy.yml` has job `clippy_no_default` running the command on every PR with no SARIF; `clippy_check` unchanged (D-08) | VERIFIED | YAML parsed: job present, `permissions == {contents: read}`, no step mentions sarif, no `continue-on-error`. Trigger is `pull_request` (no branch filter). `git diff` shows 0 removed lines in the file |
| 7  | The two clippy jobs have different concurrency groups (edge: adjacency) | VERIFIED | `rust-clippy-${{ github.ref }}` vs `rust-clippy-no-default-${{ github.ref }}` |
| 8  | `build-perf-gate` prints baseline, current and difference of `test_suite_s` and passes when it is the only metric over tolerance (ROADMAP SC3, GATE-04, D-01) | VERIFIED | Gate program extracted from the workflow and run on fixtures (own run of the 10-case script): `REPORT-ONLY: test_suite_s: 400 -> 900 (+125.0%)`, exit 0; +0.2 %, -100 % and null/zero-baseline cases also exit 0 |
| 9  | `dev_build_s`, `wasm_check_s`, `dep_count`, `public_api_hash` still fail the gate (ROADMAP SC3) | VERIFIED | Fixture cases: each of the four produces `REGRESSION: <metric>` and exit 1; with `test_suite_s` at +125 % and dev_build_s over, exit is 1. `TOLERANCE = 0.02` unchanged; `bench/build_perf.sh` and `.planning/baselines` diff-free |
| 10 | CHANGELOG `[3.2.0]` has a Phase 96 block (GATE-03, GATE-04) | VERIFIED | Block "Lint and build checks in CI (GitHub #304, Phase 96)" with three bullets present in diff |
| 11 | CONTRIBUTING, DEVELOPMENT, TESTING name both clippy commands and that CI enforces both (D-08) | VERIFIED | Diff read; TESTING names `clippy_check` and `clippy_no_default` and says only the first uploads SARIF |
| 12 | DEVELOPMENT.md says `test_suite_s` is report-only and why (D-01) | VERIFIED | Added sentence in the `build-perf-gate.yml` paragraph; does not claim the gate is green (prohibition respected) |
| 13 | README and getting-started describe the no-`logging` build as it is now (D-09) | VERIFIED | Text now: no message emitted, arguments checked at compile time, never evaluated; `LogObserver` sentence kept |
| 14 | Standard phase gate passes (matrix, golden, clippy x3, rustdoc, fmt, wasm32), pins unedited | VERIFIED (partly accepted) | Not re-run in full, per instruction. Last `src/` change is `c75d83d`; commits after it touch only docs/planning. Own re-runs: no-default clippy, no-default lib test, `cross_build_pin` x2. Pin/golden files and Cargo.toml diff-free against 7bd8e5a. Counts in 96-02-SUMMARY are the SUMMARY's claim |
| 15 | `clippy_no_default` is green on PR #302 after the milestone branch is pushed (ROADMAP SC2; `verification: backstop`) | ? UNCERTAIN (insufficient_spec) | Nothing pushed (`git branch -r --contains HEAD` empty). Presence and wiring of the job never qualify as evidence for a backstop truth. Routed to human verification |

**Score:** 14/15 truths verified (0 present, behavior-unverified; 1 awaiting human)

### "Fails CI" half, proven

In a scratch copy at `/Users/luis/.claude/jobs/4cc5a17a/tmp/scratch` (own `CARGO_TARGET_DIR`, working tree untouched), `age.rs` line 35 was reverted to `sort_by(|a, b| a.age().cmp(&b.age()))`. That line is the sequential branch, compiled only without `parallel`:

| Command | Result |
|---------|--------|
| `cargo clippy --all-targets --no-default-features -- -D warnings` | exit 101, `error: consider using sort_by_key` at `age.rs:35` |
| `cargo clippy --all-targets -- -D warnings` | exit 0 (finding invisible) |
| `cargo clippy --all-targets --all-features -- -D warnings` | exit 0 (finding invisible; this is what `clippy_check` runs) |

So the new command is non-zero on a finding the old job cannot see. The job runs that exact command with no `continue-on-error`, so a non-zero exit fails the job. Whether that check blocks merge depends on branch protection, a repository setting outside this phase (review IN-05).

### Required Artifacts

| Artifact | Expected | Status | Details |
|----------|----------|--------|---------|
| `src/lib.rs` | `log_disabled` macro, four re-exports, inline test | VERIFIED | 9 occurrences, `macro_export` count 0, test module present and passing |
| `src/operations/survivor/age.rs` | stable `sort_by_key` on the sequential line | VERIFIED | 1 occurrence; parallel line untouched (IN-01, Phase 90 D-07) |
| `src/engines/gp/engine.rs` | `&mut [GpChromosome<N>]` | VERIFIED | Diff one line; old signature gone |
| `.github/workflows/rust-clippy.yml` | job `clippy_no_default` | VERIFIED | +31 lines, 0 removed |
| `.github/workflows/build-perf-gate.yml` | `REPORT_ONLY` | VERIFIED | `REPORT_ONLY = {"test_suite_s"}`, label `REPORT-ONLY`, message "all gated metrics within tolerance" |
| `CHANGELOG.md`, `docs/DEVELOPMENT.md`, `docs/TESTING.md` | block / commands / job name | VERIFIED | Contents read in diff |

### Key Link Verification

| From | To | Via | Status | Details |
|------|----|-----|--------|---------|
| `truncation.rs` and other call sites | `src/lib.rs` | `crate::log_*!` -> `log_disabled` | WIRED | Whole lib and all targets lint clean without `logging`; the unused-variable findings are gone |
| `rust-clippy.yml` | no-default build | `--no-default-features` | WIRED | Command equals the string; own run exit 0, scratch regression exit 101 |
| `build-perf-gate.yml` | `v3.1.0-baseline.json` | gate program reads it | WIRED | Fixtures wrote that file name and the extracted program consumed it |
| `docs/TESTING.md` | `rust-clippy.yml` | job name and command | WIRED | `clippy_no_default` and command identical |
| `docs/DEVELOPMENT.md` | `build-perf-gate.yml` | `test_suite_s` | WIRED | Matches `REPORT_ONLY` |

### Data-Flow Trace (Level 4)

Not applicable: CI configuration, a compile-time macro and docs; no rendered dynamic data.

### Behavioral Spot-Checks

| Behavior | Command | Result | Status |
|----------|---------|--------|--------|
| No-default clippy clean | command from workflow | exit 0 | PASS |
| Disabled macros evaluate nothing | `cargo test --no-default-features --lib disabled_log` | 1 passed | PASS |
| Stable tie order | `cross_build_pin`, both builds | 1 passed each | PASS |
| Gate fixtures (10) | extracted program in tmp dir | `gate checks: 10 passed` | PASS |
| Finding is caught | scratch with reverted `age.rs` | exit 101 | PASS |

### Probe Execution

None declared by either plan and no `scripts/*/tests/probe-*.sh` exist. SKIPPED.

### Requirements Coverage

| Requirement | Source Plan | Description | Status | Evidence |
|-------------|-------------|-------------|--------|----------|
| GATE-03 | 96-01, 96-02 | no-default clippy passes and CI runs it | LOCALLY SATISFIED; CI result pending | Truths 1-7, 15. Green check on PR #302 unobserved |
| GATE-04 | 96-01, 96-02 | `test_suite_s` report-only in `build-perf-gate` | SATISFIED | Truths 8, 9, 12 |

Both IDs appear in both PLAN frontmatters and in REQUIREMENTS.md (lines 53-54, traceability lines 146-147). No orphaned requirement for Phase 96. Note: REQUIREMENTS.md already ticks GATE-03 `[x]` and "Complete"; that is ahead of the open PR #302 check.

### Anti-Patterns Found

| File | Line | Pattern | Severity | Impact |
|------|------|---------|----------|--------|
| (changed src/yml) | - | TBD/FIXME/XXX/TODO/HACK in added lines | none found | - |
| `.github/workflows/rust-clippy.yml` | 74-75 | mold install is unused by a check-only job (review WR-01, open) | Info | CI time only; plan asked for the step |
| `.github/workflows/build-perf-gate.yml` | 11-14 | no `timeout-minutes` / `concurrency` (WR-02, pre-existing) | Info | Out of scope; Phase 104 |
| `src/operations/survivor/age.rs` | 33 | parallel branch left as `par_sort_by` (IN-01) | Info | By decision, Phase 90 D-07 |

No blockers.

### Prohibitions (judgment tier, non-authoritative verdicts)

All four held on the evidence. Each is flagged `unverified-prohibition - human review recommended` per the autonomous-mode rule, because judgment-tier items are never authoritative. Evidence: no added `allow`/`expect`, no lint table, no `clippy.toml`, no flag in the command; tolerance, harness, baseline and the other four metrics intact (fixtures); no remote branch contains HEAD and no push or `gh` call is recorded in the phase commits; docs diff contains no claim that the gate is green.

### Human Verification Required

#### 1. `clippy_no_default` on PR #302

**Test:** After pushing `milestone/v3.2.0`, open the checks of PR #302. Find `clippy_no_default` in "Rust Clippy Check" and the log of "Check regression against baseline" in `build-perf-gate`.
**Expected:** `clippy_no_default` green. Gate log has `REPORT-ONLY: test_suite_s: 395.0 ->` and no `REGRESSION: test_suite_s`. The gate may be red for another metric (Phase 104).
**Why human:** Needs a push, which is the user's decision. CI uses current stable clippy; the local evidence is on 1.100.1, so a newer lint could still fire.

### Gaps Summary

No gaps. All locally checkable must-haves hold, and the "fails CI" half was demonstrated with a scratch regression. One must-have (ROADMAP SC2, the tagged backstop truth) cannot be resolved until the branch is pushed, so the status is `human_needed`, not `passed`. GitHub #304 should not be closed until that check is seen green.

---

_Verified: 2026-12-24T19:30:00Z_
_Verifier: Claude (gsd-verifier)_
