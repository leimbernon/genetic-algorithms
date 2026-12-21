---
phase: 91-constraint-handling-after-generation-0
reviewed: 2026-12-21T16:46:02Z
depth: standard
files_reviewed: 10
files_reviewed_list:
  - src/engines/ga/constraint_handling.rs
  - src/engines/ga/mod.rs
  - src/engines/ga/stopping.rs
  - src/constraints.rs
  - tests/test_constraints.rs
  - tests/engines/lexicase/test_ga_run_lexicase.rs
  - docs/constraints.md
  - docs/niching.md
  - CHANGELOG.md
  - MIGRATION.md
findings:
  critical: 2
  warning: 6
  info: 2
  total: 10
  necessity: 0
status: issues_found
---

# Phase 91: Code Review Report

**Reviewed:** 2026-12-21T16:46:02Z
**Depth:** standard, with cross-file tracing of both run loops
**Files Reviewed:** 10
**Status:** issues_found

## Summary

The core of the fix holds: the rules run over the merged population every generation in both loops, `worst_feasible` follows the direction, and the main penalty paths price each individual once. Two interactions are regressions against `b962642` and should be fixed before release: Baldwinian local search with the Adaptive penalty, and a constraint that returns NaN under the feasibility rules, which can now panic.

Findings marked "Reproduced" were observed with a throwaway crate outside the repository, built against this tree. CR-01, CR-02, WR-01, WR-02 and WR-03 were also run against `b962642`.

Checked and found sound:

- `unshared` stays aligned with its chromosomes through merge, extension and early exit. Niching plus `MassExtinction` with a Static penalty gave 0 mispriced individuals over 20 generations.
- No `?` sits between a `std::mem::take` and its restore, so an error cannot empty the population.
- The two loops match, apart from the lexicase parent pricing. The observer hooks keep their order.
- Without constraint functions the new helpers return early, and there is no extra evaluation.
- No public item was added.
- `cargo check --lib` for `wasm32-unknown-unknown` and with `--no-default-features` was run on 1.95.
- 300 repeats of the `test_constraints` binary gave no failure.

The full test suite, clippy and rustdoc were not rerun for this review. The necessity rubric was applied and gave no finding.

## Narrative Findings (AI reviewer)

## Critical Issues

### CR-01: Adaptive re-pricing corrupts fitness learned by Baldwinian local search

**Classification:** BLOCKER
**File:** `src/engines/ga/constraint_handling.rs:172-185` (with `src/engines/ga/memetic.rs:293-295`)
**Issue:** `shifted_fitness` assumes that the stored fitness is `raw + coefficient * violation(own DNA)`. In Baldwinian mode the individual keeps its own DNA but stores the penalised fitness of the refined DNA, which has a different violation. At a window boundary it is therefore charged or refunded `(new - old) * violation(own DNA)`, a penalty it never carried. This breaks D-04.

Lowering the coefficient refunds a penalty that was never paid, so the fitness can fall below any attainable value. Raising it charges the whole violation again at every boundary. Survivor selection, elitism and the stored best then use these numbers.

**Reproduced:** minimise `10 + sphere(x)` with `Adaptive { 5.0, window 2 }` and a Baldwinian operator that clamps genes into the feasible region, for 60 generations. No individual can score below 10.

| Tree | Lowest fitness seen | Final best |
|------|---------------------|------------|
| This tree | down to -0.55 | Usually infeasible, for example fitness 221 with violation 26 and raw objective 295 |
| `b962642` | 10.00 | Feasible, about 10.00, for all 5 seeds |

**Fix:** make the stored fitness consistent with the violation used for re-pricing. For Adaptive, price the learned objective on the individual's own violation when writing it back, so that the shift is exact:

```rust
// Baldwinian write-back when an Adaptive penalty is active
let raw_learned = unpenalise(individual.fitness(), violation(individual.dna()), coefficient);
let own = violation(offspring[idx].dna());
offspring[idx].set_fitness(penalize(raw_learned, own, strategy, age, coefficient, problem_solving));
```

This changes what Baldwinian mode learns under Adaptive. The alternative is to reject the combination in `Ga::build()` with `InvalidConstraintConfiguration` and document it. Add a test with a Baldwinian operator that moves an infeasible individual into the feasible region.

### CR-02: A NaN violation under the feasibility rules gives infinite fitness, which panics selection and makes checkpoints unloadable

**Classification:** BLOCKER
**File:** `src/engines/ga/constraint_handling.rs:53-54` and `156-161`
**Issue:** `rule_violation` maps NaN to `f64::INFINITY`, and `apply_feasibility_rules` writes `base ± infinity` as the fitness. The engine now creates infinite fitness by itself. At `b962642` a NaN violation left the fitness alone. `docs/constraints.md:169` presents NaN as a supported input.

**Reproduced**, with one individual whose constraint returns NaN and the rules on:

- Minimising with `RouletteWheel` or `StochasticUniversalSampling`: the process **panics** at `fitness_proportionate.rs:73` and `:150` (`NonFinite`). The base completes the run.
- Maximising with `RouletteWheel`: the total is negative infinity, so selection returns no parents. Over 50 generations there were 20 fitness evaluations, all from the initial population. The run stalls silently.
- With `serde`: the saved checkpoint contains `null` and cannot be loaded (`invalid type: null, expected f64`). The base loads it.
- The statistics become average infinity and diversity NaN. `should_trigger_extension` compares with `<`, so extension never triggers while that individual survives.

A violation of infinity returned by the user takes the same path. So does a feasible fitness of `f64::MAX`, because `next_up` gives infinity.

**Fix:** keep infinity for comparisons in `update_best`, but write a finite value, just worse than the worst finite violation:

```rust
let worst_finite = violations.iter().copied().filter(|v| v.is_finite()).fold(0.0, f64::max);
let unmeasurable = (worst_finite * 2.0 + 1.0).min(f64::MAX);
// in the write loop
let v = if v.is_finite() { v } else { unmeasurable };
c.set_fitness(value.clamp(f64::MIN, f64::MAX));
```

Add run-level tests with a NaN constraint: roulette in both directions, and a checkpoint round trip.

## Warnings

### WR-01: After a resume or second run, an infeasible stored best reports its raw objective

**Classification:** WARNING
**File:** `src/engines/ga/constraint_handling.rs:392-397`
**Issue:** The stored best is evaluated again and passed through `penalise`, but the feasibility rules are applied only to `population.chromosomes`. With the rules on, an infeasible stored best keeps its raw (or penalised) objective. The same individual in the population has equal violation, so `update_best` never replaces it. The number stays until a strictly lower violation appears. This contradicts the `with_constraint_handling` rustdoc.

**Reproduced:** maximising with every individual infeasible, the best is `-1` after run 1 and `2.0986` after run 2. The same individual in the population still has `-1`. Minimising mirrors this.

**Fix:** after `apply_feasibility_rules()`, score an infeasible stored best the same way:

```rust
if had_best && self.rules_active() {
    let v = self.rule_violation(&self.population.best_chromosome);
    if v > 0.0 {
        // finite form of v, see CR-02
        self.population.best_chromosome.set_fitness(if maximising { -v } else { v });
    }
}
```

### WR-02: A second run still penalises twice when the chromosome evaluates itself

**Classification:** WARNING
**File:** `src/engines/ga/constraint_handling.rs:440-450`, then `:395` and `:401`
**Issue:** `reevaluate_loaded_population` does nothing when the engine has neither a fitness function nor a batch evaluator, but the caller still runs `penalise`. `build()` accepts that setup, and it works for chromosomes whose `calculate_fitness` computes its own value. That is the pattern the `run_lexicase` rustdoc describes. Each further `run()` adds another penalty.

The base has the same defect, but `CHANGELOG.md:25` and `docs/constraints.md:176-183` now promise that it cannot happen.

**Reproduced:** `Static { 10.0 }`, violation 2.0, no `with_fitness_fn`. The best fitness is 25, then 45, then 65 over three runs.

**Fix:** let the helper report whether it evaluated, and skip `penalise` when it did not. Calling `calculate_fitness()` on every individual would also work for self-evaluating types, but it would set built-in chromosomes loaded without a function to 0.0. Otherwise, return a `ConfigurationError` for that case.

### WR-03: Rounding in the re-pricing counts as progress and delays the stagnation stop

**Classification:** WARNING
**File:** `src/engines/ga/constraint_handling.rs:178-179` and `330-335`; `src/engines/ga/mod.rs:2093-2094` and `3037-3038`
**Issue:** The stored best is re-priced as `(raw + old*v) + (new-old)*v`, while new offspring are priced as `raw + new*v`. The two can differ in the last bit. `update_best` uses a strict comparison, so an offspring with the same objective and violation can replace the best, reset the stagnation counter and fire `on_new_best`. `docs/constraints.md:160` says that this does not happen.

**Reproduced:** constant objective 1/3, constant violation 0.7, window 5, stagnation limit 20. Of 100 initial coefficients, 31 stopped late, for example after 36 or 41 generations instead of 20. The base had 0 of 100. None ran forever.

`adaptive_repricing_is_not_progress` misses it because objective 5.0, violation 1.0 and 4 generations do not hit the rounding.

**Fix:** when the strategy is Adaptive, count an improvement only beyond a small relative margin, for example `1e-12 * max(1, |a|, |b|)`, in both loops. Extend the test to several non-dyadic coefficients and more generations.

### WR-04: Infeasible individuals tie when the worst feasible fitness is large

**Classification:** WARNING
**File:** `src/engines/ga/constraint_handling.rs:156-160`
**Issue:** When the violation is below the float spacing at `base`, every infeasible individual gets the same `next_up`/`next_down` value. Rule 3 (lower violation wins) is then lost for selection, elitism and survivors. One feasible individual with a sentinel fitness such as 1e30 is enough. The guide says that infeasible individuals are ordered by violation.

**Reproduced:** violations 1.5, 6 and 24. With a feasible fitness of 1e30 all three get `1.0000000000000002e30`. At 1e17 the first two tie. At `f64::MAX` all three become infinity.

**Fix:** visit the infeasible individuals in ascending violation order. Give each new distinct violation at least one float step beyond the previous one:

```rust
// minimising; mirror with min/next_down when maximising
if v > previous_violation {
    value = (base + v).max(value.next_up());
}
```

### WR-05: A resume on an engine that has already run keeps the old Adaptive coefficient

**Classification:** WARNING
**File:** `src/engines/ga/constraint_handling.rs:383-385`
**Issue:** The coefficient is initialised only when it is `0.0`. If the engine ran before and is then given `with_checkpoint`, the loaded population is priced on the coefficient left by the earlier run. The rustdoc (`src/constraints.rs:82-84`), `docs/constraints.md:185`, `CHANGELOG.md:25` and `MIGRATION.md:903` all say that a resume restarts at `initial_coefficient`.

**Reproduced:** initial 4.0, window 1, first run of 5 generations. The resume prices on 4.0 with a new engine and on 6.442 with the reused one.

**Fix:** `if resumed || self.penalty_coefficient == 0.0 { self.penalty_coefficient = initial_coefficient; }`

### WR-06: Several parts of the fix can be removed without any test failing

**Classification:** WARNING
**File:** `tests/engines/lexicase/test_ga_run_lexicase.rs:433-479`; `tests/test_constraints.rs:1545-1562`
**Issue:** Mutations were applied to a copy of the tree, and the library, `test_constraints` and `test_engines` tests matching the constraint, resume and lexicase filters were run. These mutations survived:

| Mutation | Loop |
|----------|------|
| No `restore_unshared` before an extension strategy | both |
| No feasibility rules after sharing | lexicase |
| Best judged on shared instead of un-shared fitness | lexicase |
| Fitness target ignores feasibility (D-08) | lexicase |
| New-best/stagnation decision ignores re-pricing | both |
| Window counter not reset at run start | shared |

The first one matters most in the standard loop: the next merge would write old values onto reordered chromosomes. No test combines niching with extension. `lexicase_feasibility_with_niching` uses data in which sharing does not invert the order, so it passes without the code it is meant to cover.

Dropping `restore_unshared` before lexicase selection also survives, but that is close to equivalent: selection resets the scalar fitness anyway.

**Fix:** add a niching plus extension test that checks exact Static prices in both loops, lexicase versions of the target and un-shared-best tests, a niching case with 1 feasible and many clustered infeasible individuals, and a second run that starts in the middle of a window.

## Info

### IN-01: Under the rules a feasible individual with NaN fitness becomes the best and cannot be replaced

**Classification:** WARNING (info tier)
**File:** `src/engines/ga/constraint_handling.rs:300-312`
**Issue:** `beats` compares the violation first, so a feasible NaN beats any infeasible best. No feasible fitness then beats NaN. The other helpers in this file ignore NaN. The effect is small, because standard selection rejects NaN fitness in the next generation; it shows only when the run ends in that generation.

**Reproduced:** with 0 generations and individuals ordered infeasible, NaN, finite, the best is NaN under the rules and 0.75 without them.

**Fix:** treat a NaN fitness as losing to any non-NaN candidate when the rules are on. Keep the current comparison without constraint functions (D-09).

### IN-02: The guide states the coefficient bounds too strongly

**Classification:** WARNING (info tier)
**File:** `docs/constraints.md:158`
**Issue:** "The coefficient never goes below 0.001 or above 1e12" is false for an `initial_coefficient` outside that range. The unit tests assert that 0.0, 0.0005 and 1e15 stay as they are. The rustdoc has the correct wording.
**Fix:** say that adjustments stay within 0.001 and 1e12, and that a starting value outside that range is not pulled in.

## Pre-existing notes (outside #297, not counted)

These were found by reading the code, not by a test:

- Roulette and SUS return no parents when the total fitness is zero or negative. Maximising with the rules often makes it negative, so these selections can stall. Consider a line in the guide.
- With `FixedFitness`, an added penalty can move an individual onto the target, and the best update prefers the highest fitness instead of the closest one. The guide's "violations always make the penalised fitness worse" does not hold there.
- `penalize` gives NaN for a coefficient of 0.0 with an infinite violation (`src/constraints.rs:200`).
- In batch mode, the repair operator and extension regrowth call `calculate_fitness()` without a fitness function.
- AOS rewards compare the raw fitness of a child with the penalised fitness of its parent.

---

_Reviewed: 2026-12-21T16:46:02Z_
_Reviewer: Claude (gsd-code-reviewer)_
_Depth: standard_
