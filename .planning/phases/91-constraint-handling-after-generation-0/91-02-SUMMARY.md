---
phase: 91-constraint-handling-after-generation-0
plan: 02
subsystem: ga-engine
tags: [constraints, adaptive-penalty, bean-hadj-alouane, lexicase, rustdoc]

requires:
  - phase: 91-01
    provides: constraint_handling submodule, single scoring of every population, update_best bool wired into new-best/stagnation
provides:
  - PenaltyStrategy::Adaptive adapts during the run in run() and run_lexicase() (unanimous-window rule, D-01 to D-04)
  - adapt_penalty(age) helper with a private window counter field; re-pricing by coefficient difference, no fitness call
  - Lexicase parents priced again right after selection, for every penalty strategy
  - Corrected rustdoc of PenaltyStrategy (Adaptive, Dynamic) and of the constraints module
affects: [91-03, 93-ga-rng]

actuals:
  tokens: 9300
  tasks: 3
  commits: 4

tech-stack:
  added: []
  patterns:
    - "Re-pricing without raw fitness: add (new - old) * violation through constraints::penalize with a Static strategy, so the penalty direction logic exists once"
    - "Run-level price check: implied coefficient = distance between fitness and raw objective divided by violation, compared in every callback"

key-files:
  created: []
  modified:
    - src/engines/ga/constraint_handling.rs
    - src/engines/ga/mod.rs
    - src/constraints.rs
    - tests/test_constraints.rs
    - tests/engines/lexicase/test_ga_run_lexicase.rs

key-decisions:
  - "Coefficient step 1.1 with floor 0.001 and ceiling 1e12; raising never lowers a coefficient (also one that starts above the ceiling), lowering never raises one (also one below the floor)"
  - "A generation counts as feasible when any individual sharing the best fitness has a violation of 0.0 or less; the window changes the coefficient only on a unanimous window, the counter resets at every boundary and at the start of every run"
  - "Re-pricing skips an individual whose violation is infinite and keeps the fitness when the result would be NaN"
  - "Adaptive yields to the feasibility rules: with the rules on, adapt_penalty does nothing"

patterns-established:
  - "Tests that need the callback of the last generation skip the extra call the engine makes after the loop (index equals max_generations)"

requirements-completed: [CON-03, CON-04]

coverage:
  - id: D1
    description: "Infeasible best raises, feasible best lowers, mixed window keeps; coefficient is the same for every individual and the stored best at every generation, both directions"
    requirement: "CON-03"
    verification:
      - kind: integration
        ref: "tests/test_constraints.rs#adaptive_penalty::adaptive_infeasible_best_raises_the_coefficient / adaptive_feasible_best_lowers_the_coefficient"
        status: pass
      - kind: unit
        ref: "src/engines/ga/constraint_handling.rs#tests adaptive_window_raises_lowers_or_keeps, adaptive_best_follows_the_direction, adaptive_tie_counts_as_feasible_in_either_order"
        status: pass
    human_judgment: false
  - id: D2
    description: "Re-pricing: elites and best, no fitness call, not progress, niching, resume, second run"
    requirement: "CON-04"
    verification:
      - kind: integration
        ref: "tests/test_constraints.rs#adaptive_penalty::adaptive_reprices_elites_and_best, adaptive_repricing_makes_no_fitness_call, adaptive_repricing_is_not_progress, adaptive_with_niching_stays_exact, adaptive_second_run_is_exact, adaptive_resume_follows_the_windows"
        status: pass
    human_judgment: false
  - id: D3
    description: "Lexicase loop: windows, resume, and a Static penalty on each individual exactly once under extension"
    requirement: "CON-03"
    verification:
      - kind: integration
        ref: "tests/engines/lexicase/test_ga_run_lexicase.rs#lexicase_adaptive_penalty::lexicase_adaptive_coefficient_follows_windows, lexicase_adaptive_resume, lexicase_extension_scores_each_individual_once"
        status: pass
    human_judgment: false
  - id: D4
    description: "Unconstrained seeded runs of both loops are bit-identical to 86290c9 (D-09)"
    requirement: "CON-04"
    verification:
      - kind: other
        ref: "differential harness outside the repository, 28 cases, RAYON_NUM_THREADS=1 (table below)"
        status: pass
    human_judgment: false

duration: 12min
completed: 2026-12-21
status: complete
commits: 4
plan_head_before: afa58313c48c7ce096706b7320c073ae78284dc3
plan_head_after: b09a94f219db949364dad219133b3ae26a6840e4
---

# Phase 91 Plan 02: Adaptive penalty adapts during the run Summary

**`PenaltyStrategy::Adaptive` now follows Bean & Hadj-Alouane during the run in both loops: an infeasible best raises the coefficient, a feasible best lowers it, a mixed window leaves it, and every individual plus the stored best is re-priced on the new coefficient without calling the fitness function.**

## Performance

- **Duration:** about 12 min
- **Tasks:** 3 (Task 1 tracer, Tasks 2-3 auto)
- **Files modified:** 5 (none created)

## Accomplishments

- `Ga::adapt_penalty(age)` in `constraint_handling.rs`, called once per generation right after elite reinsertion and before the AGA update, niching and best update, in both loops. It picks the generation's best in the problem's direction (D-03), records feasibility every generation (D-02), and at a window boundary changes the coefficient only on a unanimous window (D-01). It does nothing for non-Adaptive strategies, without constraint functions, with the feasibility rules on, or with `window_size` 0.
- Re-pricing (D-04): `shifted_fitness` adds `(new - old) * violation` in the penalty direction through `constraints::penalize` with a Static strategy, for the population and `best_chromosome`. No fitness call. A re-priced best is not a new best: `update_best` only replaces on a strict improvement, so the stagnation counter keeps counting.
- Private field `adaptive_penalty_counter: isize` (reset at every boundary and in `score_initial_population`), private constants for 1.1, 0.001 and 1e12.
- Lexicase loop: right after `factory_lexicase`, every individual with non-empty `fitness_values()` is priced again with `self.penalise(.., age)`, because the selection resets the scalar fitness to the raw case mean. Applies to every penalty strategy.
- Rustdoc: `Adaptive` (window rule, bounds, re-pricing, resume, second run), `Dynamic` (penalty of the scoring generation), module doc and table (repair is `Ga::with_repair_operator`, rules apply to the whole population every generation), `with_constraint_fns` (called several times per individual per generation).

## Task Commits

1. **Task 1 RED:** `bbb623a` (test) failing run-level test
2. **Task 1 GREEN:** `d727d0b` (feat) helper, field, wiring, lexicase parent pricing, unit tests
3. **Task 2:** `c2ebcb9` (test) run-level tests for elites, no fitness call, no progress, niching, resume, second run, lexicase
4. **Task 3:** `b09a94f` (docs) rustdoc

## RED evidence (commit bbb623a, source of 91-01)

```
adaptive_penalty::adaptive_infeasible_best_raises_the_coefficient
  assertion `left == right` failed: Minimization
  left: Some("generation 3: priced on 3.9999999999999964, expected 4.4")
```

The coefficient stays at 4.0 on the tree before this plan, as predicted.

## Mutation evidence (temporary edits, restored before the verify commands)

- Skipping the re-pricing of `best_chromosome` in `adapt_penalty` makes `adaptive_reprices_elites_and_best` fail: `generation 3: priced on 4.400000000000002, expected 4.840000000000001`.
- Skipping the re-evaluation in `score_initial_population` makes `adaptive_resume_follows_the_windows` fail: `generation 5: priced on 10.442040000000002, expected 4`.
- Removing the lexicase parent pricing makes `lexicase_adaptive_coefficient_follows_windows` (`generation 0: priced on 0, expected 4`) and `lexicase_extension_scores_each_individual_once` (`generation 0: priced on 0, expected 2.5`) fail. This is the test 91-01 had to drop, now added back.
- The same re-evaluation mutation does NOT fail `lexicase_adaptive_resume`: in the lexicase loop the first generation's selection and best update replace a stale stored best before the first callback. The standard-loop resume test carries that guarantee.

## Verification (as observed)

- `cargo test --quiet --test test_constraints adaptive_penalty::` 7 passed (8 with serde, 5 repeats stable); `--features serde ... adaptive_resume` 1 passed; `--features serde --test test_engines lexicase_adaptive_resume` 1 passed; `--test test_engines lexicase_adaptive` 2 passed (3 with serde).
- `cargo test --quiet --lib constraint_handling` 21 passed (10 new unit tests); `--lib constraints` 6 passed unchanged.
- `cargo test --quiet` and `cargo test --quiet --features serde`: exit 0, no failure or panic in either log. `golden_tests` 4 passed.
- `cargo check --no-default-features`: 0 errors (warnings in untouched files, as in 91-01). `RUSTC=$(rustup which --toolchain 1.95 rustc) rustup run 1.95 cargo check --target wasm32-unknown-unknown --lib`: exit 0 (the bare command fails with E0463 in this environment, as noted in 91-01).
- `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps` exit 0. `cargo clippy --all-targets` and `--all-targets --all-features`: exit 0, no `warning`/`error` line. `cargo fmt --check` clean.
- Gates: `git diff --quiet 86290c9 -- src/observe/checkpoint.rs src/population.rs` and `-- tests/golden tests/golden_tests.rs tests/test_f64_fingerprint.rs tests/test_local_search_baseline.rs` both exit 0; the `obs.on_*` list of `mod.rs` is identical to 86290c9; no public item and no dependency added; `grep -c 'increased if the best individual has been feasible'` 0, `grep -c 'whole window'` 1, `grep -c RepairOperator src/constraints.rs` 0.

## Differential check against 86290c9 (D-09)

Harness outside the repository (deleted after use, not committed): one binary built twice, against a copy of the 86290c9 `src` (verified file by file with `git show`) and against this tree, `RAYON_NUM_THREADS=1`, seeded. Each case folds the fitness bits and gene values of every individual and of the stored best of every generation, plus the new-best and stagnation notifications of every generation, into a hash.

Determinism control: each binary was run twice and the two outputs were byte-identical (old/old and new/new). Old output equals new output for all 28 cases.

| Case | 86290c9 | this tree | |
|------|---------|-----------|---|
| plain/Minimization | `c28276f774266a0f` | `c28276f774266a0f` | equal |
| elitism2/Minimization | `9ff0a19cb5e03eb4` | `9ff0a19cb5e03eb4` | equal |
| niching/Minimization | `c1ec1b774ac749c9` | `c1ec1b774ac749c9` | equal |
| aga/Minimization | `ba592082fbaf4ab7` | `ba592082fbaf4ab7` | equal |
| ext_noop/Minimization | `c28276f774266a0f` | `c28276f774266a0f` | equal |
| ext_extinction/Minimization | `bbf1e415d0bc2fef` | `bbf1e415d0bc2fef` | equal |
| ext_genesis/Minimization | `d87c873883324205` | `d87c873883324205` | equal |
| ext_degeneration/Minimization | `b9a0ea37953622ff` | `b9a0ea37953622ff` | equal |
| ext_dedup/Minimization | `3d210f3ecf936c2d` | `3d210f3ecf936c2d` | equal |
| length_penalty/Minimization | `7d9e02e8da9fdc2b` | `7d9e02e8da9fdc2b` | equal |
| adaptive_strategy_no_constraints/Minimization | `c28276f774266a0f` | `c28276f774266a0f` | equal |
| lexicase/Minimization | `6d5556d5de5ea0e3` | `6d5556d5de5ea0e3` | equal |
| lexicase_niching/Minimization | `3c401dbc8f8a18d9` | `3c401dbc8f8a18d9` | equal |
| lexicase_genesis/Minimization | `6f5ef127550e84fc` | `6f5ef127550e84fc` | equal |
| plain/Maximization | `ca7e714883398b4a` | `ca7e714883398b4a` | equal |
| elitism2/Maximization | `cc6545d4377d50c4` | `cc6545d4377d50c4` | equal |
| niching/Maximization | `1a5e53238bb1064e` | `1a5e53238bb1064e` | equal |
| aga/Maximization | `0602cd11ea381d56` | `0602cd11ea381d56` | equal |
| ext_noop/Maximization | `ca7e714883398b4a` | `ca7e714883398b4a` | equal |
| ext_extinction/Maximization | `ca9eb946bdc3d081` | `ca9eb946bdc3d081` | equal |
| ext_genesis/Maximization | `decdad0fdfc834a4` | `decdad0fdfc834a4` | equal |
| ext_degeneration/Maximization | `14b629c7c9be007e` | `14b629c7c9be007e` | equal |
| ext_dedup/Maximization | `e2ce8b2df5e76d46` | `e2ce8b2df5e76d46` | equal |
| length_penalty/Maximization | `ca7e714883398b4a` | `ca7e714883398b4a` | equal |
| adaptive_strategy_no_constraints/Maximization | `ca7e714883398b4a` | `ca7e714883398b4a` | equal |
| lexicase/Maximization | `427a9cd359486abf` | `427a9cd359486abf` | equal |
| lexicase_niching/Maximization | `ce72a653c41de99f` | `ce72a653c41de99f` | equal |
| lexicase_genesis/Maximization | `427a9cd359486abf` | `427a9cd359486abf` | equal |

Some rows share a hash because the feature changes nothing in that case (`ext_noop` and `adaptive_strategy_no_constraints` equal `plain`; `length_penalty` on fixed-length DNA when maximising; `lexicase_genesis` when maximising). The other cases are all distinct, so the comparison is not vacuous.

## Decisions Made

- Coefficient bounds: raising is `old * 1.1` limited to 0.001..1e12 and never below `old`; lowering is `old / 1.1` not below 0.001 and never above `old`. An initial 0.0 with an infeasible best gives 0.001, with a feasible best stays 0.0.
- Re-pricing skips an individual whose violation is infinite (its price was already infinite) and keeps the fitness when the sum is NaN, so no NaN fitness can appear (T-91-05). A NaN violation is infeasible for the window and unchanged by `penalize`.
- The best of the generation is found from fitness alone (cheap); the constraint functions run only for individuals that tie the best fitness.

## Deviations from Plan

**1. [Test design] Constant objective is 5.0, not 0.0, in `adaptive_feasible_best_lowers_the_coefficient`**
- When minimising, a fitness within 1e-9 of 0.0 stops the run (`limit_reached`), so a zero objective ends the run at generation 1. It also uses one couple per generation, so the infeasible individuals survive long enough to be observed. Same for `adaptive_repricing_is_not_progress` (constant 5.0).

**2. [Test design] The callback after the loop is skipped**
- The engine calls the callback once more after the last generation with the generation limit as index, and a second `run()` hands the stale `termination_cause` of the first run to its callbacks. The shared helpers skip the call whose index equals the configured generation count instead of testing the cause. The stale cause on a second run is pre-existing behaviour and untouched.

**3. [Rule 2 - robustness] Infinite violations are skipped in re-pricing**
- The plan said "keep the current fitness when the result is NaN". An infinite violation with a lowered coefficient on a finite fitness would give minus infinity, which is not NaN, so those individuals are skipped as well. The NaN guard stays.

**4. [Test helper] `resume::save` is now `pub(super)`** so the adaptive resume test can reuse it. No test body changed.

**5. [Added test] `lexicase_extension_scores_each_individual_once`** is the test 91-01 dropped; it runs Static 2.5 under MassGenesis and MassDegeneration in both directions in the lexicase loop and fails without the parent pricing.

**6. [Weaker than planned] `lexicase_adaptive_resume` is insensitive to the re-evaluation mutation** (see Mutation evidence); the standard-loop resume test covers it.

No Rule 4 architectural change. No existing test was weakened, ignored or re-pinned; no golden or fingerprint file changed; `src/observe/checkpoint.rs` and `src/population.rs` untouched.

## Issues Encountered

- The first version of the run-level helper compared the extra final callback against the next window and passed by accident in the 7-generation test (coefficient 4.84 on generations 6 and 7). It surfaced when the same helper was used with 6 generations; fixed by skipping that call.

## Notes for 91-03 (docs and CHANGELOG)

- Adaptive: reversed direction (infeasible best raises, feasible best lowers), unanimous window, multiplier 1.1, bounds 0.001 and 1e12, window of 0 never adjusts, coefficient not saved in checkpoints (a resumed run restarts at the initial coefficient with a new window; a second `run()` continues on the coefficient reached), re-pricing makes the reported best fitness move at a window boundary, hall of fame entries keep the fitness they had when inserted (deferred issue), the rules take precedence over Adaptive.
- Lexicase: parents are now priced again every generation for every penalty strategy (before, a Static or Dynamic penalty was lost on parents after selection). This is a behaviour change for seeded constrained lexicase runs: mention it in the CHANGELOG `[3.2.0]` fixed entry. Under Dynamic, lexicase parents carry the penalty of the current generation.
- Dynamic penalty weakness stays: generation 0 gives a factor of 0, so initial infeasible individuals carry no penalty in the standard loop. Documented and reported, not changed (outside CON-01 to CON-04). Loaded populations are priced as in generation 1.
- Constraint functions run several times per individual per generation (merge, parent pricing in lexicase, best update, stop check only on a hit, plus the tie check in `adapt_penalty` for individuals sharing the best fitness).
- Phase 93 edits the same loops: this plan added `self.adapt_penalty(age);` after the elite reinsertion block in both loops and one block in the lexicase loop after `factory_lexicase`.

## Known Stubs

None.

## Threat Flags

None. T-91-04 (coefficient growth) is covered by `adaptive_coefficient_stops_at_the_ceiling`; T-91-05 (NaN or infinite violation) by `adaptive_infinite_violation_never_gives_nan`; T-91-06 (`window_size` 0) by `adaptive_window_of_zero_never_adjusts`.

## Self-Check: PASSED

- SUMMARY, `constraint_handling.rs`, both test files and the four commits (bbb623a, d727d0b, c2ebcb9, b09a94f) verified present.
