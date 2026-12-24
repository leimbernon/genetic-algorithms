---
status: testing
phase: 96-clippy-gate-without-default-features
source: [96-VERIFICATION.md]
started: 2026-12-24T18:39:10Z
updated: 2026-12-24T18:39:10Z
---

## Current Test

number: 1
name: The two CI changes on PR #302 after pushing milestone/v3.2.0
expected: |
  `clippy_no_default` is green in "Rust Clippy Check". The log of "Check regression against baseline" in `build-perf-gate` has a line starting with "REPORT-ONLY: test_suite_s: 395.0 ->" and none starting with "REGRESSION: test_suite_s". The job itself may be red because of another metric (Phase 104).
awaiting: user response

## Tests

### 1. The two CI changes on PR #302 after pushing milestone/v3.2.0
expected: `clippy_no_default` is green in "Rust Clippy Check". The log of "Check regression against baseline" in `build-perf-gate` has a line starting with "REPORT-ONLY: test_suite_s: 395.0 ->" and none starting with "REGRESSION: test_suite_s". The job itself may be red because of another metric (Phase 104).
result: [pending]

## Summary

total: 1
passed: 0
issues: 0
pending: 1
skipped: 0
blocked: 0

## Gaps
