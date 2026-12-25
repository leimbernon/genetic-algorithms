---
phase: 85-f32-for-real-valued-operators-engines
plan: 01
subsystem: real-valued-genes
tags: [f32, RealGene, cma-es, narrowing, fingerprint, to_bits, rust]

requires:
  - phase: 84
    provides: v3.1.0 milestone baseline (generic *Convertible operators, engines generic over U::Gene: RealGene)
provides:
  - "impl RealGene for Range<f32> and MultiRangeGenotype<f32> (single choke point for DE, Scatter, CMA-ES, PSO, EDA writes)"
  - "narrow_f32 pub(crate) helper: non-finite -> keep previous, clamp in f64, narrow, overflow -> keep previous"
  - "f64 to_bits fingerprint pin (20 cases) committed before any src/ edit"
  - "f32 tracer tests (CMA-ES converge + bounds safety, Ga SBX+Gaussian converge) and 11 RealGene f32 contract tests"
affects: [85-02, 85-03, 85-04, 85-05, f32 operator guard, f32 engine coverage, docs]

actuals:
  tokens: 8200
  tasks: 2
  commits: 3
plan_head_before: 18e0f281fa93e7bb991471bdd06695937c0f2161
plan_head_after: 9f84b705d4e58b0963548badcc51f5b7b4ed1ae2

tech-stack:
  added: []
  patterns:
    - "macro_rules! impl_real_gene_narrowed emits both f32 RealGene impls beside the untouched f64 impls"
    - "Dedicated single-#[test] integration binary for process-global-RNG characterisation tests"
    - "Platform-pinned to_bits fingerprints with capture mode that never passes"

key-files:
  created:
    - tests/test_f64_fingerprint.rs
    - tests/engines/test_f32_engines.rs
    - tests/traits/test_real_gene_f32.rs
  modified:
    - src/traits/real_gene.rs
    - tests/test_engines.rs
    - tests/test_traits.rs

key-decisions:
  - "Multi-entry Range<f32>::with_real_value clamps to the envelope (min lo, max hi) while bounds() stays first-entry (D-05); flagged costly assumption A2, not human-settled"
  - "f64 fingerprints are enforced only on macos-aarch64 (libm ulp differences); the 4 golden tests remain the cross-platform guard"
  - "No engine file, no operator file and no f64 impl was touched; engine bounds safety for f32 comes entirely from the RealGene choke point"

patterns-established:
  - "Non-finite or overflowing f32 narrowing keeps the previous gene value (D-01); never coerces NaN to a bound"
  - "Clamp via f64 max/min only after the finiteness check and only when lo <= hi (never f64::clamp)"

requirements-completed: [F32-01, F32-03, F32-04, F32-05]

coverage:
  - id: D1
    description: "f64 to_bits fingerprints for 9 mutation, 6 crossover and 5 engine paths committed before the first src/ edit; still match after the f32 impls"
    requirement: F32-05
    verification:
      - kind: unit
        ref: "tests/test_f64_fingerprint.rs#f64_fingerprints_unchanged"
        status: pass
      - kind: integration
        ref: "cargo test --test golden_tests (4 passed)"
        status: pass
    human_judgment: false
  - id: D2
    description: "Range<f32> and MultiRangeGenotype<f32> implement RealGene with the unchanged f64 trait API; f64 impls byte-identical"
    requirement: F32-01
    verification:
      - kind: unit
        ref: "tests/traits/test_real_gene_f32.rs#real_gene_f64_api_unchanged_no_clamp"
        status: pass
    human_judgment: false
  - id: D3
    description: "CMA-ES converges on Range<f32> at an off-grid optimum and keeps every gene finite and in bounds when the optimum lies outside the box"
    requirement: F32-03
    verification:
      - kind: integration
        ref: "tests/engines/test_f32_engines.rs#f32_converge_cma_es_off_grid"
        status: pass
      - kind: integration
        ref: "tests/engines/test_f32_engines.rs#f32_bounds_cma_es_optimum_outside_box"
        status: pass
    human_judgment: false
  - id: D4
    description: "Ga<RangeChromosome<f32>> with SBX + Gaussian converges below GA_TOL with every gene finite and in range"
    requirement: F32-04
    verification:
      - kind: integration
        ref: "tests/engines/test_f32_engines.rs#f32_converge_ga_sbx_gaussian"
        status: pass
    human_judgment: false
  - id: D5
    description: "RealGene f32 contract: keep-previous on non-finite, f64 clamp, first-entry bounds, envelope clamp, overflow, boundary, degenerate/inverted bounds, metadata, Send + Sync"
    requirement: F32-03
    verification:
      - kind: unit
        ref: "cargo test --test test_traits test_real_gene_f32 (11 passed)"
        status: pass
    human_judgment: false
  - id: D6
    description: "Envelope-clamp semantics for multi-entry Range<f32> (research A2) are the right product behaviour"
    verification: []
    human_judgment: true
    rationale: "Costly-to-reverse public semantics not settled in CONTEXT.md; a human should confirm envelope vs first-entry clamping"

duration: 20min
completed: 2026-12-10
status: complete
---

# Phase 85 Plan 01: f32 RealGene tracer Summary

**`impl RealGene` for `Range<f32>` / `MultiRangeGenotype<f32>` via one macro and a `narrow_f32` helper (reject non-finite, clamp in f64, narrow, overflow keeps previous), proven end-to-end on CMA-ES and Ga, with 20 f64 `to_bits` fingerprints pinned before any src edit**

## Performance

- **Duration:** about 20 min
- **Started:** approx. 2026-12-10T15:35Z
- **Completed:** 2026-12-10T15:55Z
- **Tasks:** 2
- **Files modified:** 6 (3 created, 3 modified)

## Accomplishments
- f64 behaviour pinned first: `tests/test_f64_fingerprint.rs` holds 20 captured `to_bits` fingerprints (9 mutation, 6 crossover, 5 engine paths) in its own single-test binary, committed in a test-only commit that precedes every src/ commit.
- The f32 `RealGene` choke point is in place with zero engine or operator edits: DE, Scatter, CMA-ES, PSO and EDA now accept f32 genes, and engine writes cannot leave the box or inject NaN/inf.
- Tracer proven end-to-end: CMA-ES lands exactly on the off-grid optimum 0.1 in f32 and stays pinned at 5.0 when the optimum is outside the box; `Ga` with SBX + Gaussian reaches best fitness around 1e-5 on the 5-D shifted sphere.
- 11 contract tests pin D-01 (keep previous), D-02 (f64 untouched), D-05 (first-entry bounds) and the boundary, precision, empty, adjacency and concurrency edges.

## Run Facts
- **CAPTURE_PLATFORM:** `("macos", "aarch64")`
- **Fingerprint commit SHA:** `531e656` (test-only; touches no file under src/)
- **Final GA `max_generations`:** 300 (unchanged from the plan; no raise needed)
- **Convergence margins (5 consecutive runs):** Ga best fitness 2.5e-6 to 1.1e-5 against `GA_TOL = 1e-2` (at least 900x margin, plan required 10x). CMA-ES best fitness 1.1e-17 with every gene exactly `0.1f32` (the f32 quantisation floor), far inside `F32_TOL = 1e-4`.
- Fingerprint test is deterministic: 3 consecutive passing runs and 3 identical capture-mode table hashes, no SKIPPED line on this machine.

## Task Commits

1. **Task 1 (tracer): pin f64 first, then Range<f32> gene -> RealGene choke point -> CMA-ES and Ga** - `531e656` (test, fingerprint pin) and `3db6d3a` (feat, f32 impls + tracer tests)
2. **Task 2: RealGene f32 contract tests** - `9f84b70` (test)

**Plan metadata:** committed separately (docs: complete plan)

## Files Created/Modified
- `tests/test_f64_fingerprint.rs` - f64 characterisation binary: 20 case fns, `EXPECTED`, `CAPTURE_PLATFORM`, capture mode
- `src/traits/real_gene.rs` - appended `narrow_f32` and `impl_real_gene_narrowed!(f32)`; lines 1-96 untouched (0 removal lines in diff)
- `tests/engines/test_f32_engines.rs` - 3 tracer tests with f32 helpers (`F32_TOL`, `OPT`, `GA_TOL`)
- `tests/test_engines.rs` - registers `mod test_f32_engines;`
- `tests/traits/test_real_gene_f32.rs` - 11 RealGene f32/f64 contract tests
- `tests/test_traits.rs` - registers `mod test_real_gene_f32;`

## Decisions Made
- Envelope clamp for multi-entry `Range<f32>::with_real_value` (research A2) with `bounds()` first-entry per D-05. Flagged costly; changing it later is a one-function swap plus a CHANGELOG "changed" entry.
- Fingerprints are platform-pinned (macos-aarch64); on other platforms the test prints `f64-fingerprint: SKIPPED ...` and the 4 golden tests stay the f64 guard.
- Engine bounds safety for f32 is delivered solely by the `RealGene` impl; engine files were not modified, so f64 engine behaviour is provably unchanged.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 1 - Bug] clippy `clone_on_copy` in the fingerprint test**
- **Found during:** Task 1 (clippy gate)
- **Issue:** `cfg.clone()` on `CrossoverConfiguration`, which is `Copy`.
- **Fix:** passed `cfg` by value. No fingerprint changed (re-verified).
- **Files modified:** tests/test_f64_fingerprint.rs
- **Committed in:** `3db6d3a`

**2. [Rule 3 - Blocking] Module registration order in tests/test_engines.rs**
- **Found during:** Task 1 (fmt check)
- **Issue:** the plan said to place `mod test_f32_engines;` directly after `mod test_ga;`, but rustfmt reorders `mod` items alphabetically and flagged a diff.
- **Fix:** registered it before `mod test_ga;` (still inside `mod engines`), keeping the file rustfmt-clean.
- **Files modified:** tests/test_engines.rs
- **Committed in:** `3db6d3a`

**3. [Rule 1 - Bug] clippy `manual_range_contains` in a contract test**
- **Found during:** Task 2 (clippy gate)
- **Fix:** used `(-0.0..=1e-30).contains(&out)`.
- **Files modified:** tests/traits/test_real_gene_f32.rs
- **Committed in:** `9f84b70`

---

**Total deviations:** 3 auto-fixed (2 Rule 1, 1 Rule 3)
**Impact on plan:** cosmetic; no behaviour or scope change.

## Issues Encountered
- `cargo check --target wasm32-unknown-unknown` could not run: the `wasm32-unknown-unknown` target is not installed for the active toolchain (`can't find crate for core`). The new code is pure arithmetic (no `Instant`, no rayon, no threads), so it is WASM-safe by construction, but CI's wasm-check workflow remains the authoritative gate.
- Pre-existing, out of scope: `cargo fmt` reports ordering diffs in `src/validators/generic_validator.rs`, and clippy/rustc report 4 deprecation and style warnings in the lib (e.g. `src/aos.rs`). Untouched.

## Tracer gate
Tracer `<verify>` re-run after the commit (fingerprints, f32 engine tests, goldens, src-ordering command): all passed. Tracer verified end-to-end; expansion (Task 2) proceeded.

## Known Stubs
None.

## Threat Flags
None. No new network, auth, file-access or schema surface. Threat register T-85-01 to T-85-03 and T-85-SC mitigated as planned (`Cargo.toml` unchanged versus `18e0f28`).

## User Setup Required
None - no external service configuration required.

## Next Phase Readiness
- Ready for plan 85-02. The f32 choke point and the f64 pin exist; later plans can add operator guards and the remaining engine coverage (DE, Scatter, PSO, EDA on f32) and re-run `cargo test --test test_f64_fingerprint` plus `cargo test --test golden_tests` after every operator change.
- Open item for a human: confirm the envelope-clamp choice (A2) before the docs plan freezes the semantics.

---
*Phase: 85-f32-for-real-valued-operators-engines*
*Completed: 2026-12-10*

## Self-Check: PASSED

- Files present: `tests/test_f64_fingerprint.rs`, `src/traits/real_gene.rs`, `tests/engines/test_f32_engines.rs`, `tests/traits/test_real_gene_f32.rs`
- Commits present on HEAD: `531e656`, `3db6d3a`, `9f84b70`
- Acceptance criteria and plan-level verification re-run: fingerprint 1 passed (no SKIPPED), `test_f32_engines` 3 passed, `test_real_gene_f32` 11 passed, goldens 4 passed, `cargo test` and doctests all green, `Cargo.toml` unchanged, f64 impls byte-identical (0 removal lines).
