---
phase: 90-msrv-raise-to-1-95
reviewed: 2026-12-21T00:00:00Z
depth: standard
files_reviewed: 10
files_reviewed_list:
  - Cargo.toml
  - .github/workflows/msrv.yml
  - .github/workflows/rust-clippy.yml
  - src/engines/ga/memetic.rs
  - src/engines/ga/mod.rs
  - src/engines/gp/node.rs
  - src/operations/crossover/cycle.rs
  - src/operations/local_search/permutation_hill_climbing.rs
  - tests/engines/test_local_search_stats.rs
  - tests/gp.rs
findings:
  critical: 0
  warning: 2
  info: 3
  total: 5
status: issues_found
---

# Phase 90: Code Review Report

**Reviewed:** 2026-12-21
**Depth:** standard
**Files Reviewed:** 10
**Status:** issues_found

## Summary

Reviewed the diff against `210db90` for the MSRV raise to 1.95, the new `msrv.yml` workflow, the clippy workflow move to `dtolnay/rust-toolchain@stable`, the `serde_stacker` move to dev-dependencies, and the four `is_multiple_of` rewrites. I found no blockers.

**`is_multiple_of` semantics.** All four rewrites are semantically safe:
- `memetic.rs:77` — `interval == 0` short-circuits first, so `is_multiple_of(0)` is never reached.
- `ga/mod.rs:2325` — `window_size` is `usize`. `constraints.rs:257` rejects `window_size == 0` in validation. If 0 slipped through, the old `% 0` would have panicked and the new call would return `generation == 0`. Because `generation > 0` already guards that branch, it would silently never fire. This is not a regression.
- `cycle.rs:59` — `cycle_count` is an explicit `usize`.
- `permutation_hill_climbing.rs:290` — the divisor is the literal `8`.
- `is_multiple_of` is stable on unsigned integers, so 1.95 is sufficient, and there are no signedness problems. `cargo clippy --all-targets --all-features` on the local toolchain (rustc 1.100.1) is clean.

**serde_stacker.** No code under `src/` references `serde_stacker`. The only hits are rustdoc comments in `src/engines/gp/node.rs`. `Cargo.toml` uses `dep:` syntax, so no implicit feature remains. The only real use is `tests/gp.rs`, which is gated by `#[cfg(feature = "serde")]` and resolves through the new dev-dependency. Downstream builds under `serde` are not broken. README, `docs/gp.md` and CHANGELOG are updated consistently.

**CI.** `dtolnay/rust-toolchain@1.95` exists (the `1.95` and `1.95.0` branches are present upstream). The rust-version match step is correct for `"1.95"` against `rustc 1.95.x`. `Cargo.lock` is gitignored, so `CARGO_RESOLVER_INCOMPATIBLE_RUST_VERSIONS=fallback` does apply to fresh resolution on each run. The remaining concerns are CI robustness and stale docs.

## Warnings

### WR-01: `upload-sarif@v2` is deprecated and likely broken in the touched clippy workflow

**File:** `.github/workflows/rust-clippy.yml:30`
**Issue:** This phase modernized `checkout` (v2 to v4) and the toolchain action in this file. It left `github/codeql-action/upload-sarif@v2` in place. CodeQL Action v1 and v2 are deprecated by GitHub. The SARIF upload step can fail or warn once v2 is retired, which turns the clippy check red for reasons unrelated to code quality. The `clippy-sarif sarif-fmt` pipeline also has no `-D warnings`, so the job does not gate on lint failures. The SARIF upload is the only reporting path.
**Fix:**
```yaml
      - name: Upload SARIF file
        uses: github/codeql-action/upload-sarif@v3
        with:
          sarif_file: results.sarif
```
Also consider `cargo install --locked clippy-sarif sarif-fmt` for reproducibility.

### WR-02: No `timeout-minutes` or `concurrency` on the new `msrv.yml` job (and none on the clippy job)

**File:** `.github/workflows/msrv.yml:8-17`, `.github/workflows/rust-clippy.yml:10`
**Issue:** The new `msrv` job runs `cargo check` for four configurations, two `cargo test` runs, an apt install and a wasm build. It has no job-level `timeout-minutes`, so a hung build or test occupies a runner for the 6-hour default. There is no `concurrency` group with `cancel-in-progress`, so every push to a PR branch stacks a full MSRV run. The clippy job has the same gap.
**Fix:**
```yaml
jobs:
  msrv:
    timeout-minutes: 30
    concurrency:
      group: msrv-${{ github.ref }}
      cancel-in-progress: true
```

## Info

### IN-01: `msrv.yml` coverage and trigger gaps

**File:** `.github/workflows/msrv.yml:3-5, 51-60`
**Issue:** The workflow triggers only on `pull_request` to `main` and `milestone/**`. It has no `push` or scheduled trigger. An MSRV regression introduced by a dependency's semver-compatible update, in a lockfile that is regenerated every run, will not be detected until the next PR. `cargo check` also does not build examples or benches, and `cargo test` does not build benches. `--all-targets` would catch MSRV breakage there. The wasm step checks only `--lib`.
**Fix:** Add `schedule: - cron: "0 5 * * 1"` and `workflow_dispatch:`. Consider `cargo check --all-targets` for the default-features step.

### IN-02: Stale MSRV in `AGENTS.md`

**File:** `AGENTS.md:72`
**Issue:** `AGENTS.md` still says `MSRV: 1.81.0`, while `Cargo.toml`, README and the docs now say 1.95. The file is outside the review scope but belongs to the same phase, and agents read it as authoritative.
**Fix:** Update it to `1.95`.

### IN-03: Inconsistent `is_multiple_of` adoption

**File:** `src/operations/local_search/adapter.rs:89`, `src/operations/local_search/simulated_annealing.rs:346,424`, `tests/engines/test_local_search_stats.rs:889`
**Issue:** `permutation_hill_climbing.rs` was converted to `evaluated.is_multiple_of(8)`. The same `% 8 == 0 && ctx.expired()` throttle pattern still appears in `adapter.rs` and `simulated_annealing.rs`. Clippy (1.100.1) does not flag them, so this is cosmetic. The mixed styles for one idiom are a minor maintainability issue.
**Fix:** Convert the sibling sites for consistency, or leave as is.

---

_Reviewed: 2026-12-21_
_Reviewer: Claude (gsd-code-reviewer)_
_Depth: standard_
