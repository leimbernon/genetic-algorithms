---
phase: "89"
slug: "permutation-local-search-tsp-memetic-example"
# status lifecycle: draft (seeded by plan-phase) → validated (set by validate-phase §6)
# audit-milestone §5.5 distinguishes NOT-VALIDATED (draft) from PARTIAL (validated + nyquist_compliant: false) (#2117)
status: validated
nyquist_compliant: true
wave_0_complete: true
created: "2026-12-14"
---

# Phase 89 — Validation Strategy

> Per-phase validation contract for feedback sampling during execution.

---

## Test Infrastructure

| Property | Value |
|----------|-------|
| **Framework** | Rust built-in `cargo test` (in-file `#[cfg(test)]` + harnesses `tests/test_operations.rs`, `tests/test_engines.rs`, `tests/test_observe.rs`); divan for benches |
| **Config file** | `Cargo.toml` (`[profile.test] opt-level = 1`); no separate test config |
| **Quick run command** | `cargo test --test test_operations local_search` (operators) / `cargo test --test test_engines -- local_search` (engine) |
| **Full suite command** | `cargo test && cargo test --features serde && cargo clippy --all-targets --all-features && cargo doc --no-deps && cargo test --test golden_tests && cargo bench --bench local_search --no-run` + wasm32 check via the rustup toolchain |
| **Estimated runtime** | ~30 seconds per quick filter; ~6-10 minutes full suite |

---

## Sampling Rate

- **After every task commit:** Run the task's `<automated>` filter (`permutation_hc`, `simulated_annealing`, `delta_hook`, `local_search_stats`, `permutation_guard`, `tsp_memetic`)
- **After every plan wave:** Run `cargo test && cargo test --features serde && cargo clippy --all-targets --all-features`
- **Before `/gsd-verify-work`:** Full suite must be green (89-07 Task 3)
- **Max feedback latency:** 60 seconds

---

## Per-Task Verification Map

| Task ID | Plan | Wave | Requirement | Threat Ref | Secure Behavior | Test Type | Automated Command | File Exists | Status |
|---------|------|------|-------------|------------|-----------------|-----------|-------------------|-------------|--------|
| 89-01-01 | 01 | 1 | PLS-01, PLS-03 | T-89-01 / T-89-03 | tiny n never panics; only whole-gene moves | integration + unit | `cargo test --test test_operations permutation_hc` ; `cargo test --lib neighbourhood` | ✅ | ✅ green |
| 89-01-02 | 01 | 1 | PLS-01 | T-89-05 | invalid config rejected before evaluation | integration | `cargo test --test test_operations permutation_hc` | ✅ | ✅ green |
| 89-01-03 | 01 | 1 | PLS-01, PLS-03 | T-89-02 / T-89-04 | bounded work; deadline honoured; NaN never accepted | integration | `cargo test --test test_operations permutation_hc` | ✅ | ✅ green |
| 89-02-01 | 02 | 2 | PLS-02 | T-89-06 | acceptance through gain() only | integration + unit | `cargo test --test test_operations simulated_annealing` ; `cargo test --lib simulated_annealing` | ✅ | ✅ green |
| 89-02-02 | 02 | 2 | PLS-02, PLS-03 | T-89-07 / T-89-08 / T-89-09 | validated config; finite best; deadline honoured | integration | `cargo test --test test_operations simulated_annealing` | ✅ | ✅ green |
| 89-03-01 | 03 | 2 | PLS-04 | T-89-12 / T-89-13 | counter saturates; old stats JSON loads | integration | `cargo test --test test_engines -- local_search_stats` ; `cargo test --test test_observe local_search` | ✅ | ✅ green |
| 89-03-02 | 03 | 2 | PLS-04 | T-89-10 / T-89-11 | strict improved count; no clock read on wasm32 | integration + wasm check | `cargo test --test test_engines -- local_search_stats` ; wasm32 check | ✅ | ✅ green |
| 89-03-03 | 03 | 2 | PLS-04 | — | N/A | build + integration | `cargo check --features observer-tracing,observer-metrics,logging` ; `cargo test --test test_observe local_search` | ✅ | ✅ green |
| 89-04-01 | 04 | 3 | PLS-04 | T-89-14 | final re-evaluation keeps fitness exact | integration | `cargo test --test test_operations delta_hook` | ✅ | ✅ green |
| 89-04-02 | 04 | 3 | PLS-04, PLS-03 | T-89-14 / T-89-15 / T-89-16 | hook bypassed under penalties; lying/NaN hooks harmless | integration | `cargo test --test test_operations delta_hook` | ✅ | ✅ green |
| 89-05-01 | 05 | 3 | PLS-05 | T-89-18 / T-89-19 | permutation operators rejected on non-permutation chromosomes | doctest + integration | `cargo test --doc PermutationHillClimbing` ; `cargo test --test test_engines -- local_search` | ✅ | ✅ green |
| 89-05-02 | 05 | 3 | PLS-05 | T-89-18 / T-89-21 | opted-in custom operators checked; serde form stable | integration | `cargo test --test test_engines permutation_guard` ; `cargo test --features serde --test test_engines permutation_guard` | ✅ | ✅ green |
| 89-06-01 | 06 | 4 | PLS-06 | T-89-22 / T-89-23 | non-flaky comparison; exact 2-opt hook | engine integration | `cargo test --test test_engines tsp_memetic` (twice) | ✅ | ✅ green |
| 89-06-02 | 06 | 4 | PLS-06 | — | N/A | build | `cargo bench --bench local_search --no-run` ; `cargo bench --bench local_search -- --test` | ✅ | ✅ green |
| 89-06-03 | 06 | 4 | PLS-06 | T-89-24 | defaults backed by recorded data | sweep (ignored test) | `cargo test --release --test test_engines tsp_parameter_sweep -- --ignored --nocapture` | ✅ | ✅ green |
| 89-07-01 | 07 | 5 | PLS-07, PLS-06 | T-89-25 / T-89-26 | honest cost reporting; runtime under smoke timeout | smoke | `cargo run --example tsp_local_search --release` | ✅ | ✅ green |
| 89-07-02 | 07 | 5 | PLS-07 | T-89-27 | docs state builder order | doc build | `cargo doc --no-deps` (zero warnings) | ✅ | ✅ green |
| 89-07-03 | 07 | 5 | all | all | full gate green | full suite | full suite command above + wasm32 check + feature matrix | ✅ | ✅ green |

*Status: ⬜ pending · ✅ green · ❌ red · ⚠️ flaky*

---

## Wave 0 Requirements

- [x] `src/operations/local_search/neighbourhood.rs` (+ in-file tests) — PLS-01 / PLS-03 helpers (89-01 Task 1)
- [x] `tests/engines/test_tsp_memetic.rs` + `mod test_tsp_memetic;` in `tests/test_engines.rs` — PLS-06 (89-06 Task 1)
- [x] `benches/local_search.rs` + `[[bench]] local_search` — PLS-06 gate (89-06 Task 2)
- [x] `examples/tsp_local_search.rs` + `[[example]] tsp_local_search` — PLS-07 (89-07 Task 1)
- [x] Every `LocalSearchStats { .. }` literal updated when `delta_evaluations` lands (89-03 Task 1)
- Framework install: none needed (cargo test + divan already present).

---

## Manual-Only Verifications

| Behavior | Requirement | Why Manual | Test Instructions |
|----------|-------------|------------|-------------------|
| Example output reads clearly and states the cost honestly (equal generations, evaluation counts) | PLS-07 / D-14 | Wording quality is a judgment call; the automated smoke run only proves it runs and prints the lines | `cargo run --example tsp_local_search --release`; read the final table and the closing sentence |
| `docs/memetic.md` is accurate and readable | PLS-07 | Prose quality | Read the rewritten guide against the final rustdoc of the three operator files |

*All functional behaviours have automated verification; the two rows above are judgment checks only.*

---

## Validation Sign-Off

- [x] All tasks have `<automated>` verify or Wave 0 dependencies
- [x] Sampling continuity: no 3 consecutive tasks without automated verify
- [x] Wave 0 covers all MISSING references
- [x] No watch-mode flags
- [x] Feedback latency < 60s
- [x] `nyquist_compliant: true` set in frontmatter

**Approval:** approved 2026-12-14 (plan 89-07 full gate green; the clippy gate has pre-existing warnings in older test files, see deferred-items.md)
