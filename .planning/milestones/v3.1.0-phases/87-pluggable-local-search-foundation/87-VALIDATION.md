---
phase: "87"
slug: "pluggable-local-search-foundation"
# status lifecycle: draft (seeded by plan-phase) → validated (set by validate-phase §6)
status: draft
nyquist_compliant: false
wave_0_complete: false
created: "2026-12-11"
---

# Phase 87 — Validation Strategy

> Per-phase validation contract for feedback sampling during execution. Source: 87-RESEARCH.md "Validation Architecture".

---

## Test Infrastructure

| Property | Value |
|----------|-------|
| **Framework** | Rust built-in `cargo test` (libtest) + doctests |
| **Config file** | `Cargo.toml` (`[profile.test] opt-level = 1`) |
| **Quick run command** | `cargo test --lib memetic && cargo test --test test_operations local_search && cargo test --test test_engines local_search` |
| **Full suite command** | `cargo test && cargo test --features serde && cargo test --no-default-features && cargo clippy --all-targets --all-features && cargo doc --no-deps && cargo check --target wasm32-unknown-unknown --lib && cargo test --test golden_tests` |
| **Estimated runtime** | not measured |

---

## Sampling Rate

- **After every task commit:** Run the quick run command
- **After every plan wave:** Run the full suite command
- **Before `/gsd-verify-work`:** Full suite must be green
- **Max feedback latency:** one task

---

## Per-Task Verification Map

Task IDs are `{plan}-T{task number}`. The commands are shortened here; the plans hold the full form with the guard against empty runs.

| Task ID | Plan | Wave | Requirement | Threat Ref | Secure Behavior | Test Type | Automated Command | File Exists | Status |
|---------|------|------|-------------|------------|-----------------|-----------|-------------------|-------------|--------|
| 87-01-T1 | 01 | 1 | LS-06 (extraction) | T-87-01 | Results unchanged by the refactor | characterisation | `cargo test --test test_local_search_baseline` | ❌ W0 | ⬜ pending |
| 87-01-T2 | 01 | 1 | LS-06 (second loop) | T-87-01, T-87-02 | Observer hooks intact | integration | `cargo test --test test_engines lexicase` ; `cargo test --test golden_tests` | ✅ | ⬜ pending |
| 87-02-T1 | 02 | 2 | LS-01 (trait) | — | N/A | doctest | `cargo test --doc ChromosomeLocalSearch` | extend | ⬜ pending |
| 87-02-T2 | 02 | 2 | LS-02 | — | N/A | unit + compile | `cargo test --test test_operations test_local_search` ; `cargo check --target wasm32-unknown-unknown --lib` | ❌ W0 | ⬜ pending |
| 87-02-T3 | 02 | 2 | LS-03 (pure RNG stream) | T-87-06 | Not offered as a source of secrets | unit + doctest | `cargo test --test test_rng make_rng_stream` ; `cargo test --lib splitmix64` ; `cargo test --doc make_rng_stream` | extend | ⬜ pending |
| 87-03-T1 | 03 | 3 | LS-01, LS-02 | T-87-05 | N/A | integration | `cargo test --test test_operations test_local_search::contract_custom_` | from 87-02 | ⬜ pending |
| 87-03-T2 | 03 | 3 | LS-01, LS-04, LS-06 | T-87-03 | No merge when any candidate fails | unit + integration | `cargo test --lib memetic` ; `cargo test --test test_operations test_local_search` | ❌ W0 | ⬜ pending |
| 87-03-T3 | 03 | 3 | LS-03 (step level, 1 vs 4 threads) | T-87-04 | Results independent of scheduling | unit | `cargo test --lib memetic::tests::step_identical` | from 87-03-T2 | ⬜ pending |
| 87-03-T3 | 03 | 3 | LS-03 (whole run, 1 thread) | T-87-04 | N/A | isolated integration | `cargo test --test test_local_search_determinism` | ❌ W0 | ⬜ pending |
| 87-04-T1 | 04 | 4 | LS-08 | T-87-10, T-87-11, T-87-12 | Misconfiguration and operator errors surface as `GaError` | integration | `cargo test --test test_engines ls_build_` ; `cargo test --test test_engines ls_error_` | extend | ⬜ pending |
| 87-04-T2 | 04 | 4 | LS-08 (D-04, D-05) | T-87-07 | Worse, non-finite or stale results never reach the population | unit + integration | `cargo test --lib memetic` ; `cargo test --test test_operations test_local_search::guard_` | ❌ W0 | ⬜ pending |
| 87-04-T3 | 04 | 4 | LS-05 | T-87-08, T-87-09 | No operator call after the time limit | unit + integration | `cargo test --lib memetic` ; `cargo test --test test_operations test_local_search::guard_` | ❌ W0 | ⬜ pending |
| 87-04-T3 | 04 | 4 | LS-05 (wasm) | T-87-08 | N/A | compile | `cargo check --target wasm32-unknown-unknown --lib` | ✅ | ⬜ pending |
| 87-04-T3 | 04 | 4 | LS-01 (checkpoint resume) | T-87-12 | Operator is not lost silently | integration | `cargo test --features serde --test test_engines ls_resume_` | extend | ⬜ pending |
| 87-05-T1 | 05 | 5 | LS-07 (penalty direction) | T-87-13 | A violation never improves fitness | unit + integration | `cargo test --lib constraints::tests` ; `cargo test --test test_constraints direction_` | extend | ⬜ pending |
| 87-05-T1 | 05 | 5 | LS-07 (penalised local search) | T-87-14 | Penalty counted exactly once | integration | `cargo test --test test_constraints ls_penalty_` | extend | ⬜ pending |
| 87-05-T2 | 05 | 5 | LS-07 (lexicase, cache, D-03) | T-87-14, T-87-15 | N/A | integration | `cargo test --test test_engines lexicase_local_search` ; `cargo test --test test_constraints` | extend | ⬜ pending |
| 87-06-T1 | 06 | 6 | LS-09, LS-06 | T-87-16, T-87-17, T-87-18 | Safe downcast, finite and bounded genes | integration | `cargo test --test test_operations test_local_search::hill_climbing_` ; `cargo test --test test_engines ls_hill_climbing_` | ❌ W0 | ⬜ pending |
| 87-06-T2 | 06 | 6 | LS-06, LS-09 (seeded results) | T-87-04 | N/A | characterisation + isolated integration | `cargo test --test test_local_search_baseline` ; `cargo test --test test_local_search_determinism` | from 87-01, 87-03 | ⬜ pending |
| 87-07-T1 | 07 | 7 | LS-10 | T-87-21 | Example loop is bounded | smoke | `cargo run --release --example memetic_nqueens` ; `cargo test --test test_examples memetic_nqueens` | ❌ W0 | ⬜ pending |
| 87-07-T2 | 07 | 7 | LS-10 (docs) | T-87-19, T-87-20 | Behaviour changes documented | doc | `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps` ; `cargo test --doc` | ✅ | ⬜ pending |
| 87-07-T3 | 07 | 7 | all | T-87-SC | No new dependency | full gate | full suite command | ✅ | ⬜ pending |

*Status: ⬜ pending · ✅ green · ❌ red · ⚠️ flaky*

A `cargo test <filter>` that matches nothing exits 0. The plan commands therefore pipe the output through `awk` under `pipefail` and fail unless at least one test passed.

---

## Wave 0 Requirements

Each test file is created by the task that first needs it, before or together with the code it checks.

- [ ] `tests/test_local_search_baseline.rs` — characterisation test captured **before any `src/` edit** (1-thread pool, 4 strategies x 2 modes); golden tests do not exercise local search (87-01-T1)
- [ ] `tests/operations/test_local_search.rs` + `mod test_local_search;` in `tests/test_operations.rs` (87-02-T2)
- [ ] `src/engines/ga/memetic.rs` unit tests — modes, strategies, first-error ordering, 1 vs 4 threads, revert, stale fitness, deadline (87-03-T2, 87-03-T3, 87-04-T2, 87-04-T3)
- [ ] `tests/test_rng.rs` additions for `make_rng_stream` (87-02-T3)
- [ ] `tests/test_local_search_determinism.rs` — isolated binary (87-03-T3)
- [ ] `tests/engines/local_search.rs` build, error and resume cases (87-04-T1, 87-04-T3)
- [ ] `tests/test_constraints.rs` Maximization and penalty cases (87-05-T1)
- [ ] `tests/test_examples.rs` smoke test for the new example (87-07-T1)

---

## Manual-Only Verifications

All phase behaviors have automated verification.

---

## Validation Sign-Off

- [ ] All tasks have `<automated>` verify or Wave 0 dependencies
- [ ] Sampling continuity: no 3 consecutive tasks without automated verify
- [ ] Wave 0 covers all MISSING references
- [ ] No watch-mode flags
- [ ] `nyquist_compliant: true` set in frontmatter

**Approval:** pending
