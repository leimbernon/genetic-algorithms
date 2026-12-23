---
phase: "93"
slug: "per-run-rng-context-for-ga"
# status lifecycle: draft (seeded by plan-phase) → validated (set by validate-phase §6)
# audit-milestone §5.5 distinguishes NOT-VALIDATED (draft) from PARTIAL (validated + nyquist_compliant: false) (#2117)
status: draft
nyquist_compliant: false
wave_0_complete: false
created: "2026-12-23"
---

# Phase 93 — Validation Strategy

> Per-phase validation contract for feedback sampling during execution.

---

## Test Infrastructure

| Property | Value |
|----------|-------|
| **Framework** | Built-in `cargo test` (libtest); divan for benches |
| **Config file** | `Cargo.toml` (`[profile.test] opt-level = 1`) |
| **Quick run command** | `cargo test --test test_rng_determinism && cargo test --test test_rng` |
| **Full suite command** | `cargo test && cargo test --features serde && cargo test --no-default-features && cargo test --test golden_tests && cargo clippy && cargo doc --no-deps && rustup run stable cargo check --target wasm32-unknown-unknown` |
| **Estimated runtime** | ~300 seconds (full), ~30 seconds (quick) |

---

## Sampling Rate

- **After every task commit:** Run the quick run command
- **After every plan wave:** Run the full suite command, plus `cargo test --test test_f64_fingerprint --test test_local_search_baseline --test test_run_control_determinism` on macOS aarch64
- **Before `/gsd-verify-work`:** Full suite must be green on stable and 1.95
- **Max feedback latency:** 60 seconds

---

## Per-Task Verification Map

Filled in by the planner and executor from the requirement → test map in `93-RESEARCH.md` § Validation Architecture:

| Requirement | Behavior | Test Type | Automated Command | File Exists | Status |
|-------------|----------|-----------|-------------------|-------------|--------|
| RNG-01 | Operator families give identical results in pool(1)/pool(4)/pool(8); different seed differs | integration | `cargo test --test test_rng_determinism thread_count_independent` | ❌ W0 | ⬜ pending |
| RNG-01 | Lexicase loop identical across pool(1)/pool(4) | integration | `cargo test --test test_rng_determinism lexicase_thread_count_independent` | ❌ W0 | ⬜ pending |
| RNG-02 | `with_threads(1)` in pool(1) == `with_threads(4)` in pool(4) | integration | `cargo test --test test_rng_determinism with_threads_1_vs_4` | ❌ W0 | ⬜ pending |
| RNG-02 / D-04 | `parallel` off == on (cross-build pin) | integration | `cargo test --test test_rng_determinism cross_build_pin` and `cargo test --no-default-features --test test_rng_determinism cross_build_pin` | ❌ W0 | ⬜ pending |
| RNG-05 | Concurrent seeded/unseeded/legacy-noise runs isolated | integration | `cargo test --test test_rng_determinism concurrent_runs_isolated` | ❌ W0 | ⬜ pending |
| RNG-05 | Worker-caller isolation inside `pool.install` | integration | `cargo test --test test_rng_determinism worker_caller_isolated` | ❌ W0 | ⬜ pending |
| RNG-06 | Legacy `set_seed`/`make_rng` formula pin | unit | `cargo test --test test_rng` | ✅ extend | ⬜ pending |
| RNG-06 | No context leak after run / after panic | integration | `cargo test --test test_rng_determinism no_context_leak` | ❌ W0 | ⬜ pending |
| RNG-06 | Unseeded runs differ; no measurable overhead | integration + bench | `cargo test --test test_rng_determinism unseeded_runs_differ`; `cargo bench --bench ga_run` | ❌ W0 / ✅ | ⬜ pending |
| D-06 | Second `run()` restarts from the same keys | integration | `cargo test --test test_rng_determinism second_run_same_keys` | ❌ W0 | ⬜ pending |
| RNG-06 | `make_rng_stream` values unchanged | unit | `cargo test --test test_rng` | ✅ extend | ⬜ pending |
| — | Guard nesting, fork determinism, `Legacy` passthrough | unit | `cargo test --lib rng::` | ✅ extend | ⬜ pending |

*Status: ⬜ pending · ✅ green · ❌ red · ⚠️ flaky*

---

## Wave 0 Requirements

- [ ] `tests/test_rng_determinism.rs` — new top-level test binary; helpers `on_pool(n, f)`, `fingerprint(&Population<_>)`
- [ ] `tests/test_rng.rs` — legacy-formula pin and `make_rng_stream` value pin
- [ ] `src/rng.rs` `#[cfg(test)]` — guard and fork semantics

---

## Manual-Only Verifications

| Behavior | Requirement | Why Manual | Test Instructions |
|----------|-------------|------------|-------------------|
| Re-pinned macOS-aarch64 fingerprints | D-05 | CI has no macOS runner | Run `cargo test --test test_f64_fingerprint --test test_local_search_baseline --test test_run_control_determinism` on macOS aarch64 after the re-pin commit |

---

## Validation Sign-Off

- [ ] All tasks have `<automated>` verify or Wave 0 dependencies
- [ ] Sampling continuity: no 3 consecutive tasks without automated verify
- [ ] Wave 0 covers all MISSING references
- [ ] No watch-mode flags
- [ ] Feedback latency < 60s
- [ ] `nyquist_compliant: true` set in frontmatter

**Approval:** pending
