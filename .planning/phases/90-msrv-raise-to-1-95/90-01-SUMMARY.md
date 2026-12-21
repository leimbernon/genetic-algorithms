---
phase: 90-msrv-raise-to-1-95
plan: 01
subsystem: infra
tags: [msrv, ci, github-actions, rust-toolchain]
requires: []
provides:
  - "Cargo.toml rust-version = 1.95 (edition 2021 unchanged)"
  - "Dedicated MSRV CI workflow .github/workflows/msrv.yml pinned to dtolnay/rust-toolchain@1.95"
affects: [90-02, 90-03]
tech-stack:
  added: []
  patterns: ["single-line MSRV bump via one uses: line", "toolchain-guard step comparing rustc to Cargo.toml rust-version"]
key-files:
  created: [.github/workflows/msrv.yml]
  modified: [Cargo.toml]
key-decisions:
  - "Stayed on edition 2021 (D-01); MSRV job sets no warnings-as-errors flag (D-05)"
  - "CARGO_RESOLVER_INCOMPATIBLE_RUST_VERSIONS=fallback because Cargo.lock is not committed"
requirements-completed: [MSRV-01, MSRV-02]
duration: 25min
completed: 2026-12-21
status: complete
actuals:
  tokens: 2000
  tasks: 2
  commits: 2
plan_head_before: 210db9024f583fd3966d538d7777baf69d8986a6
plan_head_after: 026a4483f14d47bc292ab2f9c35ebef0fe96396b
commits: 2
---

# Phase 90 Plan 01: MSRV 1.95 declaration and CI workflow Summary

**Cargo.toml now declares rust-version 1.95, and a new msrv.yml workflow pinned to dtolnay/rust-toolchain@1.95 runs check and test with a toolchain-vs-manifest guard.**

## Tasks

| Task | Name | Commit |
|------|------|--------|
| 1 (tracer) | Declare 1.95, create msrv.yml (default-feature check + test, toolchain guard), prove on local 1.95 | 784e49e |
| 2 | Expand msrv.yml to full D-03 set; prove all feature-matrix rows and wasm32 lib checks on 1.95 | 026a448 |

## Verification on a real 1.95 toolchain (rustc 1.95.0 59807616e 2026-04-14)

- `cargo check` default, `--no-default-features`, `--all-features`, `--target wasm32-unknown-unknown --lib`: all ok
- `cargo test --test golden_tests`: 4 passed
- `cargo test --quiet` for 9 rows (default, serde, visualization, benchmarks, observer-tracing, observer-metrics, all-features, no-default-features, no-default-features + logging): each 37 `test result: ok` lines, 0 FAILED, 0 `error[E`
- `cargo check --target wasm32-unknown-unknown --lib --features serde` and `--features visualization`: ok
- msrv.yml structure checks (yaml parse, D-03 run lines present, no continue-on-error, only the `uses:` line contains 1.95): pass

## Deviations from Plan

**1. [Rule 3 - Blocking] `rustup run 1.95 cargo ...` did not use the 1.95 compiler on this machine**
- **Found during:** Task 2 (wasm32 check failed with E0463 "can't find crate for core")
- **Issue:** Homebrew's `/opt/homebrew/bin` precedes the toolchain on PATH inside `rustup run`, so cargo 1.95 invoked Homebrew rustc 1.100.1. The earlier `cargo check` / `golden_tests` runs via `rustup run 1.95 cargo` were therefore on rustc 1.100.1, not 1.95.
- **Fix:** Re-ran every command with `PATH=<1.95 toolchain>/bin:$PATH` and `RUSTUP_TOOLCHAIN=1.95`, confirming `rustc -vV` reports 1.95.0. All results above are from that corrected setup. No source changes were needed.
- **Files modified:** none

**2. Task 1 commit used a reduced msrv.yml, Task 2 the full file** (as planned); no deviation in content.

## Deferred / Out-of-scope observations

- `tests/operations/test_local_search.rs::contract_runs_under_every_strategy` is flaky (observed `left: 12, right: 15` in 1 of ~4 runs, on both 1.95 and stable 1.100.1 with `--features observer-tracing`). Likely shared global `rng::set_seed` across parallel tests. Pre-existing, unrelated to MSRV. Not fixed here.

## Backstop truth (not yet verifiable)

The MSRV workflow passing on the PR into milestone/v3.2.0 can only be confirmed once the PR is open (`GITHUB_TOKEN= gh pr checks <pr>`).

## Known Stubs

None.

## Threat Flags

None. msrv.yml uses `pull_request` only, `permissions: contents: read`, no secrets, and reuses already-trusted action refs.

## Self-Check: PASSED

- .github/workflows/msrv.yml exists; Cargo.toml has `rust-version = "1.95"` and `edition = "2021"`
- Commits 784e49e and 026a448 are ancestors of HEAD
