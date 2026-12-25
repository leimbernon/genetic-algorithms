---
phase: "93"
slug: "per-run-rng-context-for-ga"
# status lifecycle: draft (seeded by plan-phase) → validated (set by validate-phase §6)
# audit-milestone §5.5 distinguishes NOT-VALIDATED (draft) from PARTIAL (validated + nyquist_compliant: false) (#2117)
status: validated
nyquist_compliant: true
wave_0_complete: true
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
| RNG-01 | Operator families give identical results in pool(1)/pool(4)/pool(8); different seed differs | integration | `cargo test --test test_rng_determinism thread_count_independent` | ✅ | ✅ green |
| RNG-01 | Lexicase loop identical across pool(1)/pool(4) | integration | `cargo test --test test_rng_determinism lexicase_thread_count_independent` | ✅ | ✅ green |
| RNG-02 | `with_threads(1)` in pool(1) == `with_threads(4)` in pool(4) | integration | `cargo test --test test_rng_determinism with_threads_1_vs_4` | ✅ | ✅ green |
| RNG-02 / D-04 | `parallel` off == on (cross-build pin) | integration | `cargo test --test test_rng_determinism cross_build_pin` and `cargo test --no-default-features --test test_rng_determinism cross_build_pin` | ✅ | ✅ green |
| RNG-01 / D-07 | Survivor ties ordered identically in pool(1)/pool(4)/pool(8) (93-03) | integration | `cargo test --test test_rng_determinism survivor_ties_thread_count_independent` | ✅ | ✅ green |
| RNG-01 / D-08 | AOS portfolios identical in pool(1)/pool(4)/pool(8) (93-03) | integration | `cargo test --test test_rng_determinism aos_thread_count_independent` | ✅ | ✅ green |
| RNG-01 / D-10 | ERX tie-break by smallest id; same child under the same stream (93-03) | unit + integration | `cargo test --lib operations::crossover::edge_recombination` and `cargo test --test test_rng_determinism erx_thread_count_independent` | ✅ | ✅ green |
| RNG-05 | Concurrent seeded/unseeded/empty/legacy-noise runs isolated, start order rotated (93-04) | integration | `cargo test --test test_rng_isolation concurrent_runs_isolated` | ✅ | ✅ green |
| RNG-05 | Worker-caller isolation inside `pool.install`; nested run inside a fitness function (93-04) | integration | `cargo test --test test_rng_isolation worker_caller_isolated` and `cargo test --test test_rng_isolation nested_run_isolated` | ✅ | ✅ green |
| RNG-06 | Legacy `set_seed`/`make_rng` formula pin (serialized binary, 93-04) | integration | `cargo test --test test_rng_isolation legacy_shim_formula` | ✅ | ✅ green |
| RNG-06 | No context leak after run / after panic, caller and every worker (93-04) | integration | `cargo test --test test_rng_isolation no_context_leak` | ✅ | ✅ green |
| RNG-06 | Unseeded runs differ; no measurable overhead against 0820f71 (93-04) | integration + bench | `cargo test --test test_rng_isolation unseeded_runs_differ`; `cargo bench --bench ga_run` | ✅ | ✅ green (test run in 93-06; overhead record from 93-04) |
| D-06 | Second `run()` restarts from the same keys (93-04) | integration | `cargo test --test test_rng_isolation second_run_same_keys` | ✅ | ✅ green |
| RNG-06 | `make_rng_stream` values unchanged since 0820f71 (93-04) | unit | `cargo test --test test_rng make_rng_stream_values_pinned` | ✅ | ✅ green |
| — | Guard nesting, fork determinism, `Legacy` passthrough, domain separation (93-01) | unit | `cargo test --lib rng::` | ✅ | ✅ green |
| RNG-06 / D-05 | Re-pinned golden and baselines; rastrigin golden equal at 1 and 8 threads (93-05) | integration | `cargo test --test golden_tests` and `cargo test --test test_f64_fingerprint --test test_local_search_baseline --test test_run_control_determinism` | ✅ | ✅ green |

*Status: ⬜ pending · ✅ green · ❌ red · ⚠️ flaky*

---

## Wave 0 Requirements

- [x] `tests/test_rng_determinism.rs` — new top-level test binary; helpers `on_pool(n, f)`, `fingerprint(&Population<_>)`
- [x] `tests/test_rng_isolation.rs` — new top-level test binary, every test serialized by one static lock; legacy-formula pin and isolation tests (93-04)
- [x] `tests/test_rng.rs` — `make_rng_stream` value pin captured at 0820f71 (93-04)
- [x] `src/rng.rs` `#[cfg(test)]` — guard and fork semantics

---

## Manual-Only Verifications

| Behavior | Requirement | Why Manual | Test Instructions |
|----------|-------------|------------|-------------------|
| Re-pinned macOS-aarch64 fingerprints | D-05 | CI has no macOS runner | Run `cargo test --test test_f64_fingerprint --test test_local_search_baseline --test test_run_control_determinism` on macOS aarch64 after the re-pin commit |

---

## Validation Sign-Off

- [x] All tasks have `<automated>` verify or Wave 0 dependencies
- [x] Sampling continuity: no 3 consecutive tasks without automated verify
- [x] Wave 0 covers all MISSING references
- [x] No watch-mode flags
- [ ] Feedback latency < 60s (not met: the full suite takes about 2 minutes; the quick command is within bounds)
- [x] `nyquist_compliant: true` set in frontmatter

**Approval:** gate green on stable and 1.95 (93-06); see 93-06-SUMMARY.md

## Gate record (93-06)

Commands run at HEAD after 7608f73. All rows above were also run one by one with the commands in the table.

- `cargo test`: 1997 passed, 0 failed. `--features serde`: 2070. `--all-features`: 2155. `--no-default-features`: 1971. `--no-default-features --features logging`: 1989.
- `golden_tests`, `test_f64_fingerprint`, `test_local_search_baseline`, `test_run_control_determinism`: each ok on macOS aarch64.
- 1.95 (with `RUSTC` and `RUSTDOC` both set to the 1.95 binaries): `cargo test` 1997 passed; `--no-default-features` 1971 passed.
- clippy (default and all features) clean; `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps` clean; `cargo fmt --check` clean.
- wasm32 check on 1.95 passes; on the default (stable 1.100.1) toolchain it fails inside dependencies (value-bag, either, zerocopy), as noted in 93-04.
- `cargo +nightly public-api diff 0820f71..HEAD --deny changed --deny removed --deny added`: no added, changed or removed item.
- Flaky tests (present at 0820f71, see deferred-items.md): `test_local_search::contract_runs_under_every_strategy` and `test_selection_lexicase_diversity::test_lexicase_produces_more_specialists_than_tournament` in the `test_operations` binary.
