---
phase: 89-permutation-local-search-tsp-memetic-example
plan: 01
type: execute
wave: 1
depends_on: []
subsystem: operations/local_search
tags: [local-search, memetic, permutation, hill-climbing, neighbourhood, tsp]
requirements: [PLS-01, PLS-03]
dependency_graph:
  requires: [88-04]
  provides:
    - PermutationHillClimbing (Swap / Insertion / TwoOpt / Mixed, FirstImprovement / BestImprovement)
    - PermutationMove contract (Swap / Insert / Reverse) for user delta hooks
    - neighbourhood helpers (decode, apply/undo, gain, ScanOrder, kinds_for, evaluate_move)
    - ChromosomeLocalSearch::requires_permutation
  affects: [89-02, 89-04, 89-05]
tech_stack:
  added: []
  patterns:
    - in-place whole-gene slice moves with exact inverses
    - zero-allocation modular-stride randomised scan
    - single gain() direction helper
    - variable-neighbourhood descent via a unified stage loop
key_files:
  created:
    - src/operations/local_search/neighbourhood.rs
    - src/operations/local_search/permutation_hill_climbing.rs
  modified:
    - src/operations/local_search.rs
    - src/operations.rs
    - src/traits/operators.rs
    - tests/operations/test_local_search.rs
decisions:
  - "Pair-index decode (Swap / TwoOpt) is an O(n) row walk with no allocation, not a closed form: n is small relative to a fitness evaluation, and the walk is trivially correct and bijective (unit-tested for n in 0..=7)"
  - "Insertion decode is closed form: from = index/(n-1), to = (index%(n-1)) shifted past from"
  - "Single-stage neighbourhoods and Mixed share one stage loop (accepted move -> stage 0, fruitless pass -> next stage, last stage fruitless -> stop); no separate single-stage path"
  - "no_improve resets when a move is evaluated as improving (gain > 0), in both acceptance modes; in BestImprovement the pass then applies the best improving move, so a pass cut short by budget or deadline still applies the best move already evaluated"
  - "PermutationMove derives Copy, Clone, Debug, PartialEq, Eq only (no Hash), exactly as the plan pinned it"
  - "Baseline: a non-finite stored fitness is re-evaluated once (counts outside max_iterations); an expired deadline returns Ok(0) before even that baseline evaluation"
metrics:
  duration: "~45 minutes"
  completed_date: "2026-12-14"
status: complete
actuals:
  tokens: 14600
  tasks: 3
  commits: 4
  plan_head_before: 9a7bd60cbbf2cebfc4041c58917ff55bc1c1e93b
  plan_head_after: a3e2e418211d70adb216ac957c3948d5eabe34dd
---

# Phase 89 Plan 01: PermutationHillClimbing and neighbourhood helpers Summary

Built-in permutation hill climber for `UniqueChromosome` with Swap / Insertion / TwoOpt / Mixed (VND) neighbourhoods and FirstImprovement / BestImprovement { sample_size } acceptance, on top of crate-private reorder-only move helpers, plus the defaulted `ChromosomeLocalSearch::requires_permutation` opt-in.

## What was built

- **`neighbourhood.rs`**: public `PermutationMove` (`Swap(i, j)`, `Insert(from, to)`, `Reverse(i, j)`, semantics pinned in rustdoc per D-01) and `PermutationNeighbourhood` (default `TwoOpt`, serde under the feature). Crate-private `MoveKind`, `move_count`, `decode_move`, `random_move`, `apply_move`, `undo_move`, `gain`, `ScanOrder`, `kinds_for`, `evaluate_move`. Only whole-gene `swap` / `rotate_left` / `rotate_right` / `reverse` are used, so gene ids stay unique.
- **`permutation_hill_climbing.rs`**: `HillClimbingAcceptance`, `PermutationHillClimbingConfig` (+ `Default` TwoOpt / FirstImprovement / 1000 / 500, `validate()`), `PermutationHillClimbing<G>` (manual `Clone` / `Debug`, `PhantomData<fn() -> G>`), one private `Climb` driver behind both `ChromosomeLocalSearch` impls (config and struct), both returning `requires_permutation() == true`.
- **`src/traits/operators.rs`**: `ChromosomeLocalSearch::requires_permutation(&self) -> bool { false }`.
- **Re-exports** in `src/operations/local_search.rs` and `src/operations.rs`.
- **Tests**: 8 in-file `neighbourhood` unit tests and 14 `permutation_hc_*` integration tests.

## Decode strategy for pair indices

Swap and TwoOpt map a linear index to the unordered pair `i < j` with an O(n) row walk (`row = n - 1`, subtract and advance until the index falls inside the row). No allocation, no sqrt, bijective by construction. Insertion uses a closed form. The in-file test decodes every index for n in 0..=7 and all three kinds and checks each valid move appears exactly once.

## TDD record

Task 1 was the tracer: it shipped the full TwoOpt + FirstImprovement path and ran it inside a real memetic `Ga` (`permutation_hc_two_opt_improves_tour_inside_ga`, `improved > 0`) before anything else was built on it. Interim `Err(LocalSearchError)` arms covered Mixed and BestImprovement.

Task 2 followed RED then GREEN:

- **RED** (`0dd0fd8`): five new tests plus the defaulted trait method and a `validate()` stub (so the tests compile and fail on behaviour, not on missing symbols). Four failed on their planned assertions: `permutation_hc_mixed_vnd_runs_all_stages` (Mixed returned the interim `LocalSearchError`), `permutation_hc_best_improvement_full_and_sampled` (BestImprovement returned the interim error instead of `Ok(1)`), `permutation_hc_rejects_invalid_config` (`validate()` returned `Ok(())`), `permutation_hc_requires_permutation` (default `false`). `permutation_hc_max_no_improve_stops_search` already passed because Task 1's driver implemented `max_no_improve`. Semantic assessment: each failing test executed and failed on the intended assertion. `gsd_run check tdd-red-evidence` has no cargo report adapter, so no classifier record was produced; the cargo output above is the evidence.
- **GREEN** (`04c3385`): unified stage loop, BestImprovement (full and sampled), `validate()`, `requires_permutation` overrides. All 7 tests passed.

Task 3 added the PLS-01 / PLS-03 truth tests (`a3e2e41`). They all passed on first run, so no driver defect was found or fixed in Task 3. A mutation check (flipping the Maximization branch of `gain`) made `permutation_hc_min_max_mirrored` and `permutation_hc_property_valid_permutation_never_worse` fail; the source was restored.

## Verification

- `cargo test --test test_operations permutation_hc`: 14 passed.
- `cargo test --lib neighbourhood`: 8 passed.
- `cargo test --test test_operations local_search`: 31 passed, no regression.
- `cargo test` and `cargo test --features serde`: no failures.
- `cargo clippy --all-targets`: nothing reported for the new files (pre-existing warnings in unrelated test files remain).
- `cargo doc --no-deps`: zero warnings.
- `cargo check --target wasm32-unknown-unknown` (rustup toolchain, per RESEARCH Pitfall 11): clean.
- Acceptance greps: no `Instant::now`, no `make_rng()` in the operator, no `local_search/mod.rs`, no `is_multiple_of` / `is_none_or` / `is_sorted`.

## Deviations from Plan

None - plan executed as written. Minor notes:

- The Task 2 RED commit carries the final `requires_permutation` trait method and a `validate()` stub, so it is not a pure test-only commit. This keeps the RED on behavioural assertions rather than compile errors.
- The pre-staged phase-start `.planning/STATE.md` update was swept into the Task 1 commit (`d044642`) because it was already in the index; it is not part of the plan's file list.

## Flagged assumption review (PLS-03)

The plan flagged PLS-03 as an unclassified probe edge. Validity, never-worsens, direction mirroring, deadline and budget are covered by `permutation_hc_property_valid_permutation_never_worse`, `permutation_hc_min_max_mirrored`, `permutation_hc_expired_deadline_evaluates_nothing` and `permutation_hc_max_iterations_counts_moves`, and all pass. No further edge class surfaced. A reviewer should still confirm at verify time.

## Known Stubs

None.

## Threat Flags

None. No new network, auth or file surface. T-89-01..T-89-05 mitigations are implemented and tested (tiny-n guards, bounded loops, whole-gene moves, finite-only acceptance, `validate()`).

## Self-Check: PASSED

- FOUND: src/operations/local_search/neighbourhood.rs
- FOUND: src/operations/local_search/permutation_hill_climbing.rs
- FOUND commits: d044642, 0dd0fd8, 04c3385, a3e2e41
