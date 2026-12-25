---
phase: "96"
slug: "clippy-gate-without-default-features"
status: validated
nyquist_compliant: true
wave_0_complete: true
created: "2026-12-24"
---

# Phase 96 — Validation Strategy

Reconstructed after execution from the plans and summaries.

## Test Infrastructure

| Property | Value |
|----------|-------|
| **Framework** | Built-in `cargo test` (libtest), clippy, and the ten fixture cases of 96-01 Task 2 for the gate program |
| **Config file** | `Cargo.toml` |
| **Quick run command** | `cargo clippy --all-targets --no-default-features -- -D warnings && cargo test --no-default-features --lib disabled_log` |
| **Full suite command** | the four verify commands of 96-02 Task 2 |

## Per-Task Verification Map

| Requirement | Behavior | Test Type | Automated Command | Status |
|-------------|----------|-----------|-------------------|--------|
| GATE-03 | clippy passes without default features, with the exact command of the workflow | lint | first verify command of 96-01 Task 1 | ✅ green |
| GATE-03 | the disabled log macros accept the four call forms and evaluate nothing | unit | `cargo test --no-default-features --lib disabled_log` | ✅ green |
| GATE-03 | ties in the age sort keep their order without `parallel` | integration | `cargo test --no-default-features --test test_rng_determinism cross_build_pin` | ✅ green |
| GATE-03 | the new job is separate, has read-only permissions and uploads no SARIF | config check | the YAML assertion of 96-01 Task 1 | ✅ green |
| GATE-04 | `test_suite_s` is printed and never fails; the other four metrics still fail | fixture | the ten cases of 96-01 Task 2 | ✅ green |

## Manual-Only Verifications

| Behavior | Requirement | Why Manual | Test Instructions |
|----------|-------------|------------|-------------------|
| `clippy_no_default` is green on PR #302 and the gate log shows `REPORT-ONLY: test_suite_s` | GATE-03, GATE-04 | the jobs run on GitHub only after a push | the human check of 96-02 Task 2 |

The gate fixtures live in the plan, not in the repository; nothing runs them again when the workflow is edited.

## Validation Sign-Off

- [x] All tasks have `<automated>` verify
- [x] No watch-mode flags
- [x] `nyquist_compliant: true` set in frontmatter

**Approval:** 0 gaps found. Gate results are in 96-02-SUMMARY.md.
