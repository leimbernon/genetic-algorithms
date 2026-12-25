---
phase: 95-operator-compatibility-checks-for-island-and-nsga-ii
reviewed: 2026-12-24T00:00:00Z
depth: standard
files_reviewed: 20
files_reviewed_list:
  - src/engines/island/mod.rs
  - src/engines/island/nsga2.rs
  - src/engines/nsga2/mod.rs
  - src/traits/linear_chromosome.rs
  - src/traits/operator_compat.rs
  - src/types/chromosomes/multi_unique.rs
  - src/types/chromosomes/unique.rs
  - src/validators/generic_validator.rs
  - tests/engines/island/test_island.rs
  - tests/engines/island/test_island_nsga2.rs
  - tests/engines/nsga2/test_nsga2.rs
  - tests/structures.rs
  - tests/traits/test_operator_compat.rs
  - CHANGELOG.md
  - MIGRATION.md
  - docs/chromosomes.md
  - docs/engines.md
  - docs/multi_objective.md
  - docs/traits.md
  - docs/validators.md
findings:
  critical: 0
  warning: 1
  info: 3
  total: 4
  necessity: 0
status: issues_found
---

# Phase 95: Code Review Report

**Reviewed:** 2026-12-24
**Depth:** standard
**Files Reviewed:** 20
**Status:** issues_found

## Summary

I reviewed the phase diff (`4ddae1f..HEAD`) for the three engine `validate()` changes, the new `LinearChromosome::check_operators` method and its two overrides, the tests and the documentation. I also verified the claims below by running things in a scratch copy of `HEAD` at `/tmp/mut95`. No source file was edited.

The code is correct against the locked decisions D-01 to D-08.

- **Call sites.** The check sits in `validate()` of all three engines, `build()` and `run_with_callback()` both call `validate()`, and there is no other public run entry point that skips it.
- **Error precedence.** The NSGA-II engines check last. `IslandGa` uses a separate loop after the `migration_count` loop, so the older error keeps precedence.
- **Operator sets.** The operator sets in `CHANGELOG.md`, `MIGRATION.md` and the docs match `OperatorCompat` for `UniqueChromosome` and `MultiUniqueChromosome`.
- **Default operators.** The default crossover is `Uniform` (`src/configuration.rs:268`) and the default mutation is `Swap` (`:325`), as the docs say.
- **UniqueChromosome on the NSGA-II engines.** The claim that a built-in `UniqueChromosome` already failed after initialization is true: its `fitness_values` stays empty, and `src/engines/nsga2/mod.rs:398` rejects that.
- **Compile and lint checks.**
  - `cargo doc --no-deps` with `-D warnings` is clean.
  - The `check_operators` doctest compiles.
  - `cargo clippy --all-targets` and `cargo fmt --check` are clean.
  - The 16 engine tests and the 11 `test_traits` tests pass with and without `--features serde`.
- **Guard tests turn red.** I mutated a scratch copy of `HEAD`: each check below was removed on its own and the suite rerun.
  - The `Nsga2Ga` check removed: 3 tests fail.
  - The `IslandNsga2Ga` check removed: 3 tests fail.
  - The `IslandGa` check removed: 4 tests fail, including `operator_compat_checks_entries_beyond_num_islands`.
  - The two `keeps_the_older_error` tests pass without the check by design. They guard the ordering, not the presence, and would fail if the check moved before the older validations.

Remaining findings are stale or inconsistent documentation and some test duplication.

## Warnings

### WR-01: `docs/error.md` and `docs/operators/crossover.md` still say that only `Ga::build()` rejects operators

**File:** `docs/error.md:64`, `docs/error.md:68`, `docs/operators/crossover.md:31`
**Issue:** The phase updated five docs pages but left these two statements, which the change contradicts:
- `docs/error.md:68`: "`UniqueChromosome` declares which operators it accepts, so there `Ga::build()` rejects the others." `IslandGa`, `Nsga2Ga` and `IslandNsga2Ga` now reject them too, from `build()`, `validate()` and `run()`.
- `docs/error.md:64`: "The multi-objective engines work in the same way. Their `build()` returns the variant of the engine, for example `InvalidNsga3Configuration`." For `Nsga2Ga` and `IslandNsga2Ga` an invalid operator now returns `GaError::ConfigurationError`, not the engine variant. D-07 chose this on purpose, so a reader who matches on `InvalidNsga2Configuration` is misled here.
- `docs/operators/crossover.md:31`: "`Ga::build()` returns an error for the combinations of operator and built-in chromosome that cannot work." Same omission.

OPC-03 asks for the behaviour change to be documented, and the error-handling page is where a user looks for which variant to match.
**Fix:** In `docs/error.md` extend the "Operator Failures" paragraph, for example:
```markdown
`UniqueChromosome` declares which operators it accepts, so `Ga::build()`, and `build()`, `validate()` and `run()` of `IslandGa`, `Nsga2Ga` and `IslandNsga2Ga`, return `GaError::ConfigurationError` for the others (not the engine's own variant).
```
Add the same half-sentence to `docs/operators/crossover.md:31`.

## Info

### IN-01: MIGRATION says `Mutation::Insertion` breaks a permutation while its own table lists it as valid for `MultiUniqueChromosome`

**File:** `MIGRATION.md:960`, `MIGRATION.md:964`
**Issue:** The table row for `MultiUniqueChromosome` lists `Insertion` among its accepted mutations, and the "What to choose" paragraph says "`Mutation::Insertion` adds a gene and breaks the permutation, so use `Mutation::PermutationInsert`". For `MultiUniqueChromosome`, `PermutationInsert` is rejected (`src/types/chromosomes/multi_unique.rs:204-206`), so the advice only holds for `UniqueChromosome`. The allowance of `Insertion` for `MultiUniqueChromosome` predates this phase (the same set was copied into the docs), but the new text presents both statements side by side, and the engines now enforce a set that the prose calls corrupting.
**Fix:** Scope the sentence: "For `UniqueChromosome`, `Mutation::Insertion` adds a gene and breaks the permutation, so use `Mutation::PermutationInsert`." Optionally record in `deferred-items.md` that `Insertion` in `MultiUniqueChromosome::valid_mutations` needs a decision.

### IN-02: The rustdoc example of `check_operators` contains no code that compiles

**File:** `src/traits/linear_chromosome.rs:165-181`
**Issue:** The example is `no_run`, but all the substantive lines (`impl OperatorCompat`, `impl LinearChromosome`, `fn check_operators`) are commented out. What compiles is a list of five unused `use` lines. The doctest therefore proves nothing about the signature and would not fail if the method changed. The same snippet appears in `docs/traits.md` and `MIGRATION.md` as `rust,ignore`. A real signature check does exist (`PermutationMoChromosome` in `tests/structures.rs:264-292`).
**Fix:** Either mark it ` ```text ` as `operator_compat.rs` does, or make it a compiling example on a small type with an empty `impl OperatorCompat`.

### IN-03: Test helpers duplicated across three test files

**File:** `tests/engines/island/test_island.rs:683-689`, `tests/engines/island/test_island_nsga2.rs:~490`, `tests/engines/nsga2/test_nsga2.rs:629-634` (and `is_permutation` in the same three files)
**Issue:** `expected_compat_message` and `is_permutation` are copied three times, with the same bodies. `tests/structures.rs` already hosts the shared `PermutationMoChromosome`, so a future change to the message format or the permutation check needs three edits.
**Fix:** Move both helpers into `tests/structures.rs` (or a small shared module) and import them.

---

_Reviewed: 2026-12-24_
_Reviewer: Claude (gsd-code-reviewer)_
_Depth: standard_
