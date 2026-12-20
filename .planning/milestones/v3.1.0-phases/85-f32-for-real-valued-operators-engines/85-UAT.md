---
status: complete
phase: 85-f32-for-real-valued-operators-engines
source:
  - .planning/phases/85-f32-for-real-valued-operators-engines/85-01-SUMMARY.md
  - .planning/phases/85-f32-for-real-valued-operators-engines/85-02-SUMMARY.md
  - .planning/phases/85-f32-for-real-valued-operators-engines/85-03-SUMMARY.md
  - .planning/phases/85-f32-for-real-valued-operators-engines/85-04-SUMMARY.md
  - .planning/phases/85-f32-for-real-valued-operators-engines/85-05-SUMMARY.md
started: 2026-12-14T15:45:00.000Z
updated: 2026-12-14T15:22:49.566Z
---

## Current Test

[testing complete]

## Tests

### 1. Envelope-clamp semantics for multi-entry Range<f32> (Research A2)
expected: When a Range<f32> has multiple range entries (e.g., [(0.0, 1.0), (5.0, 6.0)]), with_real_value should clamp to the envelope (min lo, max hi) across all entries. This means a value in a later range entry (e.g., 5.5) is preserved if within the overall envelope. Confirm this is the intended product behaviour.
result: pass

### 2. f64 fingerprints unchanged (F32-05, automated)
expected: Pre-edit f64 to_bits fingerprints for 9 mutation paths, 6 crossover paths and 5 engines were committed before any src/ edit and still match on the capture platform. The 4 golden tests pass on all platforms.
result: pass
source: automated
coverage_id: D1

### 3. Range<f32> and MultiRangeGenotype<f32> implement RealGene with unchanged f64 API (F32-01, automated)
expected: The f32 RealGene impls use the same trait signature as f64. f64 impls are byte-identical. Test real_gene_f64_api_unchanged_no_clamp passes.
result: pass
source: automated
coverage_id: D2

### 4. CMA-ES converges on Range<f32> at off-grid optimum and keeps genes in bounds when optimum outside box (F32-03, automated)
expected: CMA-ES converges on a 5-D shifted sphere with off-grid optimum 0.1 within F32_TOL (1e-4). With optimum outside box (10, box [-5,5]), every f32 gene stays finite and within [-5, 5]. Tests f32_converge_cma_es_off_grid and f32_bounds_cma_es_optimum_outside_box pass.
result: pass
source: automated
coverage_id: D3

### 5. Ga<RangeChromosome<f32>> with SBX + Gaussian converges with genes finite and in range (F32-04, automated)
expected: GA with SBX + Gaussian on 5-D shifted sphere reaches fitness < 1e-2 with every gene finite and inside declared range. Test f32_converge_ga_sbx_gaussian passes.
result: pass
source: automated
coverage_id: D4

### 6. RealGene f32 contract: keep-previous on non-finite, f64 clamp, first-entry bounds, envelope clamp, overflow, boundary, degenerate/inverted bounds, metadata, Send + Sync (F32-03, automated)
expected: 11 contract tests pass covering D-01 (keep-previous on NaN/inf), D-02 (f64 untouched), D-05 (first-entry bounds), envelope clamp (A2), overflow, boundary, degenerate/inverted bounds, metadata preservation, and Send+Sync. Test real_gene_f64_api_unchanged_no_clamp confirms f64 path unchanged.
result: pass
source: automated
coverage_id: D5

### 7. f32 non-finite guard for all 8 mutation operators (9 narrowing sites)
expected: All 9 mutation narrowing sites (Gaussian 2, Cauchy, LevyFlight, Polynomial, Uniform, NonUniform, Differential, SelfAdaptiveGaussian) use narrow_keep_finite. NaN parameters (sigma, scale, alpha, eta, b, F) no longer reach f32 genes — genes keep previous value. 19 bounds tests pass across 5 BOUND_SETS including degenerate/inverted ranges.
result: pass

### 8. f32 non-finite guard for all 6 crossover operators (9 narrowing sites) + coverage matrix
expected: All 9 crossover narrowing sites (SBX 2, Arithmetic 2, BlendAlpha 2, UNDX, SPX, PCX) use narrow_keep_finite. NaN parameters (sbx_eta, arithmetic_alpha, blend_alpha, undx_sigma_xi, pcx_sigma_zeta) no longer reach f32 children — children keep parent value. 15 crossover bounds tests pass. Coverage matrix (test_f32_coverage.rs) is compile-time exhaustive (no wildcard match) with 8 tests proving every real-valued mutation/crossover runs on f32 and f64.
result: pass

### 9. DE, Scatter, PSO, EDA converge on f32 within documented tolerances; checkpoint round-trip works
expected: All 5 RealGene engines (CMA-ES, DE, Scatter, PSO, EDA) converge on 5-D shifted sphere within per-engine tolerances (TOL_DE/PSO/SCATTER=1e-4, TOL_EDA=1e-2). Every f32 gene finite and in bounds even with optimum outside box. MultiRange f32 works for DE, CMA-ES, PSO. Checkpoint round-trip: f32 population saves/loads bit-exactly (to_bits identical), resumes with correct stats length, null gene value rejected with GaError::CheckpointError.
result: pass

### 10. Documentation complete and full phase gate green
expected: RealGene rustdoc has #f32 genes, #Precision floor, #Limitations sections with runnable doctest. docs/traits.md has RealGene section with behaviour table, example, precision floor, checkpoint note. Engine docs (engines.md, pso.md, cma.md, eda.md) list f32 genes. CHANGELOG.md has [3.1.0] entry. All gates: cargo test (529+), cargo test --features serde (295+), golden_tests (4), test_f64_fingerprint (1, no SKIPPED), clippy (0 warnings on new files), rustdoc (0 warnings), Cargo.toml unchanged, narrowing gate (0 bare sites). wasm32 check defers to CI (E0463 toolchain gap).
result: pass

## Summary

total: 10
passed: 10
issues: 0
pending: 0
skipped: 0

## Gaps

[none yet]

## Deferred Follow-Ups

[none yet]