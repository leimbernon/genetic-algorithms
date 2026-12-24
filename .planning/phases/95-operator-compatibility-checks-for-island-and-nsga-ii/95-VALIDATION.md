---
phase: "95"
slug: "operator-compatibility-checks-for-island-and-nsga-ii"
status: validated
nyquist_compliant: true
wave_0_complete: true
created: "2026-12-24"
---

# Phase 95 — Validation Strategy

Reconstructed after execution from the plans and summaries.

## Test Infrastructure

| Property | Value |
|----------|-------|
| **Framework** | Built-in `cargo test` (libtest) |
| **Config file** | `Cargo.toml` |
| **Quick run command** | `cargo test --test test_engines operator_compat && cargo test --test test_traits check_operators` |
| **Full suite command** | the three verify commands of 95-02 Task 3 |

## Per-Task Verification Map

| Requirement | Behavior | Test Type | Automated Command | Status |
|-------------|----------|-----------|-------------------|--------|
| OPC-01, OPC-02 | `IslandGa` rejects an invalid crossover or mutation from `build()`, `validate()` and `run()`, for every config, and keeps the older errors | integration | `cargo test --test test_engines test_island::operator_compat` | ✅ green |
| OPC-01, OPC-02 | The same on `Nsga2Ga` and `IslandNsga2Ga` | integration | `cargo test --test test_engines nsga2::operator_compat` | ✅ green |
| OPC-01 | `check_operators`: default, overrides, the limit for custom types, no new bound | integration + doctest | `cargo test --test test_traits check_operators` and `cargo test --doc` | ✅ green |
| OPC-03 | CHANGELOG and MIGRATION record the behaviour change | grep | the acceptance criteria of 95-02 Task 2 | ✅ green |

## Manual-Only Verifications

None. Whether the wording of the docs overstates the check was judged by the code review.

## Validation Sign-Off

- [x] All tasks have `<automated>` verify
- [x] No watch-mode flags
- [x] `nyquist_compliant: true` set in frontmatter

**Approval:** 0 gaps found. Gate results are in 95-02-SUMMARY.md; the full `cargo test` was run again after the review fixes and passed.
