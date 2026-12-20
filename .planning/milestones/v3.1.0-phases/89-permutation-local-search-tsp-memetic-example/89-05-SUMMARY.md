---
phase: 89-permutation-local-search-tsp-memetic-example
plan: 05
type: execute
wave: 3
depends_on: ["89-01", "89-02"]
subsystem: operations/local_search
tags: [local-search, permutation, build-guard, operator-compat, enum-variants]
requirements: [PLS-05]
dependency_graph:
  requires: [89-01, 89-02]
  provides:
    - "LocalSearch::PermutationHillClimbing(PermutationHillClimbingConfig) and LocalSearch::SimulatedAnnealing(SimulatedAnnealingConfig)"
    - "OperatorCompat::is_permutation_encoding() (default false; UniqueChromosome true)"
    - "local_search_check<U>(configuration, custom_operator: Option<&dyn ChromosomeLocalSearch<U>>, has_fitness_fn)"
    - "build()-time rejection of permutation operators on non-permutation chromosomes (enum and opted-in custom operators)"
  affects: [89-06, 89-07]
tech_stack:
  added: []
  patterns:
    - "Enum variants with Copy config payloads; per-variant dispatch in ChromosomeLocalSearch for LocalSearch"
    - "Defaulted trait method (is_permutation_encoding) keeps OperatorCompat non-breaking"
    - "No catch-all arm in local_search_check or the adapter matches"
key_files:
  created: []
  modified:
    - src/operations/local_search.rs
    - src/operations/local_search/adapter.rs
    - src/traits/operator_compat.rs
    - src/traits/operators.rs
    - src/types/chromosomes/unique.rs
    - src/validators/generic_validator.rs
    - src/engines/ga/mod.rs
    - tests/engines/local_search.rs
decisions:
  - "Custom operators win over the enum in local_search_check: when one is registered, the enum variant is not checked, and the operator is rejected only if requires_permutation() is true on a non-permutation chromosome (D-05)"
  - "Legacy LocalSearchOperator::improve on the permutation variants returns GaError::LocalSearchError; factory_with_config returns its HillClimbingConfig unchanged for them"
  - "MultiUniqueChromosome is left untouched; the default is_permutation_encoding() == false applies and a test pins it"
  - "LocalSearch::HillClimbing keeps requires_permutation() == false in the adapter"
metrics:
  duration: "~25 minutes"
  completed_date: "2026-12-14"
status: complete
actuals:
  tokens: 4600
  tasks: 2
  commits: 2
  plan_head_before: f7fd78946d918406ad4c1ab52036205abc86beee
  plan_head_after: 07d88e658d9bb3be55a407fe0419b061ffad1bc6
---

# Phase 89 Plan 05: LocalSearch permutation variants and build() guard Summary

`LocalSearch::PermutationHillClimbing(..)` and `LocalSearch::SimulatedAnnealing(..)` now work through `with_local_search` on a `UniqueChromosome` Ga, and `Ga::build()` rejects them (and any custom operator whose `requires_permutation()` is true) on chromosomes that are not a single permutation.

## What was built

**Task 1 (tracer, commit 5b9cc3c).**
- `LocalSearch` gained the two variants (still `Copy`, serde-derived). The legacy `LocalSearchOperator::improve` returns `GaError::LocalSearchError` for them; `factory_with_config` returns its config unchanged for them.
- `impl ChromosomeLocalSearch<U> for LocalSearch` dispatches with a full match to each config's context-aware `improve` and overrides `requires_permutation`; `LocalSearchConfiguration::built_in_operator` matches on `method`.
- `OperatorCompat::is_permutation_encoding()` (default `false`, documented, doc example extended); `UniqueChromosome<T>` returns `true`; `multi_unique.rs` untouched.
- `local_search_check` gained `OperatorCompat` in its bound and arms for both variants (no catch-all) that reject non-permutation chromosomes with a `ConfigurationError` naming the variant, the type, `UniqueChromosome` and the MultiUnique caveat, then return `config.validate()` errors.
- A rustdoc example on the PermutationHillClimbing variant builds and runs an 8-city `UniqueChromosome<i32>` Ga and asserts that the same variant on `Range<f64>` makes `build()` fail.

**Task 2 (TDD, commit 07d88e6).**
- RED: the `permutation_guard` test module was written first; only the custom-operator test failed (expected, since the boolean flag skipped the check).
- GREEN: `local_search_check` now takes `Option<&dyn ChromosomeLocalSearch<U>>`; `Ga::build()` passes `self.local_search_operator.as_deref()`.
- 9 `permutation_guard_*` tests (8 without serde, 9 with): range rejection for both variants, MultiUnique rejection, Unique accept and run (`local_search.applied > 0`), custom operator requiring permutation rejected, default custom operator unchecked, invalid `target_acceptance` rejected, encoding flags, legacy improve error, serde round trip (`"HillClimbing"` string unchanged, new variants round-trip).
- The stale "wired in by a later plan" note on `ChromosomeLocalSearch::requires_permutation` was updated.

## Callers of local_search_check that changed

- `src/engines/ga/mod.rs` `build()`: the only caller; second argument changed from `self.local_search_operator.is_some()` to `self.local_search_operator.as_deref()`. A grep over `src`, `tests`, `benches` and `examples` found no others.

## Flagged assumption (PLS-05)

The guard is a build-time type check only. A custom operator that does not declare `requires_permutation()` stays unchecked (D-05 narrows Phase 87 D-07 only for opting-in operators). Reviewer should confirm at verify time.

## Deviations from Plan

None. The plan executed as written. `cargo fmt` touched an unrelated file (`tests/engines/test_local_search_stats.rs`); that change was reverted and only listed files were staged. The plan listed `src/operations/local_search/adapter.rs` key link to `permutation_hill_climbing.rs` via `built_in_operator`; that holds. `src/traits/operators.rs` was edited for a one-line doc fix and is not in the plan's `files_modified`.

## Verification

- `cargo test --doc PermutationHillClimbing`: 3 passed.
- `cargo test --test test_engines permutation_guard`: 8 passed; with `--features serde`: 9 passed.
- `cargo test --test test_engines -- local_search`: passes.
- `cargo test --no-fail-fast` and `cargo test --features serde --no-fail-fast`: no failures on the final run. The known flaky `f32_converge_eda` (logged in deferred-items.md) failed once in an earlier run and was not investigated.
- `cargo clippy` (lib, and `--all-targets` for the touched files): no warnings from this plan.
- `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps`: clean.
- `cargo check --target wasm32-unknown-unknown` (rustup toolchain): passes.
- Acceptance greps: `is_permutation_encoding` count in `multi_unique.rs` is 0; `_ =>` count in `local_search_check` is 0; `has_custom_operator` count is 0.

## Known Stubs

None.

## Threat Flags

None. T-89-18, T-89-19 and T-89-21 are mitigated by the build guard, `validate()` calls and the serde round-trip test.

## Self-Check: PASSED

- 5b9cc3c and 07d88e6 are ancestors of HEAD.
- All eight modified files exist and the `permutation_guard_*` tests pass.
