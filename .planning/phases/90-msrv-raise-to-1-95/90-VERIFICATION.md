---
phase: 90-msrv-raise-to-1-95
verified: 2026-12-21T15:00:00Z
status: human_needed
score: 6/7 must-haves verified
covered_files:
  - ".github/workflows/msrv.yml"
  - ".github/workflows/rust-clippy.yml"
  - ".planning/phases/90-msrv-raise-to-1-95/90-01-PLAN.md"
  - ".planning/phases/90-msrv-raise-to-1-95/90-01-SUMMARY.md"
  - ".planning/phases/90-msrv-raise-to-1-95/90-02-PLAN.md"
  - ".planning/phases/90-msrv-raise-to-1-95/90-02-SUMMARY.md"
  - ".planning/phases/90-msrv-raise-to-1-95/90-03-PLAN.md"
  - ".planning/phases/90-msrv-raise-to-1-95/90-03-SUMMARY.md"
  - "AGENTS.md"
  - "CHANGELOG.md"
  - "Cargo.toml"
  - "README.md"
  - "docs/gp.md"
  - "src/engines/ga/memetic.rs"
  - "src/engines/ga/mod.rs"
  - "src/engines/gp/node.rs"
  - "src/operations/crossover/cycle.rs"
  - "src/operations/local_search/adapter.rs"
  - "src/operations/local_search/permutation_hill_climbing.rs"
  - "src/operations/local_search/simulated_annealing.rs"
  - "tests/engines/test_local_search_stats.rs"
  - "tests/gp.rs"
covered_digest: "v4:sha256:5801c2ae8725b5f7d4a6d10233ef04e2093b487f4481fe23178c306fe859be5e"
behavior_unverified: 0
overrides_applied: 0
human_verification:
  - test: "Open the PR from the phase branch into milestone/v3.2.0 and run `GITHUB_TOKEN= gh pr checks <pr>`"
    expected: "The `MSRV` workflow job (msrv.yml) and the `Rust Clippy Check` job (rust-clippy.yml) both finish green. In the MSRV job, the toolchain-guard step prints `rustc 1.95.x`, `cargo check --all-targets` and `cargo check --target wasm32-unknown-unknown --lib` pass, and `cargo test` plus `cargo test --features serde` pass."
    why_human: "ROADMAP success criterion 2 says the workflow is green on the milestone branch. Nothing has been pushed and no PR exists, so no GitHub Actions run of either workflow has ever happened. The workflows are statically sound and every command they run passes locally on real rustc 1.95.0, but a green CI run cannot be observed from the working tree."
  - test: "On that PR, confirm the reworked clippy job behaves as a gate (the job installs clippy-sarif and sarif-fmt with `cargo install`, writes clippy.json, converts it and uploads with upload-sarif@v4)"
    expected: "On the clean tree the job is green. SARIF upload succeeds (needs `security-events: write`, which the workflow grants)."
    why_human: "The review fix WR-01 rewrote rust-clippy.yml beyond what D-06 specified, turning it into a `-D warnings` gate. This was exercised only locally; the real runner (apt packages, cargo install, SARIF upload permissions) has never run it."
---

# Phase 90: MSRV Raise to 1.95 Verification Report

**Phase Goal:** Users on Rust 1.95 or newer can build and test the crate against an honestly declared minimum version that CI enforces, on a clean lint baseline.
**Verified:** 2026-12-21
**Status:** human_needed
**Re-verification:** No, initial verification

All code-side evidence is in place and reproduces on this machine. The single thing that cannot be observed is a green GitHub Actions run, because nothing has been pushed. That is the only reason the status is not `passed`.

## Goal Achievement

### Observable Truths (ROADMAP success criteria, plus plan must-haves)

| # | Truth | Status | Evidence |
|---|-------|--------|----------|
| 1 | `Cargo.toml` declares `rust-version = "1.95"`; build and test succeed on a pinned 1.95 toolchain with default features, `--features serde` and the other CI feature-matrix combinations; wasm32 check passes | VERIFIED | `Cargo.toml:7` reads `rust-version = "1.95"`, `edition = "2021"` unchanged. I re-ran everything myself on real rustc 1.95.0 (confirmed with `rustc -vV`, via the c195.sh wrapper), in a fresh `git archive HEAD` copy with no Cargo.lock and `CARGO_RESOLVER_INCOMPATIBLE_RUST_VERSIONS=fallback` (this mimics CI, where Cargo.lock is gitignored). `cargo check`, `--all-targets`, `--no-default-features`, `--all-features`, wasm32 `--lib`, wasm32 `--lib --features serde` and `--features visualization` all finish; `cargo test --quiet` (default and `--features serde`), `--features visualization`, `benchmarks`, `observer-tracing`, `observer-metrics`, `--all-features`, `--no-default-features`, and `--no-default-features --features logging` each exit 0 with 37 `test result: ok` lines and no FAILED/error lines; `cargo test --test golden_tests` 4 passed. |
| 2 | A CI workflow runs `cargo check` and `cargo test` on toolchain 1.95 and is green on the milestone branch, so a future MSRV regression fails CI | PRESENT, NOT OBSERVED (human) | `.github/workflows/msrv.yml` exists, triggers on `pull_request` to `main` and `milestone/**`, installs `dtolnay/rust-toolchain@1.95` (I confirmed the `1.95` ref exists upstream), has a guard step that fails when `rustc --version` differs from the Cargo.toml `rust-version`, sets no `continue-on-error` and no `-D warnings`, and runs the D-03 commands. The only line containing `1.95` is the `uses:` line. YAML parses. Referenced action refs (`sccache-action@v0.0.9`, `upload-sarif@v4`) exist. However no run of this workflow has happened (nothing pushed, no PR), so "green on the milestone branch" is unobserved. Routed to human verification. |
| 3 | `cargo clippy` and `cargo doc --no-deps` on current stable report no warnings from newer compiler/clippy lints | VERIFIED | On stable 1.100.1 after `touch src/lib.rs` to force a real run: `cargo clippy --all-targets --all-features -- -D warnings` clean, `cargo clippy --all-targets` clean (no manifest unused-dependency warning either), `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps` exit 0, `cargo fmt --check` clean. No lint suppression was added: the diff has no `allow(`/`expect(` attribute, no `[lints]` table, no clippy.toml. |
| 4 | README (requirements line) and CHANGELOG state the change from 1.81 to 1.95 as a clearly called-out entry | VERIFIED | `CHANGELOG.md` has `## [3.2.0] - Unreleased` whose first block is `### Changed — MSRV raised to 1.95 (GitHub #299, Phase 90)`: states 1.81.0 to 1.95, "stay on the 3.1.x series", the new `msrv.yml`, and that `serde_stacker` is no longer pulled in by `serde`. `README.md:71` has "Minimum supported Rust version: 1.95." plus the policy sentence; `README.md:605` Prerequisites reads Rust `>= 1.95`. `grep 1.81` outside CHANGELOG history and .planning finds nothing. `AGENTS.md` also updated (IN-02). |
| 5 | `serde_stacker` is a dev-dependency only; `serde` feature is `["dep:serde", "dep:serde_json"]`; public API and feature names unchanged (D-08) | VERIFIED | `Cargo.toml` diff vs ecc8896 confirms the move. `tests/gp.rs` still resolves `serde_stacker::` through `[dev-dependencies]`, and `cargo test --features serde` passes on 1.95 and stable. `docs/gp.md`, `src/engines/gp/node.rs:110` and the README comment now tell users to add it themselves. |
| 6 | MSRV job pinned to the declared minimum: declared MSRV cannot drift from the toolchain CI runs (prohibition, judgment tier) | VERIFIED | The guard step in msrv.yml compares `rustc --version` against the parsed `rust-version`; I read the shell logic and it matches `rustc 1.95.*` correctly. Judgment-tier, so this is the verifier's own non-authoritative reading. |
| 7 | MSRV workflow passes on the PR into `milestone/v3.2.0` (backstop truth in 90-01-PLAN) | NOT VERIFIABLE (human) | Same as truth 2. No PR exists. |

**Score:** 6/7 truths verified (the 7th, a green CI run, is routed to human verification). `behavior_unverified`: 0.

### Required Artifacts

| Artifact | Expected | Status | Details |
|----------|----------|--------|---------|
| `Cargo.toml` | rust-version 1.95, edition 2021, serde_stacker as dev-dep | VERIFIED | Diff vs pre-phase is exactly 3 lines changed (rust-version, serde feature, serde_stacker move). |
| `.github/workflows/msrv.yml` | Pinned 1.95 workflow | VERIFIED (static) | Substantive and complete; not yet run on GitHub. |
| `.github/workflows/rust-clippy.yml` | stable toolchain, checkout@v4 | VERIFIED (static) | Went beyond D-06, see Anti-Patterns. |
| `CHANGELOG.md`, `README.md` | MSRV call-out | VERIFIED | See truth 4. |
| `tests/engines/test_local_search_stats.rs` | clippy-clean | VERIFIED | `unwrap_or_else(|| panic!(...))` in place, redundant import gone. |

### Key Link Verification

| From | To | Via | Status | Details |
|------|----|-----|--------|---------|
| msrv.yml | Cargo.toml | guard step reads `rust-version` | WIRED | Pattern present and logic correct. |
| msrv.yml | wasm-check.yml | same trigger style, sccache action, rust-cache, wasm32 target | WIRED | Matches the template. |
| tests/gp.rs | Cargo.toml | `serde_stacker::` via dev-dependencies | WIRED | Tests pass with `--features serde`. |
| rust-clippy.yml | Cargo.toml | `cargo clippy --all-targets --all-features` | WIRED | Command present. |
| CHANGELOG.md | msrv.yml | names the workflow | WIRED | |
| README.md | Cargo.toml | Prerequisites line cites `rust-version` | WIRED | |

### Data-Flow Trace (Level 4)

Not applicable: this phase changes a manifest, CI workflows, docs and four lint rewrites. It adds no component that renders dynamic data.

### Behavioral Spot-Checks

| Behavior | Command | Result | Status |
|----------|---------|--------|--------|
| Crate tests on real rustc 1.95.0, fresh dependency resolution | `c195.sh test --quiet` (default, serde, visualization, benchmarks, observer-tracing, observer-metrics, all-features, no-default-features, no-default+logging) | each exit 0, 37 `test result: ok` | PASS |
| Golden fingerprints on 1.95 | `c195.sh test --test golden_tests` | 4 passed | PASS |
| wasm32 lib on 1.95 | `c195.sh check --target wasm32-unknown-unknown --lib` (+ serde, visualization) | Finished | PASS |
| Stable lint gate | `cargo clippy --all-targets --all-features -- -D warnings` | no issues | PASS |
| Stable docs | `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps` | exit 0 | PASS |

I did not run the full test suite on stable 1.100.1 myself. The 90-02 SUMMARY claims it, and it adds nothing to the 1.95 evidence above. `contract_runs_under_every_strategy` (the reported flaky test) passed in every run I did.

### Probe Execution

No `probe-*.sh` scripts are declared by the phase or present under `scripts/`. SKIPPED.

### Requirements Coverage

| Requirement | Source Plan | Description | Status | Evidence |
|-------------|-------------|-------------|--------|----------|
| MSRV-01 | 90-01 | `rust-version = "1.95"`; builds and tests on 1.95 across feature combinations and wasm32 | SATISFIED | Truth 1, reproduced by me on real 1.95 with fresh resolve. |
| MSRV-02 | 90-01 | A CI workflow runs `cargo check` and `cargo test` on toolchain 1.95 | SATISFIED in code, run unobserved | Workflow exists and is correct; first real run pending (see human verification). |
| MSRV-03 | 90-02, 90-03 | New stable warnings fixed; MSRV change stated in CHANGELOG and README | SATISFIED | Truths 3 and 4. |

All three IDs listed for the phase appear in plan frontmatter (90-01: MSRV-01, MSRV-02; 90-02 and 90-03: MSRV-03) and in REQUIREMENTS.md. No orphaned requirements. REQUIREMENTS.md already marks all three "Complete"; MSRV-02's "Complete" is ahead of any observed CI run.

### Anti-Patterns Found

No TBD/FIXME/XXX debt markers or stubs introduced by this phase.

| File | Line | Pattern | Severity | Impact |
|------|------|---------|----------|--------|
| `.github/workflows/rust-clippy.yml` | whole file | Review fix WR-01 turned the job into a `-D warnings` gate, with `cargo install clippy-sarif sarif-fmt` and `upload-sarif@v4`. D-06 only asked for a toolchain action swap and checkout bump. | Warning | A reasoned, in-scope hardening (the old pipe masked clippy's exit status), but it has not run on a real runner. If the first CI run is red, check this workflow first. |
| `.github/workflows/msrv.yml` | `cargo check --all-targets` step | The plan truth says "exactly the D-03 command set"; IN-01 added this one extra step. The standalone D-03 lines are all still present. | Info | Additive and stricter; passes on 1.95. Not a gap. |
| `src/engines/ga/mod.rs` | ~2325 | `generation % window_size == 0` became `generation.is_multiple_of(window_size)`. With `window_size == 0` this used to panic (divide by zero) and is now a no-op. | Info | A harmless edge-case change, in the Adaptive penalty code that Phase 91 will touch. Worth knowing during Phase 91. |
| `cargo check --no-default-features` | n/a | Prints unused-variable warnings (e.g. `removed`, `i`, `fit`) when `logging` is off. | Info | These are not new-compiler lints and are outside the ROADMAP criterion (default and all-features). Not caused by this phase, but not a clean baseline for that one feature combination. |
| `msrv.yml` | n/a | Only `pull_request` triggers; no `schedule`. | Info | A locked decision (D-04). A newly published dependency that raises its MSRV is only caught on the next PR. |

### Human Verification Required

#### 1. First green run of the MSRV workflow on the PR into milestone/v3.2.0

**Test:** Push the branch, open the PR into `milestone/v3.2.0`, and run `GITHUB_TOKEN= gh pr checks <pr>`.
**Expected:** The `MSRV` job passes. The guard step prints `rustc 1.95.x`, and the check and test steps are green.
**Why human:** Success criterion 2 explicitly requires a green run on the milestone branch. No run can exist yet.

#### 2. First run of the reworked `Rust Clippy Check` job

**Test:** On the same PR, check the `Rust Clippy Check` job.
**Expected:** Green on the clean tree, with SARIF uploaded.
**Why human:** The workflow was rewritten after the plans (WR-01) and only tested with a local pipeline, never on a runner.

### Gaps Summary

No code gaps. Every claim I could test in the working tree holds: the declared MSRV is 1.95, the crate builds, tests and checks on a real 1.95.0 compiler across the whole feature matrix and wasm32 with a fresh dependency resolution, stable clippy and rustdoc are clean without suppressions, and the CHANGELOG and README announce the change. The status is `human_needed` solely because the workflow's first CI run is still to come.

---

_Verified: 2026-12-21_
_Verifier: Claude (gsd-verifier)_
