---
phase: 91-constraint-handling-after-generation-0
verified: 2026-12-22T09:00:00Z
status: passed
score: 15/15 must-haves verified
covered_files:
  - ".planning/phases/91-constraint-handling-after-generation-0/91-01-PLAN.md"
  - ".planning/phases/91-constraint-handling-after-generation-0/91-01-SUMMARY.md"
  - ".planning/phases/91-constraint-handling-after-generation-0/91-02-PLAN.md"
  - ".planning/phases/91-constraint-handling-after-generation-0/91-02-SUMMARY.md"
  - ".planning/phases/91-constraint-handling-after-generation-0/91-03-PLAN.md"
  - ".planning/phases/91-constraint-handling-after-generation-0/91-03-SUMMARY.md"
  - "docs/constraints.md"
  - "src/constraints.rs"
  - "src/engines/ga/constraint_handling.rs"
  - "src/engines/ga/memetic.rs"
  - "src/engines/ga/mod.rs"
  - "src/engines/ga/stopping.rs"
  - "src/operations/local_search.rs"
  - "tests/engines/lexicase/test_ga_run_lexicase.rs"
  - "tests/test_constraints.rs"
covered_digest: "v4:sha256:dd0fe0c5abd1ce7002a79873322689c7e11ab5e140dc1e34169bcc7080f89ad3"
behavior_unverified: 0
overrides_applied: 0
---

# Phase 91: Constraint Handling After Generation 0 Verification Report

**Phase Goal:** Constrained problems stay constrained for the whole run: feasible individuals outrank infeasible ones in every generation under both minimisation and maximisation, and the Adaptive penalty strategy adapts during the run.
**Verified:** 2026-12-22 (code at 3f07d95)
**Status:** passed
**Re-verification:** No, initial verification

## Goal Achievement

### Observable Truths (ROADMAP success criteria and plan must-haves)

| #  | Truth | Status | Evidence |
| -- | ----- | ------ | -------- |
| 1  | SC1: With `FeasibilityRules`, offspring are processed every generation; a feasible individual outranks every infeasible one in every generation; a run with a feasible region ends with a feasible best; in the standard and the lexicase loop | VERIFIED | `merge_offspring` (constraint_handling.rs:388) calls `apply_feasibility_rules` after `add_chromosomes`; called in both loops (mod.rs diff: `self.merge_offspring(&mut offspring_buf)` in `run` and `run_lexicase`). Behavioural probe on 86290c9 vs HEAD (2 genes, feasible region reachable, 30 generations): old ends with `feasible_in_pop=0/30`, infeasible best, both directions; HEAD ends `30/30`, `best_excess=0`, both directions. Per-generation callback tests `feasible_outranks_infeasible_every_generation_{min,max}` and `lexicase_feasibility_every_generation_{min,max}` pass. Mutation: removing the rules call at merge fails 5 standard tests and 4 lexicase tests |
| 2  | SC2: `worst_feasible` is taken in the problem's direction; a maximisation test that fails on the old code now passes | VERIFIED | `apply_feasibility_rules` lines 139-163: min when maximising, max when minimising, farthest from target for FixedFitness. Probe: old maximisation ends infeasible, HEAD feasible. Mutation `w.min(f)` to `w.max(f)` fails `rules_in_max_put_infeasible_below_the_minimum_feasible`. `max_worst_feasible_is_the_lowest` passes |
| 3  | SC3: With `Adaptive`, the coefficient is updated every `window_size` generations during the run, infeasible best raises and feasible best lowers (D-01, D-02, D-03) | VERIFIED | `adapt_penalty` (constraint_handling.rs:310-385) called once per generation in both loops (mod.rs 1781 and 2725), after elite reinsertion, before niching and best update. Probe C: old Adaptive result equals Static to the bit (never moved); HEAD differs (min fitness -39.45 vs -91, max 139.45 vs 191, coefficient 0.5 x 1.1^20). Mutations: reversed direction fails 8 lib tests; removing the call from the standard loop fails 10 tests; from the lexicase loop fails 2; dropping the unanimous-window rule fails `adaptive_window_raises_lowers_or_keeps` |
| 4  | SC4 / CON-04: Constraint tests cover SC1-3 in both directions and pass | VERIFIED | `cargo test --features serde`: 1993 passed, 0 failed, 7 ignored (37 binaries). `cargo test`: 1920 passed, 0 failed, 7 ignored. Tests use `BOTH` directions in `tests/test_constraints.rs` and `lexicase_*_{min,max}` in the lexicase file; the diff against 86290c9 removes only visibility qualifiers from existing test helpers |
| 5  | D-04: re-pricing covers survivors, elites and the stored best, with no extra fitness call | VERIFIED | `adapt_penalty` shifts every chromosome and `best_chromosome` by `(new-old)*violation` via `penalize`; tests `adaptive_repricing_makes_no_fitness_call`, `adaptive_reprices_elites_and_best` pass and fail under the no-call mutation |
| 6  | D-05: rules over the whole merged population, parents and offspring | VERIFIED | `merge_offspring` runs on the merged `population.chromosomes`; rules overwrite only infeasible fitness, feasible keep raw, and `applying_the_rules_twice_gives_the_same_bits` shows no compounding |
| 7  | D-07: a feasible individual always replaces an infeasible stored best | VERIFIED | `update_best` `beats` compares violation first; `rules_first_feasible_best_is_progress` and the lexicase twin pass and fail under mutation |
| 8  | D-08: with the rules on only a feasible individual can trigger `FitnessTargetReached`; unchanged without the rules | VERIFIED | `stopping::limit_reached` takes a `feasible` predicate evaluated only after the numeric test; both loops pass `|c| self.rule_violation(c) == 0.0`, which is always true when the rules are off. Tests `rules_infeasible_cannot_reach_the_target`, `target_without_rules_still_stops_the_run` pass |
| 9  | D-09: runs without constraint functions are bit-for-bit unchanged | VERIFIED | `git diff 86290c9 HEAD` is empty for `tests/golden`, `test_f64_fingerprint.rs`, `golden_tests.rs`, `test_local_search_baseline.rs`, `Cargo.toml`, `Cargo.lock`, `src/observe`, `src/population.rs`, `src/hall_of_fame`; golden, fingerprint and baseline tests pass. Independent differential probe (`--no-default-features`, seeded, deterministic across two old runs): 9 unconstrained runs (plain, niching, extension plus stagnation, fitness target, both directions, and an Adaptive strategy with no constraint functions) give identical population and best digests on 86290c9 and HEAD. All new helpers return early without constraint functions; `update_best` reduces to the old comparison when the rules are off and no re-pricing happened |
| 10 | D-06 / D-10 / D-11: direction-aware worst feasible; tests in both loops and directions with a maximisation test that fails on old code; CHANGELOG, MIGRATION and docs updated | VERIFIED | See rows 1-4; CHANGELOG `[3.2.0]` "Fixed" entry for #297, MIGRATION section "Constrained runs give different results", docs/constraints.md rewritten. `docs/constraints.md` usage example extracted and built in a scratch crate against HEAD: compiles and runs, `best x = 2.0000029` (feasible optimum) |
| 11 | D-12 (Baldwinian plus Adaptive) | VERIFIED | `learns_raw_objective` / `learn_from` store refined raw objective plus the penalty of the individual's own DNA, with no fitness call; tests `adaptive_prices_the_refined_objective_on_the_own_violation`, `adaptive_never_goes_past_the_attainable_objective`, `adaptive_learning_makes_no_extra_fitness_call` pass; fail under the no-call-in-standard-loop mutation; other strategies and rules-on keep the 3.1 value (`other_strategies_store_the_operator_fitness`, `adaptive_under_the_rules_stores_the_operator_fitness`) |
| 12 | Review fixes: the 10 findings (CR-01, CR-02, WR-01..06, IN-01, IN-02) are resolved with no new gap | VERIFIED | CR-02/WR-04: infeasible values written by ascending violation, each distinct violation at least one float step apart, NaN/inf mapped to `largest finite + 1` (offset capped at 1e150), all finite (`rules_order_stays_strict_and_finite_at_any_feasible_fitness` covers feasible magnitudes 0 to infinity in three directions; the idempotence assert inside it passes). CR-01 see row 11. WR-01: stored best is appended to the population during scoring (lines 547-556, 524-529). WR-02: `calculate_fitness` fallback when no fitness fn or batch evaluator (lines 568-578). WR-05: `resumed ||` reset (line 511). IN-01: `beats` ranks NaN last under the rules. WR-06: mutation proof reproduced independently, see below. IN-02: docs line 159 now states the correct bounds |
| 13 | WR-03 tolerance cannot suppress a genuine improvement and does not touch Static, Dynamic or unconstrained runs | VERIFIED | `price_error` returns 0.0 unless `repricings.0 > 0` (incremented only inside `adapt_penalty`, which returns for non-Adaptive strategies and with the rules on) or `learns_raw_objective()` (Adaptive plus Baldwinian plus rules off). `repricings` is reset to (0,0) at each run start. With margin 0 the comparison is exact (`margin == 0.0 \|\|`). Under Adaptive after a re-pricing, the margin is a few ulps of the price per re-pricing, i.e. below what the stored fitness itself can resolve; feasible individuals get margin 0 outside Baldwinian mode. Residual (documented, see Info below): Baldwinian plus Adaptive allows about 1e-12 of the price |
| 14 | No new public API, no new dependency, no checkpoint format change, observer hooks intact, no TODO or stub | VERIFIED | Added items in `src` are all `pub(crate)` or private (grep of the diff for new `pub` items: none); `Cargo.toml`/`Cargo.lock`, `src/observe`, `src/population.rs` unchanged; the mod.rs diff adds or removes no `notify`/`obs.` line and the hook order is untouched; no TODO/FIXME/XXX/TBD/todo!/unimplemented! in the src diff; no `.now()`/rayon added (wasm rule) |
| 15 | Docs, CHANGELOG and MIGRATION match the final code | VERIFIED | Statements checked against code: window rule and worked example (age counted from 1, boundary at multiples of `window_size`), bounds 0.001 and 1e12, rules precedence over Adaptive, NaN/inf finite scoring, Dynamic priced at scoring generation, resume cost (population plus one evaluations), coefficient restarts on resume and continues on second run, Baldwinian D-12, hall of fame not re-priced, rustdoc of `PenaltyStrategy::Adaptive`. Plan 91-03 commits touch docs only (e0abfa8, b67a8ae) |

**Score:** 15/15 truths verified (0 present, behavior-unverified)

### Required Artifacts

| Artifact | Expected | Status | Details |
| -------- | -------- | ------ | ------- |
| `src/engines/ga/constraint_handling.rs` | shared helpers + unit tests | VERIFIED | 1226 lines, substantive, `pub(crate)` only, wired from both loops |
| `src/engines/ga/mod.rs` | both loops call helpers; old helpers removed | VERIFIED | `score_initial_population`, `penalise`, `merge_offspring`, `adapt_penalty`, `update_best`, `rescore_after_extension`, `restore_unshared` each appear in both loops; the three old helpers are gone |
| `src/engines/ga/stopping.rs` | `limit_reached` with feasibility predicate | VERIFIED | `pub(crate)`; predicate checked only after the numeric test |
| `src/constraints.rs` | corrected Adaptive rustdoc | VERIFIED | doc text only; `penalize` unchanged |
| `tests/test_constraints.rs`, `tests/engines/lexicase/test_ga_run_lexicase.rs` | run-level tests | VERIFIED | modules `feasibility_rules`, `adaptive_penalty`, `resume`, `baldwinian`; `lexicase_feasibility_*`, `lexicase_adaptive_*` |
| `CHANGELOG.md`, `MIGRATION.md`, `docs/constraints.md`, `docs/niching.md`, `docs/memetic.md`, `docs/ARCHITECTURE.md`, `README.md` | user docs | VERIFIED | see truth 15 |

### Key Link Verification

| From | To | Via | Status |
| ---- | -- | --- | ------ |
| mod.rs (both loops) | constraint_handling.rs | `self.merge_offspring(`, `self.adapt_penalty(age)`, `self.update_best(`, `self.score_initial_population(` | WIRED (2 call sites each; 1781 and 2725 for `adapt_penalty`) |
| mod.rs | stopping.rs | `limit_reached(..., |c| self.rule_violation(c) == 0.0)` | WIRED |
| constraint_handling.rs | constraints.rs | `crate::constraints::penalize(` in `penalise`, `shifted_fitness`, `learn_from` | WIRED |
| constraint_handling.rs | batch.rs | `batch::batch_evaluate(` in `reevaluate_loaded_population` | WIRED |

### Data-Flow Trace (Level 4)

The rule fitness written to infeasible individuals flows from real constraint function results (`violation` sums the user's functions over the DNA) into the population fitness read by survivor selection, elitism, `update_best` and the statistics. Probe B shows the end-to-end effect (30/30 feasible, feasible best). The Adaptive coefficient flows into `penalise` for new offspring and into `shifted_fitness` for existing individuals; probe C shows the changed fitness. No static or hollow source found.

### Behavioral Spot-Checks

| Behavior | Command | Result | Status |
| -------- | ------- | ------ | ------ |
| Old code ends infeasible, HEAD feasible (both directions) | scratch crates against `git archive 86290c9` and HEAD, `--no-default-features`, seeded | old `0/30` feasible, HEAD `30/30`, `best_excess=0` | PASS |
| Adaptive adapts (old equals Static, HEAD does not) | same probe | old identical to Static; HEAD fitness moves in both directions | PASS |
| Unconstrained seeded runs bit-identical to 86290c9 | same probe, 9 configurations | all digests equal | PASS |
| Docs usage example compiles | extracted into scratch crate | builds, `best x = 2.0000029` | PASS |
| Mutations caught | scratch copy of the tree, six single-edit mutations | all fail at least one test (see truth 1, 2, 3) | PASS |

### Probe Execution

No phase-declared probe scripts (`scripts/*/tests/probe-*.sh` not referenced by any plan). Step 7c: not applicable.

### Gate Results (run in this verification)

| Gate | Result |
| ---- | ------ |
| `cargo test --features serde` | 1993 passed, 0 failed, 7 ignored |
| `cargo test` | 1920 passed, 0 failed, 7 ignored |
| `cargo test --test golden_tests --test test_f64_fingerprint --test test_local_search_baseline` | pass |
| `cargo clippy --all-targets --all-features` | 0 warnings |
| `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps` | 0 warnings |
| `cargo check --target wasm32-unknown-unknown --lib` on 1.95 (with `RUSTC` override) | passes |
| `git status` after all runs | clean |

The known flaky unseeded contract tests in `tests/operations/test_local_search.rs` did not fail in these runs.

### Requirements Coverage

| Requirement | Source Plan | Description | Status | Evidence |
| ----------- | ----------- | ----------- | ------ | -------- |
| CON-01 | 91-01 | Rules every generation in both loops | SATISFIED | truths 1, 6, 7 |
| CON-02 | 91-01 | `worst_feasible` respects `ProblemSolving` | SATISFIED | truth 2 |
| CON-03 | 91-02 | Adaptive updates every `window_size` generations | SATISFIED | truths 3, 5 |
| CON-04 | 91-01, 91-02 | Tests under both directions | SATISFIED | truth 4 |

No orphaned requirements: REQUIREMENTS.md maps exactly CON-01..04 to Phase 91.

### Prohibitions (judgment tier, ADR-550)

| Prohibition | Verdict | Deterministic evidence |
| ----------- | ------- | ---------------------- |
| No change to unconstrained results, no re-pinned golden or fingerprint | resolved | empty diff on pinned files; differential probe, truth 9 |
| No new public item, dependency or Checkpoint field | resolved | `pub` diff grep empty; Cargo and `src/observe` unchanged |
| No observer hook removed, reordered or bypassed | resolved | no `notify`/`obs.` lines in the mod.rs diff; helper calls sit between unchanged hook sites |
| Feasibility rules not fed to local search | resolved | `ls_penalty_ignores_feasibility_rules` passes unchanged |
| 91-02: no fitness call on re-scoring; Static/Dynamic pricing unchanged | resolved | evaluation-count tests pass and fail under mutation; `penalize` body unchanged; `price_error` is 0 for those strategies |
| 91-03: no source change in the docs plan; no push or issue close | resolved | commits e0abfa8 and b67a8ae touch docs only; no remote activity in the history |

### Anti-Patterns Found

None. No debt markers, stubs, empty implementations or hardcoded empty data in the changed source.

### Info (non-blocking, no action required for the phase)

1. Baldwinian plus Adaptive uses a fixed allowance of about 1e-12 of the price in the new-best comparison (`price_error`, `recovered = 4096`), so an improvement below that relative size is not counted. This is noise-level and is recorded in 91-REVIEW-FIX.md but not in user docs. It never applies to Static, Dynamic, rules-on or unconstrained runs.
2. The `HallOfFame::try_insert` direction bug is deferred by 91-CONTEXT.md with an instruction to file an issue. The repository history cannot show that the issue was filed; confirm it when closing the milestone.
3. The `contract_*` tests in `tests/operations/test_local_search.rs` remain flaky when unseeded (pre-existing, outside this phase).
4. Milestone-level items (not phase 91): `cargo semver-checks` before milestone close, and the Phase 90 CI confirmation on the single milestone PR.

### Human Verification Required

None. Every must-have was checked by code, tests, differential probes or mutation runs in this environment.

### Gaps Summary

No gaps. The goal is achieved in both run loops and both problem directions: the rules hold in every generation, the worst feasible fitness follows the direction, the Adaptive coefficient moves during the run in the Bean and Hadj-Alouane direction, and unconstrained runs are bit-identical to 86290c9. The review fixes hold up against independent mutation testing, and docs, CHANGELOG and MIGRATION match the final code.

---

_Verified: 2026-12-22_
_Verifier: Claude (gsd-verifier)_
