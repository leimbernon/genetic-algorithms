---
phase: "85"
slug: "f32-for-real-valued-operators-engines"
# status lifecycle: draft (seeded by plan-phase) → validated (set by validate-phase §6)
# audit-milestone §5.5 distinguishes NOT-VALIDATED (draft) from PARTIAL (validated + nyquist_compliant: false) (#2117)
status: draft
nyquist_compliant: false
wave_0_complete: false
created: "2026-12-10"
---

# Phase 85 — Validation Strategy

> Per-phase validation contract for feedback sampling during execution.

---

## Test Infrastructure

| Property | Value |
|----------|-------|
| **Framework** | Rust built-in harness (`cargo test`); integration tests aggregated per area |
| **Config file** | none — `Cargo.toml` `[profile.test] opt-level = 1` |
| **Quick run command** | `cargo test --test test_operations f32` / `cargo test --test test_engines f32` / `cargo test --test test_traits real_gene` / `cargo test --features serde --test test_observe f32` / `cargo test --test test_f64_fingerprint -- --nocapture` |
| **Full suite command** | `cargo test && cargo test --features serde && cargo clippy && cargo doc --no-deps && cargo test --test golden_tests` |
| **Estimated runtime** | ~120 seconds (full); goldens ~7 s warm |

---

## Sampling Rate

- **After every task commit:** Run the area's quick command, plus `cargo test --test golden_tests` after any operator-file edit (locked phase gate)
- **After every plan wave:** Run `cargo test && cargo test --features serde`
- **Before `/gsd-verify-work`:** Full suite green + clippy + zero rustdoc warnings + wasm32 check (CI)
- **Max feedback latency:** 120 seconds

---

## Per-Task Verification Map

| Task ID | Plan | Wave | Requirement | Threat Ref | Secure Behavior | Test Type | Automated Command | File Exists | Status |
|---------|------|------|-------------|------------|-----------------|-----------|-------------------|-------------|--------|
| 85-01-T1 (tracer) | 01 | 1 | F32-05, F32-01, F32-03, F32-04 | T-85-03, T-85-01 | f64 results byte-identical; f32 engine genes finite + in bounds | characterisation + e2e | `cargo test --test test_f64_fingerprint -- --nocapture` ; `cargo test --test test_engines test_f32_engines` ; `cargo test --test golden_tests` ; fingerprint-before-src ordering check | ❌ W0 (created by task, step A first) | ⬜ pending |
| 85-01-T2 | 01 | 1 | F32-01, F32-03, F32-04, F32-05 | T-85-01, T-85-02 | NaN/inf never written; no panic on degenerate/inverted bounds; f64 impls unchanged | unit | `cargo test --test test_traits test_real_gene_f32` | ❌ (created by task) | ⬜ pending |
| 85-02-T1 | 02 | 2 | F32-02, F32-03, F32-05 | T-85-04, T-85-05 | non-finite params never written into f32 genes (Gaussian) | unit + integration (TDD) | `cargo test --lib narrowing` ; `cargo test --test test_operations test_f32_bounds` ; fingerprint ; golden | ❌ (created by task) | ⬜ pending |
| 85-02-T2 | 02 | 2 | F32-02, F32-03, F32-05 | T-85-04, T-85-05 | Cauchy/Levy/Polynomial NaN params never written | integration (TDD) | `cargo test --test test_operations test_f32_bounds` ; fingerprint ; golden | ✅ (after 85-02-T1) | ⬜ pending |
| 85-02-T3 | 02 | 2 | F32-02, F32-03, F32-05 | T-85-04, T-85-05 | NonUniform/Differential/SAG NaN params never written | integration (TDD) | `cargo test --test test_operations test_f32_bounds` ; `cargo test --test test_operations` ; fingerprint ; golden | ✅ (after 85-02-T1) | ⬜ pending |
| 85-03-T1 | 03 | 3 | F32-02, F32-03, F32-05 | T-85-06, T-85-08 | Sbx/Arithmetic NaN params and f32 overflow never written | integration (TDD) | `cargo test --test test_operations test_f32_bounds` ; fingerprint ; golden | ✅ | ⬜ pending |
| 85-03-T2 | 03 | 3 | F32-02, F32-03, F32-05 | T-85-06, T-85-08 | UNDX/SPX/PCX NaN/overflow/identical-parent cases never written | integration (TDD) | `cargo test --test test_operations test_f32_bounds` ; phase-wide narrowing gate ; fingerprint ; golden | ✅ | ⬜ pending |
| 85-03-T3 | 03 | 3 | F32-02 | T-85-07 | new operator variant cannot ship unclassified | integration (compile-time exhaustive) | `cargo test --test test_operations test_f32_coverage` | ❌ (created by task) | ⬜ pending |
| 85-04-T1 | 04 | 2 | F32-01, F32-03, F32-04 | T-85-11 | engine-written f32 genes finite + in bounds | integration | `cargo test --test test_engines f32_converge` ; `cargo test --test test_engines f32_bounds` ; `cargo test --test test_engines f32_multirange` | ✅ (file from 85-01) | ⬜ pending |
| 85-04-T2 | 04 | 2 | F32-04 | T-85-09, T-85-10 | checkpoint load rejects malformed input (null gene → GaError::CheckpointError) | integration (serde) | `cargo test --features serde --test test_observe test_checkpoint_f32` ; `cargo test --test test_observe` | ❌ (created by task) | ⬜ pending |
| 85-05-T1 | 05 | 4 | F32-01, F32-03, F32-04 | T-85-12 | documented asymmetry + checkpoint trust note | doctest + rustdoc | `cargo test --doc real_gene` ; rustdoc zero-warning gate | ✅ | ⬜ pending |
| 85-05-T2 | 05 | 4 | F32-01..F32-05 | T-85-13, T-85-SC | full gate; wasm32 compiles | full suite + golden + clippy + rustdoc + wasm | `cargo test` ; `cargo test --features serde` ; `cargo test --test golden_tests` ; `cargo test --test test_f64_fingerprint -- --nocapture` ; clippy gate ; rustdoc gate ; `git diff --quiet 18e0f28 -- Cargo.toml` ; wasm32 check (+ CI human-check) | ✅ | ⬜ pending |

*Status: ⬜ pending · ✅ green · ❌ red · ⚠️ flaky*

**Deviation from the research map (planner, 2026-12-10):** the f64 fingerprint lives in its own test binary `tests/test_f64_fingerprint.rs` (`cargo test --test test_f64_fingerprint`), not inside `test_operations`. `src/rng.rs` keeps `SEED`/`COUNTER` in process-global atomics, so a seeded `to_bits` test sharing a binary with other `set_seed`/`make_rng` tests would race. The fingerprint is also platform-pinned (the libm `ln`/`cos`/`tan`/`powf` last-ulp may differ between macOS and the ubuntu CI runner); it enforces only on the capture platform, and the 4 golden tests remain the cross-platform guard.

---

## Wave 0 Requirements

- [ ] `tests/test_f64_fingerprint.rs` (own test binary) — seeded f64 `to_bits()` fingerprints captured **before** any source edit (F32-05; 85-01-T1 step A)
- [ ] `tests/operations/test_f32_bounds.rs` (85-02-T1) and `tests/operations/test_f32_coverage.rs` (85-03-T3) registered in `tests/test_operations.rs` (F32-02, F32-03)
- [ ] `tests/traits/test_real_gene_f32.rs` registered in `tests/test_traits.rs` (F32-01)
- [ ] `tests/engines/test_f32_engines.rs` registered in `tests/test_engines.rs` (F32-01, F32-03, F32-04)
- [ ] `tests/observe/test_checkpoint_f32.rs` registered in `tests/test_observe.rs`, `#![cfg(feature = "serde")]` (F32-04)
- No framework install needed.

---

## Manual-Only Verifications

| Behavior | Requirement | Why Manual | Test Instructions |
|----------|-------------|------------|-------------------|
| Compiles for `wasm32-unknown-unknown` | all | local toolchain fails with E0463 (no `core` for target) | Confirm `.github/workflows/wasm-check.yml` passes on the PR |

---

## Validation Sign-Off

- [ ] All tasks have `<automated>` verify or Wave 0 dependencies
- [ ] Sampling continuity: no 3 consecutive tasks without automated verify
- [ ] Wave 0 covers all MISSING references
- [ ] No watch-mode flags
- [ ] Feedback latency < 120s
- [ ] `nyquist_compliant: true` set in frontmatter

**Approval:** pending
