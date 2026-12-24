---
status: complete
phase: 90-msrv-raise-to-1-95
source: [90-VERIFICATION.md]
started: 2026-12-21T13:39:38Z
updated: 2026-12-24T16:30:00Z
---

## Current Test

[testing complete]

## Tests

### 1. MSRV job is green on GitHub Actions
expected: On the pull request, the MSRV job passes and its toolchain guard step prints rustc 1.95.x (check with `GITHUB_TOKEN= gh pr checks <pr>`).
result: pass
evidence: "PR #302, https://github.com/leimbernon/genetic-algorithms/actions/runs/51619465956 (rustc 1.95.0)"
local_check: "2026-12-24 local stand-in PASS on rustc 1.95.0: check, check --all-targets, --no-default-features, --all-features, wasm32 --lib, test, test --features serde. Still needs the CI run on the milestone PR."

### 2. Rust Clippy Check job is green and SARIF uploads
expected: On the same pull request, the Rust Clippy Check job passes and its SARIF upload step succeeds.
result: pass
evidence: "PR #302, https://github.com/leimbernon/genetic-algorithms/actions/runs/51619465766"
local_check: "2026-12-24 local stand-in PASS: cargo clippy --all-targets --all-features -- -D warnings is clean on rustc 1.94.1 and 1.100.1. SARIF upload not tested locally (clippy-sarif not installed). Still needs the CI run on the milestone PR."

## Summary

total: 2
passed: 2
issues: 0
pending: 0
skipped: 0
blocked: 0

## Gaps
