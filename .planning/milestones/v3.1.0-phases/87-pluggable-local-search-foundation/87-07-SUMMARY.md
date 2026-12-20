# Phase 87 Plan 07 Summary: N-Queens Example, Docs, and Changelog

## Completed Tasks

### Task 1: N-Queens Custom Operator Example
- **File**: `examples/memetic_nqueens.rs`
- **Board size**: 32, Population: 80, Generations: 100, Seed: 42
- **Operator**: `MinConflictsSwap` implementing `ChromosomeLocalSearch<UniqueChromosome<i32>>`
- **Results**: Plain GA: 2 conflicts, Memetic GA: 0 conflicts
- **Reproducibility**: Verified identical output on two runs with same seed
- **Smoke test**: Added to `tests/test_examples.rs`
- **No-default-features check**: Passes

### Task 2: Documentation and Release Notes
- **docs/memetic.md**: Complete rewrite with:
  - `ChromosomeLocalSearch<U>` trait documentation
  - `LocalSearchContext` fields and helpers
  - `HillClimbingConfig` table (step_size, max_iterations)
  - `LocalSearchApplicationStrategy` variants with named fields
  - "Writing Your Own Operator" section with template
  - "Good to Know" section covering penalised fitness, FeasibilityRules, reproducibility scope, deadline, FixedFitness, lexicase, fitness function requirement
  - Usage example based on memetic_rastrigin
  - Link to memetic_nqueens example

- **docs/constraints.md**: Added penalty direction rule (added for Minimization/FixedFitness, subtracted for Maximization)

- **docs/examples.md**: Added memetic_nqueens to catalog

- **README.md**: Added memetic_nqueens to examples table; updated memetic algorithms feature description

- **src/engines/ga/mod.rs**: Fixed `local_search` table entry to show `Option<LocalSearchConfiguration>` and builder methods

- **src/traits/configuration.rs**: Fixed `LocalSearchConfig` example to use `Range<f64>` instead of `Binary`

- **src/operations/local_search.rs**: Fixed doc link to `ChromosomeLocalSearch`

### Task 3: CHANGELOG
- **Added — Pluggable local search (GitHub #294)**: trait, context, builder, adapters, RNG stream, f32 support, example
- **Fixed — Local search and constraint penalties (GitHub #294)**: HillClimbing direction/config, penalty subtraction for Maximization, penalised fitness, FeasibilityRules ignored, checkpoint resume
- **Changed — Local search (GitHub #294)**: strict errors, build() rejections, revert worse results, seeded results change

### Verification Gates
- ✅ `cargo test` - all tests pass
- ✅ `cargo test --features serde` - passes
- ✅ `cargo test --no-default-features` - passes
- ✅ `cargo test --doc` - passes
- ✅ `cargo test --test golden_tests` - passes
- ✅ `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps` - passes
- ✅ `cargo test --test test_examples memetic_nqueens` - passes
- ✅ `cargo run --release --example memetic_nqueens` - Plain GA: 2 conflicts, Memetic GA: 0 conflicts
- ✅ Reproducibility verified: identical output on two runs
- ✅ `cargo check --no-default-features --example memetic_nqueens` - passes
- ✅ Clippy check on phase files - passes

## Acceptance Criteria Met
- LS-10: docs match real types, runnable custom operator for `UniqueChromosome`
- All five success criteria of Phase 87 covered by passing tests
- Standard phase gate green on all feature combinations

## Files Modified
- `examples/memetic_nqueens.rs` (new)
- `tests/test_examples.rs`
- `docs/memetic.md`
- `docs/constraints.md`
- `docs/examples.md`
- `README.md`
- `CHANGELOG.md`
- `src/engines/ga/mod.rs`
- `src/traits/configuration.rs`
- `src/operations/local_search.rs`
- `tests/test_examples.rs`
- `tests/test_local_search_determinism.rs` (clippy allowances)
- `tests/engines/local_search.rs` (clippy allowances)
- `tests/test_local_search_determinism.rs` (clippy allowances)