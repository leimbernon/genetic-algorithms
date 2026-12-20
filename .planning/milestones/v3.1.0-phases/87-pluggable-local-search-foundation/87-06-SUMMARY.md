# Phase 87 Plan 06 Summary: HillClimbingConfig Direction and Configuration Fix

## Completed Tasks

### Task 1: Context-Aware HillClimbingConfig
- **File**: `src/operations/local_search/adapter.rs`
- Implemented `ChromosomeLocalSearch<U> for HillClimbingConfig` with:
  - Safe `Any` downcast to detect `Range<f64>` or `Range<f32>` once per call
  - Context-aware RNG via `ctx.rng` (no global `make_rng()`)
  - Direction-aware comparison via `ctx.is_better()` (respects Minimization/Maximization)
  - Deadline checking via `ctx.expired()` (periodic, every 8 iterations)
  - Safe gene mutation via downcast_mut, single-gene writes
  - f32 narrowing through `narrow_keep_finite` (keeps previous value on NaN/inf/overflow)
  - Revert on non-improvement (single gene revert)
  - Returns improvement count

- **File**: `src/operations/local_search.rs`
  - Updated `LocalSearch::HillClimbing` variant doc: context-aware impl for Range<f64>/Range<f32> in Ga, legacy impl only for Range<f64>
  - Added comment block above legacy `LocalSearchOperator` impl documenting it always minimises and Ga uses context-aware version

- **File**: `src/operations/local_search/adapter.rs`
  - `LocalSearchConfiguration::built_in_operator` now returns `&self.hill_climbing` (LS-09 fix)
  - `HillClimbingConfig::supports` and `HILL_CLIMBING_TYPES` extended to include `Range<f32>`

### Task 2: Tests and Baseline Re-capture
- **tests/operations/test_local_search.rs**: Added 4 operator-level tests:
  - `hill_climbing_improves_in_both_directions`: sphere minimised and negated sphere maximised for f64/f32
  - `hill_climbing_f32_stays_finite_and_in_bounds`: optimum outside bounds, huge step_size, no ranges
  - `hill_climbing_rejects_other_types`: Binary, Range<i32>, MultiRangeChromosome<f64> rejected
  - `hill_climbing_edge_inputs`: empty DNA, max_iterations:0, NaN step_size, inverted range

- **tests/engines/local_search.rs**: Added 4 engine integration tests:
  - `ls_hill_climbing_maximises`: negated sphere, explicit population, memetic improves
  - `ls_hill_climbing_honours_configuration`: counting fitness, max_iterations 0 vs 7, exact eval diff
  - `ls_build_accepts_range_f32`: Range<f32> GA builds and runs, genes finite/in-bounds
  - `ls_build_rejects_unsupported_numeric_types`: Range<i32> and MultiRangeChromosome<f64> rejected at build()

- **tests/test_local_search_baseline.rs**: Re-captured 8 fingerprints after RNG change (ctx.rng vs global counter)
  - Documented in module comment: last commit with old values

- **tests/test_local_search_determinism.rs**: Extended with:
  - `seeded_run_with_zero_iterations_equals_no_local_search`: max_iterations:0 equals no local search
  - `tests/operations/test_local_search.rs`: Added `hill_climbing_identical_on_1_and_4_threads` and `hill_climbing_stops_at_deadline`

### Verification Gates
- ✅ `cargo test --test test_operations test_local_search::hill_climbing_` - passes
- ✅ `cargo test --test test_engines ls_hill_climbing_` - passes
- ✅ `cargo test --test test_engines ls_build_` - passes
- ✅ Legacy impl unchanged (diff vs 0768d91) - passes
- ✅ `cargo test --test test_local_search_baseline` - passes (re-captured fingerprints)
- ✅ `cargo test --test test_local_search_determinism` - passes
- ✅ `cargo test --test test_operations test_local_search::hill_climbing_identical` - passes (with parallel feature)
- ✅ `cargo test --test test_f64_fingerprint && cargo test --test golden_tests` - passes
- ✅ `cargo test --no-default-features --test test_operations --test test_engines` - passes
- ✅ No `unsafe` in adapter.rs - verified
- ✅ No `make_rng()` in adapter.rs - verified
- ✅ Legacy impl byte-identical - verified

## Acceptance Criteria Met
- LS-09: HillClimbing follows Maximization and LocalSearchConfiguration.hill_climbing
- LS-06: Enum API unchanged, legacy impl byte-identical
- D-06 complete including f32 support
- No `unsafe`, no `make_rng()` in new code
- Existing legacy tests pass unchanged

## Files Modified
- `src/operations/local_search/adapter.rs`
- `src/operations/local_search.rs`
- `tests/operations/test_local_search.rs`
- `tests/engines/local_search.rs`
- `tests/test_local_search_baseline.rs`
- `tests/test_local_search_determinism.rs`
- `tests/operations/test_local_search.rs` (parallel tests)