# Plan 85-03 Summary: f32 non-finite guard for all crossover operators + coverage matrix

**Completed:** 2026-12-10

## Changes

### Crossover operator edits (9 narrowing sites in 6 files)
All final `T::from_f64(clamped)` calls replaced with `narrow_keep_finite(clamped, parent_gene.value, T::from_f64)`:

1. `src/operations/crossover/sbx.rs` (2 sites: child1, child2)
2. `src/operations/crossover/arithmetic.rs` (2 sites: child1, child2)
3. `src/operations/crossover/blend_alpha.rs` (2 sites: child1, child2)
4. `src/operations/crossover/undx.rs` (1 site, parent 0 value)
5. `src/operations/crossover/spx.rs` (1 site, parent 0 value)
6. `src/operations/crossover/pcx.rs` (1 site, parent 0 value)

### Test file: `tests/operations/test_f32_bounds.rs` (appended)
- Crossover helper functions: `build_parents_f32`, `build_three_parents_f32`, `assert_children_in_bounds_f32`, `assert_children_keep_parent`
- Crossover tests (15): NaN-parameter keeps-parent for SBX, Arithmetic, BlendAlpha, UNDX, PCX; identical-parents tests for 2-parent and multi-parent; empty-ranges overflow tests for 2-parent and SPX; property tests for all 6 crossovers across BOUND_SETS

### Coverage matrix: `tests/operations/test_f32_coverage.rs`
- Compile-time exhaustive `mutation_kind` (18 variants, no wildcard) + `crossover_kind` (18 variants, no wildcard)
- Runtime completeness checks: `mutation_samples()`, `crossover_samples()` cover all variants
- Tests (8):
  1. `f32_coverage_mutation_samples_cover_every_variant`
  2. `f32_coverage_crossover_samples_cover_every_variant`
  3. `f32_coverage_real_mutations_run_on_f32_and_f64` — 200 apps each, verifies Cauchy, LevyFlight, Uniform, Creep, SelfAdaptiveGaussian, NonUniform, Differential exercised for f32
  4. `f32_coverage_type_agnostic_mutations_smoke_f32` — Swap/Inversion/Scramble preserve multiset
  5. `f32_coverage_real_crossovers_run_on_f32_and_f64` — 200 crosses each, verifies UNDX, SPX, PCX for f32
  6. `f32_coverage_gene_swap_crossovers_smoke_f32` — TypeAgnostic crossovers OK on f32
  7. `f32_coverage_multi_range_gaussian_and_uniform_crossover` — MultiRange f32: 500 Gaussian + 500 Uniform, all finite/in-bounds
  8. `f32_coverage_empty_chromosome_parity_f32_f64` — 0-gene parity (Ok/Err/Panic class matches), 1-gene in-bounds

### Registered in `tests/test_operations.rs`

## Verification

| Gate | Result |
|------|--------|
| `cargo test --test test_operations test_f32_bounds` | 34 passed |
| `cargo test --test test_operations test_f32_coverage` | 8 passed |
| `cargo test --test test_operations` | 441 passed |
| `cargo test --test test_f64_fingerprint` | 1 passed (no SKIPPED) |
| `cargo test --test golden_tests` | 4 passed |
| `git diff --quiet 18e0f28 -- Cargo.toml` | OK |
| Phase-wide narrowing gate (0 bare sites in 14 mutation/crossover files) | OK |

## Exhaustive Match Compile-Failure Test

Temporarily commenting out one arm of `mutation_kind` causes `cargo test --test test_operations test_f32_coverage` to fail with E0004 (non-exhaustive patterns). Reverted immediately.

## Multi-Parent Pre-Guard Status

| Test | RED pre-guard? |
|------|----------------|
| `f32_bounds_undx_nan_sigma_keeps_parent0` | Yes |
| `f32_bounds_pcx_nan_sigma_keeps_parent0` | Yes |
| `f32_bounds_multi_parent_identical_parents` | No (identical parents already handled by early-return in UNDX/SPX/PCX) |
| `f32_bounds_spx_empty_ranges_overflow_finite` | No (SPX empty-ranges already finite due to envelope logic) |