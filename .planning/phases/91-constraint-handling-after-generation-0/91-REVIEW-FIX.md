---
phase: 91-constraint-handling-after-generation-0
fixed_at: 2026-12-21T17:15:25Z
review_path: /Users/luis/PROYECTOS/genetic-algorithms/.planning/phases/91-constraint-handling-after-generation-0/91-REVIEW.md
iteration: 1
findings_in_scope: 10
fixed: 10
skipped: 0
status: all_fixed
---

# Phase 91: Code Review Fix Report

**Fixed at:** 2026-12-21
**Source review:** /Users/luis/PROYECTOS/genetic-algorithms/.planning/phases/91-constraint-handling-after-generation-0/91-REVIEW.md
**Iteration:** 1

**Summary:**
- Findings in scope: 10
- Fixed: 10 (WR-03 has one theoretical limit, see below)
- Skipped: 0

All work and all gates ran in the main checkout on `milestone/v3.2.0`; no worktree was used. Each behavioural finding got a test that failed before the fix. The mutation runs used a scratch copy.

No existing test expectation or pinned number changed. The new rule scoring gives the same values as before, except where the old one tied or was infinite.

## Fixed Issues

### CR-02 and WR-04: finite and strictly ordered feasibility rule fitness

**Files modified:** `src/engines/ga/constraint_handling.rs`, `tests/test_constraints.rs`, `docs/constraints.md`, `CHANGELOG.md`
**Commit:** ee762f4
**Applied fix:** Offsets are kept, so ranks were not needed. Infeasible individuals are visited by ascending violation. Each gets `worst feasible +/- violation`, and each distinct violation moves on by at least one float step. A NaN or infinite violation counts as 1.0 more than the largest finite one, and offsets stop at 1e150 so that the statistics stay finite. A feasible fitness beyond 1.7e308 on the worse side is moved to 1.7e308, because nothing finite would rank below it. This is the only case where a feasible fitness is written.
**Tests:** `rules_order_stays_strict_and_finite_at_any_feasible_fitness`, `rules_place_an_unmeasurable_violation_just_beyond_the_finite_ones`, `rules_keep_the_statistics_finite_for_huge_violations`, `rules_unmeasurable_violation_keeps_selection_and_stats_alive`, `unmeasurable_violation_checkpoint_loads_again`

### WR-01: an infeasible stored best is scored by the rules

**Files modified:** `src/engines/ga/constraint_handling.rs`, `tests/test_constraints.rs`
**Commit:** 593559c
**Applied fix:** The stored best stays in the population while the penalty and the rules are applied, and is taken out afterwards.
**Tests:** `second_run_scores_an_infeasible_best_by_the_rules`, `resume_scores_an_infeasible_best_by_the_rules`

### WR-02: one penalty for chromosomes that evaluate themselves

**Files modified:** `src/engines/ga/constraint_handling.rs`, `tests/engines/lexicase/test_ga_run_lexicase.rs`, `docs/constraints.md`
**Commit:** f20d0b7
**Applied fix:** Without a fitness function and without a batch evaluator, the engine calls `calculate_fitness()` on the loaded population, as it already does for offspring. A built-in chromosome type resumed without `with_fitness_fn` evaluates to 0.0. The guide says so; `with_checkpoint` already requires the function.
**Tests:** `self_evaluating_second_run_penalises_once`, `self_evaluating_resume_penalises_once`

### WR-05: a resume always restarts the Adaptive coefficient

**Files modified:** `src/engines/ga/constraint_handling.rs`, `tests/test_constraints.rs`
**Commit:** 4789bd9
**Applied fix:** The coefficient is set to the initial one on every resume. A plain second run keeps the coefficient reached.
**Tests:** `adaptive_resume_restarts_on_a_used_engine`

### CR-01: Baldwinian local search with the Adaptive penalty (D-12)

**Files modified:** `src/engines/ga/constraint_handling.rs`, `src/engines/ga/memetic.rs`, `src/constraints.rs`, `src/operations/local_search.rs`, `tests/test_constraints.rs`, `docs/constraints.md`, `docs/memetic.md`, `CHANGELOG.md`, `MIGRATION.md`
**Commit:** fb8aa59
**Applied fix:** The stored fitness is the refined raw objective plus the penalty of the individual's own DNA on the current coefficient. The raw objective is recovered by taking the penalty of the refined DNA off its fitness, so there is no extra fitness call. `LocalSearchStats`, including `best_delta`, still describes what the operator achieved.
**Decision:** With the feasibility rules on, the 3.1 behaviour stays. The coefficient never moves there, so nothing is re-priced.
**Consequence of D-12:** The learned fitness can be worse than before the search, when the operator gave up objective value to repair a violation. The final best can also still be infeasible, as with any penalty method. The guide says the first.
**Tests:** `adaptive_prices_the_refined_objective_on_the_own_violation`, `adaptive_never_goes_past_the_attainable_objective`, `adaptive_learning_makes_no_extra_fitness_call`, `step_adaptive_baldwinian_keeps_the_statistics`; `other_strategies_store_the_operator_fitness` and `adaptive_under_the_rules_stores_the_operator_fitness` pin the unchanged combinations

### WR-03: rounding is not progress

**Files modified:** `src/engines/ga/constraint_handling.rs`, `src/engines/ga/mod.rs`, `tests/test_constraints.rs`, `docs/constraints.md`
**Commit:** 6ecde41
**Applied fix:** Under an Adaptive penalty a new best must beat the stored one by more than a bound on the accumulated re-pricing error. The bound grows with the number of re-pricings and the coefficients used. It is 0.0 before the first re-pricing and for feasible individuals, so those comparisons stay exact. The run loops did not change.
**Limit:** D-12 recovers the raw objective by subtraction, whose error is not known later. Baldwinian runs therefore get a fixed allowance of about 1e-12 of the price. An exact tie could still count as progress when the penalty of the refined DNA is thousands of times larger than the individual's own price.
**Tests:** `adaptive_rounding_is_not_progress`, `adaptive_margin_ignores_drift_and_keeps_real_progress`, `baldwinian_rounding_is_not_progress`. A scratch stress run stopped late in 0 of 288 settings (600 generations each) and in 0 of 200 Baldwinian settings.

### IN-01: NaN is never the best under the rules

**Files modified:** `src/engines/ga/constraint_handling.rs`, `tests/test_constraints.rs`
**Commit:** f1345b0
**Applied fix:** With the rules on, a NaN fitness loses to any number, whatever the violations are.
**Tests:** `update_best_under_the_rules_never_prefers_nan`, `rules_never_report_a_nan_best`

### IN-02: coefficient bounds in the guide

**Files modified:** `docs/constraints.md`
**Commit:** 70db0b6
**Applied fix:** The guide now says that adjustments stop at 0.001 and 1e12 and that a starting value outside that range is not pulled in.

### WR-06: every removable part has a failing test

**Files modified:** `tests/test_constraints.rs`, `tests/engines/lexicase/test_ga_run_lexicase.rs`, `src/engines/ga/constraint_handling.rs` (tests only)
**Commit:** 0605b07
**Proof by mutation (scratch copy, `cargo test --features serde`):**

| Removed part | Loop | Failing test |
|--------------|------|--------------|
| `restore_unshared` before an extension | standard | `extension_after_niching_keeps_exact_prices` |
| `restore_unshared` before an extension | lexicase | `lexicase_extension_scores_each_individual_once` |
| Rules after sharing | standard | `rules_hold_with_niching` |
| Rules after sharing | lexicase | `lexicase_feasibility_with_one_crowded_niche` |
| Best judged on un-shared fitness | standard | `adaptive_with_niching_stays_exact` |
| Best judged on un-shared fitness | lexicase | `lexicase_niching_judges_the_best_on_the_unshared_price` |
| Target needs a feasible individual | standard | `rules_infeasible_cannot_reach_the_target` |
| Target needs a feasible individual | lexicase | `lexicase_infeasible_cannot_reach_the_target` |
| New-best decision knows re-pricing | standard | `rules_first_feasible_best_is_progress`, `adaptive_lowering_is_not_progress` |
| New-best decision knows re-pricing | lexicase | `lexicase_first_feasible_best_is_progress`, `lexicase_adaptive_lowering_is_not_progress` |
| Window counter reset at run start | shared | `adaptive_window_starts_anew_in_a_second_run` |

18 more mutations, on the shared re-pricing check and on the fixes above, were also caught. One of them, the 1e150 offset cap, survived at first and got its own test. Dropping `restore_unshared` before lexicase selection was not tested, because the review calls it close to equivalent.

## Verification

Final tree 0605b07, main checkout:

| Gate | Result |
|------|--------|
| `cargo test` | 1920 passed, 0 failed, 7 ignored |
| `cargo test --features serde` | 1993 passed, 0 failed, 7 ignored |
| `cargo test --all-features` | 2078 passed, 0 failed, 7 ignored |
| `cargo test --no-default-features` | first run: 1 failure; rerun: 1899 passed, 0 failed, 7 ignored |
| `cargo clippy --all-targets --all-features` | no warnings |
| `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps` | clean |
| `cargo fmt --check` | clean |
| wasm32 `--lib` check on rustc 1.95 | passes |
| `golden_tests`, `test_f64_fingerprint`, `test_local_search_baseline` | pass |
| Pinned files against 86290c9 | no diff |

The failure was `contract_custom_operator_runs_end_to_end` in `tests/operations/test_local_search.rs:183`. It is an unseeded test without constraints that expects 5 generations, and it fails when the run finds the optimum earlier. The `test_local_search::contract` tests failed in 5 of 600 runs on e5a96ca, before these fixes, and in 7 of 600 on this tree. It was left alone because it is outside this review.

---

_Fixed: 2026-12-21_
_Fixer: Claude (gsd-code-fixer)_
_Iteration: 1_
