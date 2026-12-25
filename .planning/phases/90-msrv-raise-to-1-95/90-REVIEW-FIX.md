---
phase: 90-msrv-raise-to-1-95
fixed_at: 2026-12-21T14:00:00Z
review_path: /Users/luis/PROYECTOS/genetic-algorithms/.planning/phases/90-msrv-raise-to-1-95/90-REVIEW.md
iteration: 1
findings_in_scope: 5
fixed: 5
skipped: 0
status: all_fixed
---

# Phase 90: Code Review Fix Report

**Fixed at:** 2026-12-21
**Source review:** /Users/luis/PROYECTOS/genetic-algorithms/.planning/phases/90-msrv-raise-to-1-95/90-REVIEW.md
**Iteration:** 1

**Summary:**
- Findings in scope: 5
- Fixed: 5 (IN-01 partially, see below)
- Skipped: 0

Verification ran in an isolated worktree (`.claude/worktrees/rf-90-...`, now removed) using shared scratch target dirs, then the commits were fast-forwarded onto `milestone/v3.2.0`. Rust gates ran on stable 1.100.1 and on real rustc 1.95.0 (via the `c195.sh` wrapper, with `CARGO_RESOLVER_INCOMPATIBLE_RUST_VERSIONS=fallback`).

## Fixed Issues

### WR-01: `upload-sarif@v2` is deprecated and likely broken in the touched clippy workflow

**Files modified:** `.github/workflows/rust-clippy.yml`
**Commit:** a61c3de
**Applied fix:**
- Bumped `github/codeql-action/upload-sarif` from `@v2` to `@v4`. The review suggested `@v3`, but `v4` exists upstream and is the current major, so it was used instead.
- The old `cargo clippy ... | clippy-sarif | tee | sarif-fmt` pipeline took its exit status from the last pipe stage, so clippy warnings or build failures never failed the job. Clippy is now its own step, `cargo clippy --all-targets --all-features --message-format=json -- -D warnings > clippy.json`. Its output goes to a file, so the step's exit status is clippy's own.
- The SARIF conversion and upload steps use `if: ${{ !cancelled() && steps.clippy.conclusion != 'skipped' }}`. Findings still reach code scanning when clippy fails, and the job stays red because the clippy step failed.
- `cargo install --locked clippy-sarif sarif-fmt`.
- Added `libfontconfig1-dev` (alongside mold). `--all-features` needs it, and `feature-matrix.yml` and `msrv.yml` already install it. It was likely masked before because build failures never failed the job.
- Verified locally with `clippy-sarif` and `sarif-fmt` installed to the scratchpad. Clean tree: clippy exit 0. With a probe warning injected: exit 101, and SARIF was still produced with `sarif-fmt` output. The probe was reverted.

### WR-02: No `timeout-minutes` or `concurrency` on the new `msrv.yml` job (and none on the clippy job)

**Files modified:** `.github/workflows/msrv.yml`, `.github/workflows/rust-clippy.yml`
**Commit:** ec7d83c
**Applied fix:** Job-level `timeout-minutes` (45 for msrv, 30 for clippy) and `concurrency` groups (`msrv-${{ github.ref }}` and `rust-clippy-${{ github.ref }}`) with `cancel-in-progress: true`. Both files parse as YAML.

### IN-01: `msrv.yml` coverage and trigger gaps

**Files modified:** `.github/workflows/msrv.yml`
**Commit:** f59f06f
**Applied fix:** Added a separate step `cargo check --all-targets`, which covers tests, examples and benches. It passed on real rustc 1.95.0 before being added. The required standalone `run:` lines are unchanged, there is no `continue-on-error`, and "1.95" appears only on the `uses: dtolnay/rust-toolchain@1.95` line.
**Not applied:** The `schedule` and `workflow_dispatch` triggers. D-04 locks the triggers to `pull_request` on `main` and `milestone/**`, so adding them would change a locked decision. If a weekly run is wanted, that is a decision to reopen. Widening the wasm step beyond `--lib` was also left alone, since D-03 fixes that coverage.

### IN-02: Stale MSRV in `AGENTS.md`

**Files modified:** `AGENTS.md`
**Commit:** aaef22b
**Applied fix:** `MSRV: 1.81.0` changed to `1.95`.

### IN-03: Inconsistent `is_multiple_of` adoption

**Files modified:** `src/operations/local_search/adapter.rs`, `src/operations/local_search/simulated_annealing.rs`, `tests/engines/test_local_search_stats.rs`
**Commit:** 68ab5b4
**Applied fix:** Converted `iter % 8 == 0`, `sample % 8 == 0`, `step % 8 == 0` and `(i + 1) % 3 == 0` to `is_multiple_of`. All operands are `usize` and the divisors are non-zero literals, so semantics are unchanged. The three rewrites in `adapter.rs` and `simulated_annealing.rs` are throttle checks only, as in `permutation_hill_climbing.rs`.
**Verification:** `cargo check --all-targets` on 1.95.0. `cargo clippy --all-targets --all-features -- -D warnings` and `cargo fmt --check` clean on stable. Local search tests pass on stable: lib 13/13, `test_engines local_search` 54/54, `test_operations local_search` 50/50 (also on 1.95), and `test_local_search_baseline` and `test_local_search_determinism` pass. `contract_runs_under_every_strategy` passed on 5 repeated runs with no intermittent failure.

---

_Fixed: 2026-12-21_
_Fixer: Claude (gsd-code-fixer)_
_Iteration: 1_
