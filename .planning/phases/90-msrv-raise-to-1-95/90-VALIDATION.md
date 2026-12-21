---
phase: "90"
slug: "msrv-raise-to-1-95"
status: validated
nyquist_compliant: true
wave_0_complete: true
created: "2026-12-21"
---

# Phase 90 — Validation Strategy

> Reconstructed from PLAN `<automated>` verify blocks and SUMMARYs (State B). The phase is config/CI/docs:
> "tests" are toolchain-pinned cargo runs plus structural checks on workflows and docs. Ongoing enforcement
> is CI itself: `.github/workflows/msrv.yml` (1.95) and `.github/workflows/rust-clippy.yml` (stable).

---

## Test Infrastructure

| Property | Value |
|----------|-------|
| **Framework** | cargo test (Rust) + shell/python structural checks |
| **Config file** | `Cargo.toml`, `.github/workflows/msrv.yml`, `.github/workflows/rust-clippy.yml` |
| **Quick run command** | `cargo clippy --all-targets --all-features && cargo test --quiet --test golden_tests` |
| **Full suite command** | `cargo test --quiet && cargo test --quiet --features serde` (stable) + same on 1.95 |
| **Estimated runtime** | ~120 seconds per toolchain |

**Local 1.95 caveat:** `rustup run 1.95 cargo …` resolves Homebrew rustc 1.100 on this machine. Put
`~/.rustup/toolchains/1.95-aarch64-apple-darwin/bin` first on PATH (and `RUSTUP_TOOLCHAIN=1.95`) and confirm
`rustc -V` reports 1.95.0. CI is unaffected.

---

## Sampling Rate

- **After every task commit:** quick run command
- **After every plan wave:** full suite on stable; MSRV command set on 1.95
- **Before `/gsd-verify-work`:** full suite green on both toolchains
- **Max feedback latency:** ~120 seconds

---

## Per-Task Verification Map

| Task ID | Plan | Wave | Requirement | Threat Ref | Secure Behavior | Test Type | Automated Command | File Exists | Status |
|---------|------|------|-------------|------------|-----------------|-----------|-------------------|-------------|--------|
| 90-01-01 | 01 | 1 | MSRV-01, MSRV-02 | — | N/A | build/structural | 1.95 `cargo check` + `cargo test --test golden_tests`; msrv.yml parses, pins `dtolnay/rust-toolchain@1.95`; `rust-version = "1.95"` | ✅ | ✅ green |
| 90-01-02 | 01 | 1 | MSRV-01, MSRV-02 | — | N/A | build/structural | 1.95 check (default, no-default, all-features, wasm32 lib ±serde/visualization) + test across the 9 CI feature rows; msrv.yml contains the D-03 run lines, no `continue-on-error` | ✅ | ✅ green |
| 90-02-01 | 02 | 2 | MSRV-03, MSRV-01 | — | N/A | lint | `cargo clippy --all-targets --all-features` emits no `warning`/`error` lines; `cargo test --features serde --test gp` | ✅ | ✅ green |
| 90-02-02 | 02 | 2 | MSRV-03, MSRV-01 | — | N/A | lint/build/structural | rust-clippy.yml on `dtolnay/rust-toolchain@stable` + checkout v4; stable test/serde/golden/doc `-D warnings`; 1.95 re-run after dep change | ✅ | ✅ green |
| 90-03-01 | 03 | 2 | MSRV-03 | — | N/A | doc structural | CHANGELOG top section `## [3.2.0] - Unreleased` with MSRV block; README MSRV line, policy, Prerequisites | ✅ | ✅ green |
| 90-03-02 | 03 | 2 | MSRV-03 | — | N/A | doc structural | zero `1.81` in README/CONTRIBUTING/docs/Cargo.toml; 1.95 present; docs/gp.md serde_stacker note | ✅ | ✅ green |

*Status: ⬜ pending · ✅ green · ❌ red · ⚠️ flaky*

Re-run by validate-phase on 2026-12-21: all checks green (1.95 via PATH-pinned toolchain, rustc 1.95.0).

---

## Wave 0 Requirements

Existing infrastructure covers all phase requirements.

---

## Manual-Only Verifications

| Behavior | Requirement | Why Manual | Test Instructions |
|----------|-------------|------------|-------------------|
| MSRV job green on GitHub Actions | MSRV-02 | Needs the PR into `milestone/v3.2.0` to exist | `GITHUB_TOKEN= gh pr checks <pr>` — `msrv` job passes |
| Stable wasm32 check | MSRV-01 | No stable toolchain ≥1.95 with wasm32 std installed locally | Covered by `wasm-check.yml` in CI |

---

## Validation Sign-Off

- [x] All tasks have `<automated>` verify or Wave 0 dependencies
- [x] Sampling continuity: no 3 consecutive tasks without automated verify
- [x] Wave 0 covers all MISSING references
- [x] No watch-mode flags
- [x] Feedback latency < 120s
- [x] `nyquist_compliant: true` set in frontmatter

**Approval:** approved 2026-12-21
