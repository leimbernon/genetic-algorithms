---
phase: 95-operator-compatibility-checks-for-island-and-nsga-ii
plan: 01
subsystem: validation
tags: [operator-compat, island, nsga2, linear-chromosome, permutation]

requires:
  - phase: 48-operator-compat
    provides: "OperatorCompat trait and operator_compat_check, used by Ga::build()"
provides:
  - "LinearChromosome::check_operators, a public default method that accepts everything"
  - "UniqueChromosome and MultiUniqueChromosome overrides that call operator_compat_check"
  - "IslandGa, Nsga2Ga and IslandNsga2Ga reject an invalid crossover or mutation from build(), validate() and run()"
  - "PermutationMoChromosome test fixture (two-objective permutation type that opts in)"
affects: [95-02, 97, 99, 100, 101, 103]

actuals:
  tokens: 7800
  tasks: 3
  commits: 6

plan_head_before: 4ddae1f9a2ad68f03934c176d1214d2959f5308f
commits: 6
plan_head_after: 9abffb9f04bb786f19637d8820402fd838ea3f23

tech-stack:
  added: []
  patterns:
    - "Engines reach the shared operator check through a LinearChromosome default method, with no OperatorCompat bound"
    - "Check placed last in validate(), so older errors keep their precedence"

key-files:
  created: []
  modified:
    - src/traits/linear_chromosome.rs
    - src/types/chromosomes/unique.rs
    - src/types/chromosomes/multi_unique.rs
    - src/validators/generic_validator.rs
    - src/engines/island/mod.rs
    - src/engines/island/nsga2.rs
    - src/engines/nsga2/mod.rs
    - tests/engines/island/test_island.rs
    - tests/engines/island/test_island_nsga2.rs
    - tests/engines/nsga2/test_nsga2.rs
    - tests/traits/test_operator_compat.rs
    - tests/structures.rs

key-decisions:
  - "check_operators is an associated function with no self, taking &GaConfiguration; the default returns Ok(()) (D-03, one-way, user-approved)"
  - "IslandGa checks ga_configs in a loop of its own after the migration_count loop and appends ' (config index N)' to ConfigurationError only (D-06, D-07)"
  - "Nsga2Ga and IslandNsga2Ga return U::check_operators(&self.ga_config) as the last statement of validate(), with no index (D-05, D-07)"

patterns-established:
  - "A custom permutation type opts in to the engine check by overriding check_operators with operator_compat_check::<Self> (shown by PermutationMoChromosome)"

requirements-completed: [OPC-01, OPC-02]

coverage:
  - id: D1
    description: "IslandGa rejects an invalid crossover or mutation from build(), validate() and run(), checks every ga_configs entry and names the config index"
    requirement: "OPC-01"
    verification:
      - kind: unit
        ref: "tests/engines/island/test_island.rs#operator_compat_rejects_the_default_crossover_at_build"
        status: pass
      - kind: unit
        ref: "tests/engines/island/test_island.rs#operator_compat_checks_entries_beyond_num_islands"
        status: pass
      - kind: unit
        ref: "tests/engines/island/test_island.rs#operator_compat_gives_the_same_error_from_build_validate_and_run"
        status: pass
    human_judgment: false
  - id: D2
    description: "Nsga2Ga and IslandNsga2Ga reject an invalid crossover or mutation with the text of Ga, and keep their older errors"
    requirement: "OPC-01"
    verification:
      - kind: unit
        ref: "tests/engines/nsga2/test_nsga2.rs#operator_compat_rejects_the_default_crossover_at_build"
        status: pass
      - kind: unit
        ref: "tests/engines/island/test_island_nsga2.rs#operator_compat_rejects_the_default_crossover_at_build"
        status: pass
      - kind: unit
        ref: "tests/engines/nsga2/test_nsga2.rs#operator_compat_keeps_the_older_error_when_both_are_invalid"
        status: pass
    human_judgment: false
  - id: D3
    description: "Each engine test was seen failing before its engine changed (D-02)"
    requirement: "OPC-02"
    verification:
      - kind: other
        ref: "git log: test(95-01) commits f595853, 46e2b92, 5c7cbf6 precede the feat(95-01) commits; failing output quoted in this SUMMARY"
        status: pass
    human_judgment: false
  - id: D4
    description: "Custom chromosomes without OperatorCompat still build on the three engines; the D-04 limit is recorded by a test"
    requirement: "OPC-01"
    verification:
      - kind: unit
        ref: "tests/traits/test_operator_compat.rs#check_operators_custom_chromosome_without_operator_compat_builds_on_the_three_engines"
        status: pass
      - kind: unit
        ref: "tests/traits/test_operator_compat.rs#check_operators_does_not_see_a_type_with_only_operator_compat"
        status: pass
    human_judgment: false
  - id: D5
    description: "A run with Order and Swap completes on the three engines and leaves every checked individual a full permutation"
    requirement: "OPC-02"
    verification:
      - kind: unit
        ref: "tests/engines/island/test_island.rs#operator_compat_run_with_valid_operators_keeps_permutations"
        status: pass
      - kind: unit
        ref: "tests/engines/nsga2/test_nsga2.rs#operator_compat_run_with_valid_operators_keeps_permutations"
        status: pass
      - kind: unit
        ref: "tests/engines/island/test_island_nsga2.rs#operator_compat_run_with_valid_operators_keeps_permutations"
        status: pass
    human_judgment: false

duration: 12min
completed: 2026-12-24
status: complete
---

# Phase 95 Plan 01: Operator compatibility on the Island and NSGA-II engines Summary

**`IslandGa`, `Nsga2Ga` and `IslandNsga2Ga` now return the `Ga` `ConfigurationError` for an invalid crossover or mutation, through a new default method `LinearChromosome::check_operators` that the permutation chromosomes route to `operator_compat_check`.**

## Performance

- **Duration:** 12 min
- **Started:** 2026-12-24T16:55:05Z
- **Completed:** 2026-12-24T17:07:18Z
- **Tasks:** 3
- **Files modified:** 12 (7 source, 5 test)

## Accomplishments

- One new public method, `LinearChromosome::check_operators(&GaConfiguration) -> Result<(), GaError>`, accepts everything by default. `UniqueChromosome` and `MultiUniqueChromosome` override it with `operator_compat_check::<Self>`, so there is still a single check and a single message.
- `IslandGa::validate()` checks every `ga_configs` entry (also beyond `num_islands`) in a loop after the `migration_count` loop and appends ` (config index N)`. `Nsga2Ga::validate()` and `IslandNsga2Ga::validate()` return the check as their last statement. `build()`, `validate()` and `run()` return equal errors, also when `build()` is skipped.
- No `OperatorCompat` bound was added to any engine and nothing under `src/engines/ga` changed. A custom chromosome with no `OperatorCompat` impl builds on all three engines.
- `PermutationMoChromosome` in tests/structures.rs gives the NSGA-II engines a permutation type that can finish a run, so the valid `Order` + `Swap` guards run for real.

## RED evidence (D-02)

Each rejection test was run and seen failing before its engine changed. The `test(95-01)` commits precede the `feat(95-01)` commits.

**IslandGa** (commit f595853, `cargo test --test test_engines test_island::operator_compat`):

```
test engines::island::test_island::operator_compat_rejects_the_default_crossover_at_build ... FAILED
assertion `left == right` failed
  left: None
 right: Some(ConfigurationError("Crossover::Uniform is not valid for this chromosome type. Valid crossovers: [Pmx, Order, Cycle, EdgeRecombination, Clone, Rejuvenate] (config index 0)"))
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 612 filtered out
```

**Nsga2Ga and IslandNsga2Ga** (commit 46e2b92, `cargo test --test test_engines nsga2::operator_compat`, run once per engine file):

```
test engines::nsga2::test_nsga2::operator_compat_rejects_the_default_crossover_at_build ... FAILED
  left: None
 right: Some(ConfigurationError("Crossover::Uniform is not valid for this chromosome type. Valid crossovers: [Pmx, Order, Cycle, EdgeRecombination, Clone, Rejuvenate]"))
test engines::nsga2::test_nsga2::operator_compat_rejects_an_invalid_mutation_at_build ... FAILED
  left: None
 right: Some(ConfigurationError("Mutation::Insertion is not valid for this chromosome type. Valid mutations: [Swap, Inversion, Scramble, PermutationInsert]"))
test engines::nsga2::test_nsga2::operator_compat_gives_the_same_error_from_build_validate_and_run ... FAILED
test result: FAILED. 2 passed; 3 failed; 0 ignored; 0 measured; 613 filtered out

test engines::island::test_island_nsga2::operator_compat_rejects_the_default_crossover_at_build ... FAILED
  left: None
 right: Some(ConfigurationError("Crossover::Uniform is not valid for this chromosome type. Valid crossovers: [Pmx, Order, Cycle, EdgeRecombination, Clone, Rejuvenate]"))
test engines::island::test_island_nsga2::operator_compat_rejects_an_invalid_mutation_at_build ... FAILED
test engines::island::test_island_nsga2::operator_compat_gives_the_same_error_from_build_validate_and_run ... FAILED
test result: FAILED. 2 passed; 3 failed; 0 ignored; 0 measured; 618 filtered out
```

The 2 tests that passed on each engine were the planned guards (older `InvalidNsga2Configuration` precedence, and the valid `Order` + `Swap` permutation run).

**MultiUniqueChromosome** (commit 5c7cbf6, `cargo test --test test_traits check_operators`):

```
test traits::test_operator_compat::check_operators_multi_unique_rejects_the_default_crossover ... FAILED
Expected ConfigurationError for the default crossover, got: Ok(())
test traits::test_operator_compat::check_operators_multi_unique_rejects_scramble ... FAILED
Expected ConfigurationError naming Mutation::Scramble, got: Ok(())
test result: FAILED. 4 passed; 2 failed; 0 ignored; 0 measured; 22 filtered out
```

The 4 passing tests were the planned guards (valid `MultiGroupPmx` + `Swap`, `Binary` default, the D-04 limit, custom type without `OperatorCompat`).

## Task Commits

1. **Task 1: tracer, IslandGa end to end**
   - `f595853` test(95-01): failing test for IslandGa operator compatibility
   - `0cce183` feat(95-01): `check_operators` default method, `UniqueChromosome` override, `IslandGa::validate` loop
2. **Task 2: NSGA-II engines**
   - `46e2b92` test(95-01): failing tests for `Nsga2Ga` and `IslandNsga2Ga`, `PermutationMoChromosome`
   - `ba6f330` feat(95-01): `U::check_operators` at the end of both `validate()` methods
3. **Task 3: MultiUnique override, remaining IslandGa cases, custom chromosomes**
   - `5c7cbf6` test(95-01): `MultiUniqueChromosome` and `IslandGa` edge tests
   - `9abffb9` feat(95-01): `MultiUniqueChromosome` override and `operator_compat_check` rustdoc

**Plan metadata:** recorded by the closing `docs(95-01)` commit.

## Files Created/Modified

- `src/traits/linear_chromosome.rs` - new default method `check_operators`
- `src/types/chromosomes/unique.rs`, `src/types/chromosomes/multi_unique.rs` - overrides through `operator_compat_check::<Self>`, docs name the three engines
- `src/validators/generic_validator.rs` - rustdoc of `operator_compat_check` only
- `src/engines/island/mod.rs` - per-entry check with config index, after the `migration_count` loop
- `src/engines/nsga2/mod.rs`, `src/engines/island/nsga2.rs` - `U::check_operators(&self.ga_config)` as the last statement of `validate()`
- `tests/engines/island/test_island.rs` (6 `operator_compat_` tests), `tests/engines/nsga2/test_nsga2.rs` and `tests/engines/island/test_island_nsga2.rs` (5 each), `tests/traits/test_operator_compat.rs` (6 `check_operators_` tests), `tests/structures.rs` (`PermutationMoChromosome`)

## Decisions Made

- Followed the plan. The method name `check_operators` does not clash with `OperatorCompat`'s `valid_crossovers` / `valid_mutations` / `is_permutation_encoding`.
- The tracer gate ran in the default mode: the tracer `<verify>` is automated only, so it was re-run after the fix and passed before expansion (`1 passed`).

## Deviations from Plan

None - plan executed exactly as written.

Small notes that are not deviations:

- `cargo fmt` reordered the import lines I added to `tests/engines/island/test_island.rs` after the RED commit, so the reorder sits in the `feat(95-01)` commit `0cce183`. No existing test line was edited: `git diff 4ddae1f -- tests` removes only three `use` lines that were rewritten into wider imports.
- The plan's custom type needed the default `GaConfiguration` population size raised to 20 for `IslandGa::build()` (`migration_count` must be below the population), which is test setup, not engine behaviour.

## Issues Encountered

- **Intermittent failure outside this plan.** `test_constraints` `baldwinian::adaptive_prices_the_refined_objective_on_the_own_violation` failed twice on the branch (once in a full `cargo test`, once in a loop). It did not reproduce in 25 further runs on the branch or in 25 runs on the base commit 4ddae1f, and the full `cargo test` and `cargo test --features serde` pass on the final HEAD. It drives `Ga` with a `Range` chromosome, which this plan does not touch. Logged in `deferred-items.md` and not fixed (scope boundary).

## Verification Results

- `cargo test --test test_engines operator_compat`: 16 passed. `cargo test --test test_traits check_operators`: 6 passed.
- `cargo test --quiet --test test_engines --test structures`: 620 passed, 3 ignored.
- `cargo test --quiet`: 2157 passed, 12 ignored. `cargo test --quiet --features serde`: 2228 passed, 12 ignored.
- `cargo clippy --all-targets`: no warning or error lines. `cargo fmt --check`: clean. `cargo doc --no-deps`: no warnings.
- `RUSTC=$(rustup which --toolchain 1.95 rustc) rustup run 1.95 cargo check --target wasm32-unknown-unknown --lib`: finished with no errors.
- Acceptance greps: `fn check_operators` 1, `operator_compat_check::<Self>` in unique.rs 1 and multi_unique.rs 1, `U::check_operators` 1 in each of the three engines, `fn operator_compat_` 6 / 5 / 5, `fn check_operators_` 6, `PermutationMoChromosome` 7.
- Gates: copies of the message outside generic_validator.rs 0; `git diff --quiet 4ddae1f -- src/engines/ga` exit 0; the pin and golden files unchanged (exit 0). The plan was written against daba8a6; the phase HEAD was 4ddae1f (one docs commit later), which only adds planning files, so the gates were measured against 4ddae1f.

## Known Stubs

None.

## Threat Flags

None. No new network endpoint, auth path or file access. The new public method is covered by T-95-01 (mitigated) and T-95-02 (default body, no bound, custom type test).

## User Setup Required

None - no external service configuration required.

## Next Phase Readiness

- Plan 95-02 can document the new method, the D-04 limit and the behaviour change in CHANGELOG, MIGRATION and docs/.
- `check_operators` rustdoc is a short placeholder ("Plan 95-02 completes this documentation"), as the plan specified.
- The two NSGA-II engines still cannot finish a run with the built-in `UniqueChromosome` (no objective values); phase 99 addresses it.

## Self-Check: PASSED

- All 12 modified files exist.
- Commits f595853, 0cce183, 46e2b92, ba6f330, 5c7cbf6 and 9abffb9 are ancestors of HEAD.
- The acceptance criteria of the three tasks and the plan-level verification were re-run after the last commit and pass.

---
*Phase: 95-operator-compatibility-checks-for-island-and-nsga-ii*
*Completed: 2026-12-24*
