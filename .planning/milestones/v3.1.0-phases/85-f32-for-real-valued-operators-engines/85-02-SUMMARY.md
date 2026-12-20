# Plan 85-02 Summary: f32 non-finite guard for all mutation operators

**Completed:** 2026-12-10

## Changes

### New module: `src/operations/narrowing.rs`
- `pub(crate) fn narrow_keep_finite<T: Copy + 'static>(new_f64: f64, previous: T, from_f64: impl FnOnce(f64) -> T) -> T`
- 9 unit tests covering f32 NaN/±inf/overflow, f64/i32/i64 untouched, idempotency

### Mutation operator edits (9 narrowing sites in 8 files)
All final `T::from_f64(clamped)` calls replaced with `narrow_keep_finite(clamped, gene.value, T::from_f64)`:

1. `src/operations/mutation/gaussian.rs` (2 sites: `gaussian_mutation`, `multi_range_gaussian_mutation`)
2. `src/operations/mutation/cauchy.rs` (1 site)
3. `src/operations/mutation/levy_flight.rs` (1 site)
4. `src/operations/mutation/polynomial.rs` (1 site)
5. `src/operations/mutation/uniform.rs` (1 site)
6. `src/operations/mutation/non_uniform.rs` (1 site)
7. `src/operations/mutation/differential.rs` (1 site, inside `try_type!` macro)
8. `src/operations/mutation/self_adaptive_gaussian.rs` (1 site)

### Test file: `tests/operations/test_f32_bounds.rs`
- Harness: `ITERATIONS=1000`, `BOUND_SETS=[(-3,3), (-0.0,1e-30), (-1e30,1e30), (1.5,1.5), (-1e-38,1e-38)]`
- Mutation tests (19): NaN-parameter keeps-previous for Gaussian, Cauchy, LevyFlight, Polynomial, NonUniform, Differential, SelfAdaptiveGaussian; property tests for all 7 + Uniform; f64 Gaussian NaN path unchanged (D-02); MultiRange Gaussian tests
- Registered in `tests/test_operations.rs`

## Verification

| Gate | Result |
|------|--------|
| `cargo test --lib narrowing` | 9 passed |
| `cargo test --test test_operations test_f32_bounds` | 19 passed |
| `cargo test --test test_operations` | 418 passed |
| `cargo test --test test_f64_fingerprint` | 1 passed (no SKIPPED) |
| `cargo test --test golden_tests` | 4 passed |
| `git diff --quiet 18e0f28 -- Cargo.toml` | OK |
| Phase-wide narrowing gate (0 bare sites) | OK |

## RED → GREEN History

Each NaN test was committed failing (RED), then the guard was added and test passed (GREEN):
- `test(85-02): failing f32 Gaussian non-finite tests` → `feat(85-02): f32 non-finite guard for Gaussian mutation`
- `test(85-02): failing f32 Cauchy/Levy/Polynomial non-finite tests` → `feat(85-02): f32 non-finite guard for Cauchy/Levy/Polynomial/Uniform`
- `test(85-02): failing f32 NonUniform/Differential/SAG non-finite tests` → `feat(85-02): f32 non-finite guard for NonUniform/Differential/SAG`

## SelfAdaptiveGaussian NaN Injection

The NaN injection was **reachable**: `set_strategy_params(vec![f64::NAN; n])` + `sigma_min = NaN` caused the gene to keep its previous value. Test `f32_bounds_self_adaptive_nan_sigma_keeps_previous` went RED then GREEN.