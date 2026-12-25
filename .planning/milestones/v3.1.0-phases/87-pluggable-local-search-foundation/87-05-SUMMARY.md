---
phase: 87-pluggable-local-search-foundation
plan: 05
subsystem: constraints
tags: [constraints, penalty, local-search, maximization, rust]

requires:
  - phase: 87-04
    provides: "local_search_step / refine_offspring with revert and stale-fitness check"
provides:
  - "constraints::penalize: one direction-aware penalty helper (subtract for Maximization, add otherwise) used at every penalty site"
  - "Ga.raw_fitness_fn: the uncached user fitness function, set only when build() installs the cache wrapper"
  - "local_search_step(offspring, generation, age, deadline): the operator receives penalised, uncached fitness; the engine never penalises its result again"
affects: [87-06, 87-07, 88, 89]

actuals:
  tokens: 21000
  tasks: 2
  commits: 2
plan_head_before: 77a32bd61d28c7e142e6c86f1dcd1da9f6e3b7b4
plan_head_after: 86c9dedc5c1171833091a8cb5513e7b368e998bb

tech-stack:
  added: []
  patterns:
    - "One pub(crate) helper for all penalty sites; engine sites differ only in generation and coefficient arguments"
    - "Test probe operator that compares fitness_fn(dna) bit for bit with the stored fitness and fails the run on mismatch"

key-files:
  created: []
  modified:
    - src/constraints.rs
    - src/engines/ga/mod.rs
    - src/engines/ga/memetic.rs
    - src/traits/operators.rs
    - tests/test_constraints.rs
    - tests/engines/lexicase/test_ga_run_lexicase.rs

key-decisions:
  - "FixedFitness penalties stay additive (only Maximization flips), as flagged in the plan"
  - "Adaptive window bookkeeping in apply_penalty_to_chromosomes is untouched (issue #297); only the fitness writes use penalize, with the coefficient captured after the bootstrap and before the window update, as before"
  - "The wrapper is built only when constraint functions exist and the strategy is not None; otherwise the raw function is passed as is"

requirements-completed: [LS-07]

coverage:
  - id: D1
    description: "penalize adds for Minimization and FixedFitness, subtracts for Maximization, ignores zero/negative/NaN violation and None, bootstraps Adaptive from the initial coefficient, and is bit-identical to the old formulas for Minimization"
    requirement: LS-07
    verification:
      - kind: unit
        ref: "src/constraints.rs#penalize_minimization_matches_the_old_formulas_bit_for_bit, penalize_maximization_subtracts, penalize_fixed_fitness_adds, penalize_ignores_zero_negative_and_nan_violation, penalize_none_strategy_leaves_fitness, penalize_adaptive_bootstraps_from_initial_coefficient"
        status: pass
    human_judgment: false
  - id: D2
    description: "A violation lowers fitness in the initial population and in offspring, in both directions"
    requirement: LS-07
    verification:
      - kind: integration
        ref: "tests/test_constraints.rs#direction_initial_population_penalty, direction_offspring_penalty"
        status: pass
    human_judgment: false
  - id: D3
    description: "At local search entry the stored fitness equals the operator's fitness function on the DNA, bit for bit, under Static, Dynamic and Adaptive, both directions, with and without moving operators; the penalty is applied exactly once; infeasible individuals stay worse than feasible ones"
    requirement: LS-07
    verification:
      - kind: integration
        ref: "tests/test_constraints.rs#ls_penalty_operator_sees_penalised_fitness, ls_penalty_is_applied_once, ls_penalty_infeasible_stays_worse"
        status: pass
    human_judgment: false
  - id: D4
    description: "run_lexicase hands the operator the same fitness it stored"
    requirement: LS-07
    verification:
      - kind: integration
        ref: "tests/engines/lexicase/test_ga_run_lexicase.rs#test_lexicase_local_search_sees_penalised_fitness"
        status: pass
    human_judgment: false
  - id: D5
    description: "FeasibilityRules does not influence local search; the operator's function bypasses the fitness cache"
    requirement: LS-07
    verification:
      - kind: integration
        ref: "tests/test_constraints.rs#ls_penalty_ignores_feasibility_rules, ls_raw_fitness_bypasses_cache"
        status: pass
    human_judgment: false

duration: 40min
completed: 2026-12-11
status: complete
---

# Phase 87 Plan 05: Direction-aware Penalties for Local Search Summary

**One `constraints::penalize` helper makes a constraint violation always lower fitness (subtract when maximising), and local search compares candidates with the same penalised, uncached fitness the offspring block stored**

## Accomplishments

- `penalize(fitness, violation, strategy, generation, adaptive_coefficient, problem_solving)` replaces the three hand-written strategy matches (initial population, both offspring blocks). Minimization results are bit-identical to before; Maximization now subtracts (D-02).
- `local_search_step` takes the offspring block's `age`, resolves the raw function (`raw_fitness_fn`, else `fitness_fn`), and when constraint functions plus a strategy exist wraps it in a closure that sums the constraints and calls `penalize` with the same age, coefficient and direction (D-01). Nothing penalises the operator's result afterwards.
- `raw_fitness_fn` is set only inside the cache branch of `build()` and reset by `with_fitness_fn`, so a function assigned to the public field after `build()` is still honoured when there is no cache.
- Docs: `PenaltyStrategy`, module and helper docs state the direction rule; `with_penalty_strategy`, `with_constraint_handling` and the `ChromosomeLocalSearch` contract cover penalised/uncached `fitness_fn` and the `FeasibilityRules` exclusion (D-03).

## Task Commits

1. **Task 1 (tracer): direction-aware penalties shared with local search** - `f8b6c26` (fix)
2. **Task 2: lexicase loop, cache, feasibility rules, docs** - `86c9ded` (test)

**Plan metadata:** not committed. `.planning/` is gitignored; recorded as skipped_gitignored.

## Verification Results

- `cargo test --lib constraints::tests`: 6 passed. `--test test_constraints direction_`: 2 passed; `ls_penalty_`: 3 passed; whole file: 15 passed.
- `cargo test --test test_engines lexicase_local_search`: 1 passed; whole `test_engines`: 536 passed, 4 ignored.
- `cargo test --lib`: 33 passed. `test_local_search_baseline`: passed, EXPECTED table untouched, no fingerprint changed.
- `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps`: clean. `cargo test --doc constraints`: 6 passed. `golden_tests`: 4 passed.
- `cargo clippy --all-targets --all-features`: no warning in any file this plan touches. `rustfmt --check` on the touched files: clean. wasm32 `cargo check --lib`: passes.
- Acceptance: `grep -c apply_dynamic_penalty src/engines/ga/mod.rs` = 0; `constraints::penalize` appears at the population function and both offspring blocks (plus memetic.rs); `grep -c "added to the raw fitness" src/constraints.rs` = 0; public helper bodies and doctests unchanged.
- Age/generation probe: passing `i` instead of `age` to `local_search_step` made `ls_penalty_operator_sees_penalised_fitness` fail (Dynamic, Minimization: "fitness_fn gave 216.536..., stored fitness is 243.271..."); reverted, file identical to the pre-probe copy.

## Deviations from Plan

None. Notes:
- The two Task 2 tests that live in `tests/test_constraints.rs` were written together with Task 1's, then withheld from the Task 1 commit so each commit holds only its own task.
- `cargo test --features serde` showed one failure, `engines::test_f32_engines::f32_converge_eda` (the user's uncommitted Phase 86 EDA f32 test). It passes when run alone with and without `--features serde`, so it is a flaky convergence test, not related to constraints. Not touched.

## Known Stubs

None.

## Issues Encountered

None blocking. Known, out of scope (as flagged in the plan): `fitness_calculation` picks the first `best_chromosome` before penalties reach the initial population, so an infeasible individual can hold that spot with raw fitness; tests therefore assert on `population.chromosomes`. Worth reporting next to #297 (adaptive penalties never adapt).

## Next Plan Readiness

Plan 06 changes hill climbing and re-captures `tests/test_local_search_baseline.rs`; the baseline still holds the Plan 01 values and passes. `local_search_step` now has the signature `(offspring, generation, age, deadline)`.

## Self-Check: PASSED

Commits `f8b6c26` and `86c9ded` exist on `milestone/v3.1.0`; all listed files exist.
