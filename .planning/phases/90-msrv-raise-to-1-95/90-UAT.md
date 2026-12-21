---
status: testing
phase: 90-msrv-raise-to-1-95
source: [90-VERIFICATION.md]
started: 2026-12-21T13:39:38Z
updated: 2026-12-21T13:39:38Z
---

## Current Test

number: 1
name: MSRV job is green on GitHub Actions
expected: |
  On the pull request, the MSRV job passes and its toolchain guard step prints rustc 1.95.x.
awaiting: user response

## Tests

### 1. MSRV job is green on GitHub Actions
expected: On the pull request, the MSRV job passes and its toolchain guard step prints rustc 1.95.x (check with `GITHUB_TOKEN= gh pr checks <pr>`).
result: [pending]

### 2. Rust Clippy Check job is green and SARIF uploads
expected: On the same pull request, the Rust Clippy Check job passes and its SARIF upload step succeeds.
result: [pending]

## Summary

total: 2
passed: 0
issues: 0
pending: 2
skipped: 0
blocked: 0

## Gaps
