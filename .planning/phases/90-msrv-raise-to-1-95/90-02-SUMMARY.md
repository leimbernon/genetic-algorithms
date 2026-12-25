---
phase: 90-msrv-raise-to-1-95
plan: 02
subsystem: infra
tags: [clippy, lint-baseline, serde_stacker, ci, github-actions]
requires: ["90-01"]
provides:
  - "Zero-warning cargo clippy --all-targets (default and --all-features) on stable 1.100"
  - "serde_stacker as dev-dependency only; serde feature = dep:serde + dep:serde_json"
  - "rust-clippy.yml on dtolnay/rust-toolchain@stable and actions/checkout@v4"
affects: [90-03]
tech-stack:
  added: []
  patterns: ["unwrap_or_else(|| panic!(..)) instead of expect(&format!(..))", "is_multiple_of for unsigned divisibility checks"]
key-files:
  created: []
  modified:
    - Cargo.toml
    - tests/engines/test_local_search_stats.rs
    - tests/gp.rs
    - src/engines/gp/node.rs
    - src/engines/ga/memetic.rs
    - src/engines/ga/mod.rs
    - src/operations/crossover/cycle.rs
    - src/operations/local_search/permutation_hill_climbing.rs
    - .github/workflows/rust-clippy.yml
key-decisions:
  - "Fixed code, no lint suppression: no allow/expect attributes, no [lints] table, no clippy.toml (D-07)"
  - "serde_stacker moved to [dev-dependencies] with the same 0.1 requirement; public API and feature names unchanged (D-08)"
  - "Four manual_is_multiple_of findings that only fire once rust-version is 1.95 were fixed in src/ (see deviations)"
requirements-completed: [MSRV-03]
duration: 40min
completed: 2026-12-21
status: complete
actuals:
  tokens: 3000
  tasks: 2
  commits: 2
plan_head_before: c3fbd948c9738473c82292e945298d31900162da
plan_head_after: 401947286f0f44d8daf509b90eabc354a31ed709
commits: 2
---

# Phase 90 Plan 02: Stable lint baseline and clippy workflow Summary

**Stable clippy over all targets prints zero warnings (the cargo unused-dependency warning included), serde_stacker lives only in dev-dependencies, and rust-clippy.yml moved off the archived actions-rs action.**

## Tasks

| Task | Name | Commit |
|------|------|--------|
| 1 | Fix stable clippy warnings; move serde_stacker to dev-dependencies | 5338572 |
| 2 | rust-clippy.yml to dtolnay/rust-toolchain@stable + checkout@v4; run full gate | 4019472 |

## What changed

- tests/engines/test_local_search_stats.rs: removed redundant `use serde_json;`; two `expect(&format!(..))` became `unwrap_or_else(|| panic!(..))` (rustfmt layout).
- Cargo.toml: `serde = ["dep:serde", "dep:serde_json"]`; optional serde_stacker removed from `[dependencies]`; `serde_stacker = "0.1"` added to `[dev-dependencies]`.
- Doc wording: tests/gp.rs design note and src/engines/gp/node.rs now tell users to add `serde_stacker` to their own dependencies.
- rust-clippy.yml: `actions/checkout@v4`; new step "Install stable toolchain with clippy and rustfmt" using `dtolnay/rust-toolchain@stable`. Nothing else in the file changed.

## Verification

Stable (Homebrew rustc 1.100.1):
- `cargo clippy --all-targets` and `--all-features`: 0 warning/error lines
- `cargo test --quiet`: 37 `test result: ok`, exit 0
- `cargo test --quiet --features serde`: 37 `test result: ok`, exit 0
- `cargo test --test golden_tests`: ok
- `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps`: exit 0
- `cargo test --features serde --test gp`: 21 passed; `local_search_stats` filter: 26 passed

1.95 (rustc 1.95.0, confirmed with `rustc -vV`): `cargo check` `--no-default-features`, `--all-features`, `--target wasm32-unknown-unknown --lib` ok; `cargo test --quiet` and `cargo test --quiet --features serde` each 37 `test result: ok`, 0 FAILED.

## Deviations from Plan

**1. [Rule 1 - Bug/lint] Four `manual_is_multiple_of` clippy warnings in src/**
- **Found during:** Task 1 verify. They did not appear in the plan-time baseline (measured at ecc8896, before rust-version was raised); clippy's `manual_is_multiple_of` is gated on the declared MSRV, so 90-01's `rust-version = "1.95"` enabled it.
- **Fix:** replaced `x % n == 0` with `x.is_multiple_of(n)` at src/engines/ga/memetic.rs:77, src/engines/ga/mod.rs:2325, src/operations/crossover/cycle.rs:59, src/operations/local_search/permutation_hill_climbing.rs:290. Behaviour is identical for unsigned operands; the only difference is `window_size == 0` in mod.rs, which previously panicked on division by zero and is now a no-op (generation > 0 guard).
- **Consequence:** the plan's acceptance guard "src/ changes are doc comments only" no longer holds. The src diff is the four one-line lint fixes above plus the node.rs doc lines; no public signature, attribute or derive changed.
- **Commit:** 5338572

**2. wasm32 check on stable 1.100 not runnable locally**
- Homebrew rustc 1.100.1 has no wasm32-unknown-unknown std, and the rustup `stable` toolchain here is 1.94.1 (below the 1.95 MSRV); nightly also lacks the target. The wasm32 lib check was run on 1.95 (passes, before and after the change). The stable wasm check is covered by .github/workflows/wasm-check.yml in CI.

## Deferred / observations

- tests/operations/test_local_search.rs::contract_runs_under_every_strategy is flaky (pre-existing, noted in 90-01); it passed in every run here.
- rust-clippy.yml pipes clippy into sarif-fmt so CI warnings do not fail the job (observation only, out of scope per D-06).

## Known Stubs

None.

## Threat Flags

None.

## Self-Check: PASSED

- Commits 5338572 and 4019472 are ancestors of HEAD; modified files exist; `git status --short` was clean after commit 2.
