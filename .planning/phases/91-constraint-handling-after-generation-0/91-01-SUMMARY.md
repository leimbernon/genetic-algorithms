---
phase: 91-constraint-handling-after-generation-0
plan: 01
subsystem: ga-engine
tags: [constraints, feasibility-rules, penalty, checkpoint-resume, niching, extension, lexicase]

requires:
  - phase: 87-local-search-penalties
    provides: constraints::penalize shared by generation 0, offspring and local search
provides:
  - Feasibility rules applied to the whole merged population every generation, in the standard and lexicase loops, both directions
  - Private constraint_handling submodule with the helpers both loops call (91-02 builds the Adaptive coefficient on it)
  - limit_reached with a feasibility predicate (only a feasible individual can hit the target under the rules)
  - One-penalty guarantee for resumed, reused and replaced populations, niching and extension paths
affects: [91-02, 91-03, 93-ga-rng]

actuals:
  tokens: 24600
  tasks: 3
  commits: 4

tech-stack:
  added: []
  patterns:
    - "Shared per-generation constraint helpers live in src/engines/ga/constraint_handling.rs (impl Ga, pub(crate) methods), called as one-liners from both run loops"
    - "update_best(values) -> bool: best-so-far compares rule violation first, then fitness; the bool drives new-best/stagnation when the stored best is re-priced"

key-files:
  created:
    - src/engines/ga/constraint_handling.rs
  modified:
    - src/engines/ga/mod.rs
    - src/engines/ga/stopping.rs
    - tests/test_constraints.rs
    - tests/engines/lexicase/test_ga_run_lexicase.rs

key-decisions:
  - "With the rules on, infeasible fitness = worst feasible moved away by the violation (capped one ulp beyond the worst feasible); feasible fitness is never written; applying twice gives the same bits"
  - "A loaded or reused population (resumed, or best_chromosome_is_set on entry) is re-evaluated, stored best included, and priced once at generation 1, whatever the strategy; no new flag, Population and Checkpoint untouched"
  - "Constrained niching keeps un-shared fitness aside, re-applies the rules on shared values, and restores the un-shared values before the next merge, lexicase selection or extension"

patterns-established:
  - "Regression proof by building the pre-change tree (git archive of the base commit) in the scratchpad with the new tests copied in"

requirements-completed: [CON-01, CON-02, CON-04]

coverage:
  - id: D1
    description: "Feasibility rules hold over the merged population in every generation of run() and run_lexicase(), minimising and maximising"
    requirement: "CON-01"
    verification:
      - kind: integration
        ref: "tests/test_constraints.rs#feasibility_rules::feasible_outranks_infeasible_every_generation_max / _min"
        status: pass
      - kind: integration
        ref: "tests/engines/lexicase/test_ga_run_lexicase.rs#lexicase_feasibility_every_generation_max / _min"
        status: pass
    human_judgment: false
  - id: D2
    description: "worst_feasible follows the problem direction; a feasible individual replaces an infeasible best; only a feasible individual reaches the target"
    requirement: "CON-02"
    verification:
      - kind: unit
        ref: "src/engines/ga/constraint_handling.rs#tests (11 tests)"
        status: pass
      - kind: integration
        ref: "tests/test_constraints.rs#feasibility_rules::max_worst_feasible_is_the_lowest, rules_infeasible_cannot_reach_the_target"
        status: pass
    human_judgment: false
  - id: D3
    description: "Maximisation regression test fails on 86290c9 and passes now; niching, extension, resume and second-run paths priced once"
    requirement: "CON-04"
    verification:
      - kind: integration
        ref: "tests/test_constraints.rs#resume::*, feasibility_rules::rules_hold_with_niching, extension_scores_new_individuals_once"
        status: pass
    human_judgment: false

duration: 18min
completed: 2026-12-21
status: complete
commits: 4
plan_head_before: b962642e39d7632d1b120ac762dc8ae164731560
plan_head_after: bb0538053e07e6b50267380690f98e2ca23ab8ed
---

# Phase 91 Plan 01: Feasibility rules in every generation Summary

**Deb's feasibility rules now run over the whole merged population in every generation of `Ga::run()` and `Ga::run_lexicase()`, with a direction-correct `worst_feasible`, rule-aware best-so-far and stop check, and a one-penalty guarantee for resumed, reused, niched and extended populations.**

## Performance

- **Duration:** 18 min
- **Started:** 2026-12-21T16:02:00Z
- **Completed:** 2026-12-21T16:19:00Z
- **Tasks:** 3 (Task 1 tracer, Tasks 2-3 auto/tdd)
- **Files modified:** 5 (1 created)

## Accomplishments

- New private submodule `src/engines/ga/constraint_handling.rs`: `violation`, `rule_violation`, `penalise`, `apply_feasibility_rules`, `merge_offspring`, `update_best`, `score_initial_population`, `rescore_after_extension`, `best_is_repriced`, free `restore_unshared`. The old generation-0-only helpers and the unread `adaptive_penalty_counter` field are gone from `mod.rs`.
- `limit_reached(limit, chromosomes, feasible)`: the predicate is asked only when the numeric condition holds; without the rules it is always true.
- Both loops use one-line calls; observer hooks kept place and order (grep comparison against 86290c9 identical).
- Checkpoint resume, a second `run()` and a population assigned to `ga.population` are all handled by one rule: with constraint functions set, a population that has been through a run is evaluated again (engine fitness fn installed, or batch evaluator, cache respected) and priced once.

## Task Commits

1. **Task 1 RED: failing feasibility tests** - `b28ffc0` (test)
2. **Task 1 GREEN: rules over the merged population, shared helpers** - `a84b4fd` (feat)
3. **Task 2: feasibility-aware stop check, new-best and stagnation** - `1dc7048` (feat)
4. **Task 3: niching, extension, resume and reused populations** - `bb05380` (feat)

## RED evidence (before any src edit, commit b28ffc0, base 86290c9 source)

```
feasibility_rules::max_worst_feasible_is_the_lowest
  worst feasible 0.05000000000000001 must exceed best infeasible 3.5500000000000003
feasibility_rules::feasible_outranks_infeasible_every_generation_max
  generation 0: worst feasible 1.25, best infeasible 125.44496363903927
feasibility_rules::feasible_outranks_infeasible_every_generation_min
  generation 0: worst feasible -1.25, best infeasible -126.15827487213002
```

Task 2 and 3 tests were also run against a copy of the 86290c9 tree (git archive in the scratchpad, new test files copied in, separate target dir): all 15 new `test_constraints` tests and 5 new lexicase tests fail there (for example `rules_infeasible_cannot_reach_the_target`: left `FitnessTargetReached`, right `GenerationLimitReached`; `resume_costs_one_evaluation...`: left 0, right 31; lexicase Max: "generation 0: worst feasible 1, best infeasible 8").

## Verification (as observed)

- `cargo test --quiet --test test_constraints feasibility_rules::` 6 passed; `--lib constraint_handling` 11 passed.
- `cargo test --quiet --features serde --test test_constraints` 32 passed (15 stable repeats); `--test test_engines` 591 passed, 5 ignored; lexicase_feasibility 12 passed.
- `cargo test --quiet` (default) and `cargo test --quiet --features serde` full suites: no failure. `golden_tests` 4, `test_f64_fingerprint` 1, `test_local_search_baseline` 1 passed, no pinned file changed.
- `cargo clippy --all-targets` and `--all-features`: clean. `cargo check --no-default-features`: 0 errors, 8 warnings, all in files this plan does not touch. `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps` clean.
- `cargo check --target wasm32-unknown-unknown --lib` passes with the rustup 1.95 toolchain (`RUSTC=$(rustup which --toolchain 1.95 rustc) rustup run 1.95 cargo check ...`). The Homebrew `rustc` first on PATH has no wasm32 std, so the bare command fails with E0463 in this environment.
- Gates: `git diff --name-only 86290c9 -- src tests Cargo.toml` lists exactly the five files; no pub item or dependency added; `src/population.rs`, `src/observe/checkpoint.rs` and the golden/fingerprint/local-search-baseline files have no diff; observer-hook list identical to 86290c9.

## Decisions Made

- Rule fitness for an infeasible individual is `base -/+ violation` with `base` the worst feasible fitness (shifted by `length_penalty * longest DNA` when parsimony is on), capped to `next_down`/`next_up` of the base so a tiny violation cannot tie. NaN total violation maps to infinity.
- Generation used to price a loaded population is 1 (Dynamic would give 0 at generation 0); fresh populations keep generation 0.
- `update_best` returns true also when it stores the first best; `improved` uses it only when `best_is_repriced()` (rules on or Adaptive).

## Deviations from Plan

### Auto-fixed / adjusted

**1. [Plan sequencing] Lexicase loop wired in Task 1, not Task 2**
- The Task 1 replacements (`score_initial_population`, `penalise`, `merge_offspring`, `update_best`) were applied to both loops in one pass, since the blocks are near copies. Task 2's lexicase tests therefore passed on the Task 1 commit; their failing run is the old-tree run above.

**2. [Test design] Feasible share and couples**
- Per-generation tests start with one quarter feasible instead of half, and the lexicase tests use `with_number_of_couples(2)`. With half feasible (or 10 couples) all infeasible individuals can be dropped in generation 0 and the "at least one generation holds both kinds" requirement fails by chance. Lexicase selection always maximises case scores, so for the Min case the feasible (high id) individuals dominate reproduction.

**3. [Test dropped] No lexicase test that checks Static-penalty fitness after extension**
- `factory_lexicase` resets every parent's scalar fitness to the raw mean each generation (pre-existing), so penalty-only lexicase parents are not priced at the callback. The lexicase extension case runs under the rules, which re-apply every generation. This is a pre-existing quirk, not touched here.

**4. [Rule 3 - test refactor] `penalty_direction::builder` split into `base` + `builder`**
- Needed for batch (no fitness fn) and unconstrained first runs in the resume tests. Existing test bodies unchanged.

**5. [Environment] wasm32 check needs the rustup 1.95 toolchain** (see Verification).

No Rule 4 architectural change; no existing test was weakened, ignored or re-pinned.

## Issues Encountered

- serde_json (without `float_roundtrip`) parses floats up to 1 ulp off, so a loaded fitness differs from a recomputed one in the last bit. The resume tests rely on exact equality after re-evaluation, which is also what proves the loaded fitness is no longer trusted.

## Notes for 91-02 and 91-03

- 91-02: `best_is_repriced()` already includes Adaptive, and `update_best`'s bool is wired into new-best/stagnation in both loops (`best_fitness_so_far` takes the current best every generation in that mode). `adaptive_penalty_counter` was removed; add the new field and `adapt_penalty` in `constraint_handling.rs`. The coefficient bootstrap (0.0 -> initial) lives in `score_initial_population`. A re-score on a coefficient change must also touch the stored best, and must not run over niching-shared values (`unshared` is restored before every merge, lexicase selection and extension).
- 91-02: in the lexicase loop parents are reset to raw means by `factory_lexicase` each generation, so penalty-only Adaptive runs there never carry parent penalties across generations (pre-existing).
- 91-03 (docs): constrained niching runs now keep un-shared fitness aside and restore it, so shared values no longer compound across generations in penalty runs either; a checkpoint saved after the niching block holds shared fitness and is re-priced on resume; resume of a constrained run costs population size plus one evaluations; constraint functions now run several times per individual per generation (merge, best update, stop check only on a hit).
- Phase 93 edits the same loops: the new code in them is one-line calls (`score_initial_population`, `penalise`, `restore_unshared`, `merge_offspring`, `update_best`, `rescore_after_extension`) plus the niching block (`unshared` capture, rules re-application, best fed from `unshared`).

## Known Stubs

None.

## Threat Flags

None. T-91-01 (NaN violation) is covered by `nan_violation_counts_as_infeasible_and_ranks_last`; T-91-02 (saved fitness) by the `resume::*` tests in plain, cache, batch, batch+cache and niching modes.

## Self-Check: PASSED

- constraint_handling.rs, the SUMMARY and all four commit hashes (b28ffc0, a84b4fd, 1dc7048, bb05380) verified present.
