---
phase: 96-clippy-gate-without-default-features
reviewed: 2026-12-24T00:00:00Z
depth: standard
files_reviewed: 11
files_reviewed_list:
  - .github/workflows/build-perf-gate.yml
  - .github/workflows/rust-clippy.yml
  - CHANGELOG.md
  - CONTRIBUTING.md
  - README.md
  - docs/DEVELOPMENT.md
  - docs/TESTING.md
  - docs/getting-started.md
  - src/engines/gp/engine.rs
  - src/lib.rs
  - src/operations/survivor/age.rs
findings:
  critical: 0
  warning: 3
  info: 5
  total: 8
  necessity: 1
status: issues_found
---

# Phase 96: Code Review Report

**Reviewed:** 2026-12-24
**Depth:** standard
**Files Reviewed:** 11
**Status:** issues_found

## Summary

Scope was the diff against `1bd0800`. The locked decisions (D-01 report-only `test_suite_s`, D-08 second clippy job without SARIF, D-09 fix at the cause with no `allow`) are implemented as written. No new `#[allow]` or `#[expect]` appears anywhere in the phase diff.

Verified by running, with a separate target dir:
- `cargo clippy --all-targets --no-default-features -- -D warnings`: clean.
- `cargo clippy --all-targets --no-default-features --features logging -- -D warnings`: clean.
- `cargo clippy --all-targets --no-default-features --features parallel -- -D warnings`: clean.

The `log_disabled!` macro is correct for the four call forms in the crate (`"fmt"`, `target: ..`, `target = .., method = ..; "fmt"`, `target: .., method = ..; "fmt"`). The arm order is sound: arm 1 needs a literal `target:`, arm 2 needs `ident = expr` followed by `;`, and arm 3 is the catch-all. `$crate::log_disabled!` resolves through the `pub(crate) use` re-export. The new unit test is built and run by `feature-matrix.yml` (`cargo test --no-default-features`), so it is not dead. The `age.rs` and `gp/engine.rs` changes are behavior-preserving: `sort_by_key` is stable like `sort_by`, and `&mut Vec` to `&mut [T]` is coerced at the call sites.

No bugs or security issues. The findings below are CI hygiene and documentation.

## Warnings

### WR-01: `clippy_no_default` installs the mold linker, which is never used (necessity)

**File:** `.github/workflows/rust-clippy.yml:74-75`
**Category:** necessity
**Issue:** The new job runs `sudo apt-get update && sudo apt-get install -y mold`. Nothing uses mold:
- `.cargo/config.toml` has the `x86_64-unknown-linux-gnu` linker and `-fuse-ld=mold` lines commented out ("Uncomment for ~20% faster Linux builds").
- `cargo clippy` is a check build and never links.

The step only adds an apt update and install to every PR run. The step was copied from `clippy_check`, where it is also dead apart from `libfontconfig1-dev`. That package is only needed for `--all-features`; this job has no such need.
**Fix:** Drop the step from `clippy_no_default`. The "Install mold linker" step in the same job is the one to delete:
```yaml
      - uses: Swatinem/rust-cache@v2
      - name: Run clippy without default features
        run: cargo clippy --all-targets --no-default-features -- -D warnings
```
The same cleanup can be applied to `clippy_check`, keeping only `libfontconfig1-dev`. That part is pre-existing.

### WR-02: `build-perf-gate` job has no `timeout-minutes` or `concurrency` (pre-existing)

**File:** `.github/workflows/build-perf-gate.yml:11-14`
**Issue:** This predates the phase. The job cold-builds the crate, builds for wasm and runs the whole test suite (`bench/build_perf.sh`) with no `timeout-minutes` (default 360 minutes). It also has no `concurrency` group with `cancel-in-progress`, so every push to a PR starts another full run. The new `clippy_no_default` job has both, so the two workflows are now inconsistent. The phase changed this file but did not address this.
**Fix:**
```yaml
  build-perf-gate:
    runs-on: ubuntu-latest
    timeout-minutes: 60
    concurrency:
      group: build-perf-gate-${{ github.ref }}
      cancel-in-progress: true
```
Note that cancelling mid-run only wastes time; it cannot corrupt the baseline.

### WR-03: `docs/DEVELOPMENT.md` says the default feature set is empty (pre-existing, already known)

**File:** `docs/DEVELOPMENT.md:58`
**Issue:** "The default feature set is empty — all features are opt-in." is wrong. `logging` and `parallel` are on by default, as the README and `getting-started.md` state. The phase adds clippy text a few lines below ("builds without `logging` and `parallel`", line 66) that contradicts it, which makes the stale sentence more visible.
**Fix:** "`logging` and `parallel` are on by default; the other features are opt-in."

## Info

### IN-01: Parallel and sequential branches in `age_based` use different sort forms

**File:** `src/operations/survivor/age.rs:31-35`
**Issue:** The sequential branch is now `sort_by_key(|c| c.age())`, while the parallel branch still has `par_sort_by(|a, b| a.age().cmp(&b.age()))`. The two cfg branches express the same thing in different ways. Behavior is identical (both are stable), but the next reader has to prove that.
**Fix:** `chromosomes.par_sort_by_key(|c| c.age());`. `age()` returns `usize`, so rayon's key bound is met.

### IN-02: Over-long line left in `docs/getting-started.md`

**File:** `docs/getting-started.md:159-160`
**Issue:** The rewrite makes the second line about 110 characters ("...so there is no run-time cost. `LogObserver` is not exported. You can re-enable it selectively alongside"). The surrounding paragraph wraps at about 95. This is a cosmetic reflow issue only.
**Fix:** Re-wrap the paragraph.

### IN-03: The macro test omits trailing-comma and multi-line forms

**File:** `src/lib.rs:545-575`
**Issue:** The test covers the four call forms and the zero-evaluation property. It does not cover a trailing comma (`log_info!("m {}", x,)`), a call with several key-value pairs (`method = a, other = b;`), or the multi-line form used in `mutation.rs:80` and `list.rs:124`. These all compile today because the real call sites already build, but a later change to arm 2 or 3 would only be caught at those call sites.
**Fix:** Add one trailing-comma call and one two-key call to the test.

### IN-04: `docs/TESTING.md` says CI tests default features only (pre-existing)

**File:** `docs/TESTING.md:~190`
**Issue:** This predates the phase. The note says "runs with default features only; serde, observer, and visualization feature flags are not tested in CI automatically". `feature-matrix.yml` runs `cargo test --no-default-features` and `--no-default-features --features logging` in CI. This is also where the new macro test runs, which the Clippy text added in this phase does not mention.
**Fix:** Mention `feature-matrix.yml` in the CI section.

### IN-05: The no-default gate covers only one feature combination, and the job may not be a required check

**File:** `.github/workflows/rust-clippy.yml:53-81`
**Issue:** The `logging`-only and `parallel`-only combinations are clean today (verified above), but nothing gates them; only `--all-features` and `--no-default-features` are linted. Separately, `clippy_no_default` is a new check name. It fails a PR only if repository branch protection lists it as required. That cannot be checked from the repository; confirm it in the settings.
**Fix:** Optionally turn the job into a small matrix (`--no-default-features`, `--no-default-features --features logging`, `--no-default-features --features parallel`). Add `clippy_no_default` to the required checks.

---

_Reviewed: 2026-12-24_
_Reviewer: Claude (gsd-code-reviewer)_
_Depth: standard_
