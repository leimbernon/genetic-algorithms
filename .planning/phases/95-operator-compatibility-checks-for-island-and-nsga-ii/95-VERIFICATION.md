---
phase: 95-operator-compatibility-checks-for-island-and-nsga-ii
verified: 2026-12-24T18:10:00Z
status: passed
score: 15/15 must-haves verified
covered_files:
  - ".planning/phases/95-operator-compatibility-checks-for-island-and-nsga-ii/95-01-PLAN.md"
  - ".planning/phases/95-operator-compatibility-checks-for-island-and-nsga-ii/95-01-SUMMARY.md"
  - ".planning/phases/95-operator-compatibility-checks-for-island-and-nsga-ii/95-02-PLAN.md"
  - ".planning/phases/95-operator-compatibility-checks-for-island-and-nsga-ii/95-02-SUMMARY.md"
  - "CHANGELOG.md"
  - "MIGRATION.md"
  - "docs/chromosomes.md"
  - "docs/engines.md"
  - "docs/multi_objective.md"
  - "docs/traits.md"
  - "docs/validators.md"
  - "src/engines/island/mod.rs"
  - "src/engines/island/nsga2.rs"
  - "src/engines/nsga2/mod.rs"
  - "src/traits/linear_chromosome.rs"
  - "src/traits/operator_compat.rs"
  - "src/types/chromosomes/multi_unique.rs"
  - "src/types/chromosomes/unique.rs"
  - "src/validators/generic_validator.rs"
  - "tests/engines/island/test_island.rs"
  - "tests/engines/island/test_island_nsga2.rs"
  - "tests/engines/nsga2/test_nsga2.rs"
  - "tests/structures.rs"
  - "tests/traits/test_operator_compat.rs"
covered_digest: "v4:sha256:8a71206c4458b19dd5e2516e95fa9733d6ef08bacacad60684ec4a54d2044b53"
behavior_unverified: 0
overrides_applied: 0
flagged_prohibitions:
  - statement: "MUST NOT describe the check as covering custom chromosomes that implement only OperatorCompat, or the engines outside this phase (95-02)"
    verification: judgment
    verdict: "not violated (non-authoritative LLM-judge verdict)"
    flag: "unverified-prohibition — human review recommended (reading judgment; no mechanical check exists)"
---

# Phase 95: Operator Compatibility Checks for Island and NSGA-II Verification Report

**Phase Goal:** Users of `IslandGa`, `Nsga2Ga` and `IslandNsga2Ga` get an error at `build()` when an operator is invalid for the chromosome, instead of a run with corrupt individuals.
**Verified:** 2026-12-24T18:10:00Z
**Status:** passed (complete with 1 flagged judgment prohibition, see below)
**Re-verification:** No, initial verification

## Goal Achievement

### Observable Truths

| #  | Truth | Status | Evidence |
|----|-------|--------|----------|
| 1 | SC1 (OPC-01): the three engines reject an incompatible crossover and mutation at `build()`, as `Ga` does; `build()`, `validate()` and `run()` return the same error | ✓ VERIFIED | `U::check_operators` is the last statement of `validate()` in `src/engines/nsga2/mod.rs:310` and `src/engines/island/nsga2.rs:232`, and a loop at the end of `IslandGa::validate()` (`src/engines/island/mod.rs:393-400`). `build()` and `run_with_callback` call `self.validate()` (island/mod.rs:330,627; island/nsga2.rs:173,420; nsga2/mod.rs:270,380). Tests `operator_compat_rejects_the_default_crossover_at_build`, `..._rejects_an_invalid_mutation_at_build`, `..._gives_the_same_error_from_build_validate_and_run` pass on all three engines (16 `operator_compat` tests pass in my run). The expected text is computed from `operator_compat_check`, so it is the `Ga` text. |
| 2 | SC2 (OPC-02, D-02): one test per engine with a permutation chromosome fails before the change and passes after it | ✓ VERIFIED | I re-ran RED independently from `git archive` extracts in scratch. At `f595853` (test only): `IslandGa` test FAILED, `left: None`, `right: Some(ConfigurationError("Crossover::Uniform is not valid ... (config index 0)"))`. At `46e2b92`: the 3 rejection-style tests of `Nsga2Ga` and the 3 of `IslandNsga2Ga` FAILED (6 failed, 5 passed; the 5 passes are the island test fixed in `0cce183` plus the planned guards). Test-only commits (`f595853`, `46e2b92`, `5c7cbf6`) precede the `feat(95-01)` commits and touch only `tests/`. At HEAD all pass. |
| 3 | SC3: valid configurations build and run as before; existing tests and seeded pins pass unchanged | ✓ VERIFIED | `git diff --quiet 4ddae1f -- tests/test_run_control_determinism.rs tests/test_f64_fingerprint.rs tests/test_local_search_baseline.rs tests/golden_tests.rs tests/golden` exit 0; `git diff --quiet 4ddae1f -- src/engines/ga` exit 0. Only removals under `tests/` are 3 `use` lines rewritten into wider imports. My own `cargo test --quiet`: 2158 passed, 0 failed, 13 ignored (46 suites). |
| 4 | SC4 (OPC-03): the behaviour change is recorded in CHANGELOG and MIGRATION | ✓ VERIFIED | CHANGELOG.md has the block "Fixed — Operator compatibility checks for IslandGa and NSGA-II (GitHub #308, Phase 95)" with the sentence "the default crossover is `Uniform`, which `UniqueChromosome` rejects, so a permutation run ... that never set a crossover now returns an error". MIGRATION.md has a new last section with who is affected, what changes, an operator table, what to choose and what to check. |
| 5 | `IslandGa` checks every `ga_configs` entry, also beyond `num_islands`, and names the config index (D-06, D-07) | ✓ VERIFIED | Loop over `self.ga_configs.iter().enumerate()` with `format!("{message} (config index {i})")` only for `ConfigurationError`. Test `operator_compat_checks_entries_beyond_num_islands` (2 islands, 3 configs, third invalid, expects `config index 2`) passes. |
| 6 | `LinearChromosome::check_operators` accepts everything by default; `UniqueChromosome` and `MultiUniqueChromosome` override through the existing `operator_compat_check` (D-01, D-03) | ✓ VERIFIED | `linear_chromosome.rs:184` default `Ok(())`; `unique.rs:200` and `multi_unique.rs:288` call `operator_compat_check::<Self>`. Message text `is not valid for this chromosome type` exists only in `src/validators/generic_validator.rs` (grep). Tests `check_operators_multi_unique_*` pass; at `5c7cbf6` the two reject tests failed with `got: Ok(())`. |
| 7 | A custom chromosome without `OperatorCompat` still compiles and builds on the three engines; no `OperatorCompat` bound on the engines (D-03) | ✓ VERIFIED | `grep OperatorCompat src/engines` hits only `src/engines/ga/`. Test `check_operators_custom_chromosome_without_operator_compat_builds_on_the_three_engines` passes (it would not compile with a bound). |
| 8 | A type that implements only `OperatorCompat` is rejected by `operator_compat_check` and accepted by `check_operators`; a test records the limit (D-04) | ✓ VERIFIED | `check_operators_does_not_see_a_type_with_only_operator_compat` passes. |
| 9 | An older invalid configuration plus an invalid operator still returns the older error (D-05) | ✓ VERIFIED (ordering invariant, behaviorally tested) | `operator_compat_keeps_the_older_error_when_both_are_invalid` (`Nsga2Ga`, `IslandNsga2Ga`; `InvalidNsga2Configuration` kept) and `operator_compat_keeps_the_older_error_of_a_later_config` (`IslandGa`, `InvalidIslandConfiguration` kept despite an invalid operator in config 0, which proves the separate loop) pass. |
| 10 | A run with `Order` and `Swap` completes on the three engines and leaves every checked individual a full permutation | ✓ VERIFIED (behaviorally tested) | `operator_compat_run_with_valid_operators_keeps_permutations` in the three test files passes; the `IslandGa` one checks every chromosome in `islands` plus the returned best with a migration interval of 2. The NSGA-II ones use `PermutationMoChromosome` (two objectives, opts in with `check_operators`), because the built-in `UniqueChromosome` gives no objective values. |
| 11 | The D-04 limit is documented (rustdoc of `check_operators` and `OperatorCompat`, docs/traits.md, MIGRATION, CHANGELOG) | ✓ VERIFIED | "Limit for custom types" section in `linear_chromosome.rs:155-161`; module and trait docs in `operator_compat.rs`; docs/traits.md subsection "`OperatorCompat` and the engines"; MIGRATION "The limit: a custom permutation type that implements only `OperatorCompat` is checked by `Ga::build()`, but not by these three engines, until it also overrides `check_operators`" with the override snippet. |
| 12 | `# Errors` sections of `build()`, `validate()`, `run()` and `run_with_callback` of the three engines name `GaError::ConfigurationError` | ✓ VERIFIED | Read in the diff: all four methods of each engine carry the sentence; `IslandGa` adds "every entry ... also those beyond `num_islands`" and the config index. |
| 13 | docs/chromosomes.md, traits.md, validators.md, engines.md, multi_objective.md describe the check | ✓ VERIFIED | Read in the diff. Also docs/error.md and docs/operators/crossover.md were updated (code-review follow-up `5195939`). |
| 14 | CHANGELOG/MIGRATION operator lists match the code | ✓ VERIFIED | `UniqueChromosome`: Pmx, Order, Cycle, EdgeRecombination, Clone, Rejuvenate / Swap, Inversion, Scramble, PermutationInsert. `MultiUniqueChromosome`: MultiGroupPmx, MultiGroupOx, Clone, Rejuvenate / Insertion, Swap, Inversion. These equal the lists printed by the engine error messages in the RED output and the table in the `multi_unique.rs` module docs. |
| 15 | Standard phase gate passes | ✓ VERIFIED | Own re-run at HEAD: `cargo test --quiet` 2158 passed / 0 failed; `cargo clippy --all-targets` no issues; `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps` clean; `cargo fmt --check` clean. The feature matrix, wasm32 and `--doc` runs (serde 2229, all-features 2316, no-default 2044, wasm32 check ok) rest on the SUMMARY, not re-run by me; the default run, clippy, rustdoc and fmt are consistent with the SUMMARY numbers (2158/13 match exactly). |

**Score:** 15/15 truths verified (0 present, behavior-unverified)

### Prohibitions

| Prohibition | Tier | Result | Evidence |
|-------------|------|--------|----------|
| 95-01: MUST NOT change `Ga`, the other MO engines or the `num_parents` check, or add an `OperatorCompat` bound to the three engines | judgment | Not violated | `git diff 4ddae1f..HEAD` over `src/engines/ga`, `nsga3`, `moead`, `spea2`, `smsemoa`, `ibea` is empty; the `src/engines` diff touches only `island/mod.rs`, `island/nsga2.rs`, `nsga2/mod.rs`, and adds no `OperatorCompat` mention. |
| 95-01: MUST NOT write a second operator check or copy the message | judgment | Not violated | The string `is not valid for this chromosome type` is only in `generic_validator.rs`; both overrides are one-line delegations. |
| 95-01: MUST NOT edit an existing test, seeded pin or golden file to make it pass | judgment | Not violated | Pin and golden files have an empty diff; the only removed lines under `tests/` are three `use` lines widened into new imports. |
| 95-02: MUST NOT describe the check as covering custom `OperatorCompat`-only types or the engines outside this phase | judgment | Not violated, FLAGGED (non-authoritative) | I read every added doc and rustdoc line (CHANGELOG, MIGRATION, rustdoc of both traits and the engines, docs/chromosomes, traits, validators, engines, multi_objective, error, operators/crossover). Each mention of the custom-type case states the limit and the override; NSGA-III, MOEA/D, SPEA2, SMS-EMOA and IBEA are named as unchecked in CHANGELOG, MIGRATION, chromosomes.md, traits.md and multi_objective.md. The MIGRATION claim "seeded results of valid runs do not change" is backed by the unchanged pin tests. One wording to reread: docs/error.md says the multi-objective engines return their own variant "for example `InvalidNsga3Configuration`" and names `Nsga2Ga`/`IslandNsga2Ga` as the exception; that is accurate. Tier is reading judgment, so this verdict is an LLM judge and a maintainer glance is recommended. |
| 95-02: MUST NOT change code in this plan, only comments and docs | judgment | Not violated | `git diff cf09a67..HEAD -- src` filtered for lines that are not a comment or blank prints nothing. |
| 95-02: MUST NOT push, open or merge a PR, or close #308 | judgment | Not violated | `git status -sb`: `ahead 15` of `origin/milestone/v3.2.0`; the phase commits `e3f4ac8..f595853` are all unpushed. #308 was not closed by this phase. |

### Required Artifacts

| Artifact | Expected | Status | Details |
|----------|----------|--------|---------|
| `src/traits/linear_chromosome.rs` | default method `check_operators` | ✓ VERIFIED | Signature `fn check_operators(_configuration: &GaConfiguration) -> Result<(), GaError>`, default `Ok(())`, full rustdoc with a compiled example. |
| `src/types/chromosomes/unique.rs` | override with `operator_compat_check::<Self>` | ✓ VERIFIED | line 200 |
| `src/types/chromosomes/multi_unique.rs` | same | ✓ VERIFIED | line 288 |
| `src/engines/island/mod.rs` | `U::check_operators` per entry | ✓ VERIFIED | line 394 |
| `src/engines/nsga2/mod.rs` | `U::check_operators` | ✓ VERIFIED | line 310, last statement |
| `src/engines/island/nsga2.rs` | `U::check_operators` | ✓ VERIFIED | line 232, last statement |
| `tests/structures.rs` | `PermutationMoChromosome` | ✓ VERIFIED | used by both NSGA-II run tests |
| `CHANGELOG.md`, `MIGRATION.md`, docs pages | behaviour change and limit | ✓ VERIFIED | see truths 4, 11, 13 |

### Key Link Verification

| From | To | Via | Status |
|------|----|-----|--------|
| `island/mod.rs` `validate()` | `LinearChromosome::check_operators` | `U::check_operators(config)` per entry | WIRED |
| `nsga2/mod.rs` `validate()` | same | `U::check_operators(&self.ga_config)` | WIRED |
| `island/nsga2.rs` `validate()` | same | `U::check_operators(&self.ga_config)` | WIRED |
| `unique.rs` / `multi_unique.rs` | `generic_validator::operator_compat_check` | `operator_compat_check::<Self>` | WIRED |
| `build()` / `run_with_callback` | `validate()` | `self.validate()?` | WIRED |

### Data-Flow Trace (Level 4)

Not applicable: validation code with no rendered dynamic data. The check receives the real `GaConfiguration` of each engine (`self.ga_config`, `self.ga_configs[i]`), not a default.

### Behavioral Spot-Checks

| Behavior | Command | Result | Status |
|----------|---------|--------|--------|
| Engine rejection and permutation-run tests | `cargo test --test test_engines operator_compat` | 16 passed | ✓ PASS |
| `check_operators` tests | `cargo test --test test_traits check_operators` | 6 passed | ✓ PASS |
| RED before the fix, IslandGa | `cargo test --test test_engines operator_compat` on `git archive f595853` | 1 failed (`left: None`) | ✓ PASS (confirms test-first) |
| RED before the fix, NSGA-II engines | same on `git archive 46e2b92` | 6 failed, 5 passed | ✓ PASS |
| Whole suite | `cargo test --quiet` | 2158 passed, 13 ignored | ✓ PASS |

### Probe Execution

SKIPPED: the phase declares no `probe-*.sh` scripts.

### Requirements Coverage

| Requirement | Source Plan | Description | Status | Evidence |
|-------------|-------------|-------------|--------|----------|
| OPC-01 | 95-01 | The three engines reject invalid crossover and mutation at `build()`, as `Ga` does | ✓ SATISFIED | truths 1, 5, 6, 7 |
| OPC-02 | 95-01 | One test per engine with a permutation chromosome | ✓ SATISFIED | truth 2 (RED re-run by me), truth 10 |
| OPC-03 | 95-02 | The behaviour change is recorded in CHANGELOG and MIGRATION | ✓ SATISFIED | truths 4, 11, 14 |

All three IDs in REQUIREMENTS.md (lines 45-47, traceability rows 143-145, all mapped to Phase 95) appear in a PLAN `requirements` field. No orphaned requirements.

### Anti-Patterns Found

None. No `TBD`, `FIXME` or `XXX` in any file the phase changed. No stubs: the default `Ok(())` of `check_operators` is the specified behaviour (D-03), and both built-in permutation types override it.

### Human Verification Required

None blocking. One optional item from the flagged judgment prohibition: a maintainer may reread the added documentation wording for over-promising (see Prohibitions table, 95-02 first row).

### Deferred Items

None. Note: `deferred-items.md` records an intermittent `test_constraints` `baldwinian::adaptive_prices_the_refined_objective_on_the_own_violation` failure that is unrelated to this phase (`Ga` with a `Range` chromosome). It did not fail in my full run.

### Gaps Summary

No gaps. A caveat that is a documented design limit and not a gap: on `Nsga2Ga` and `IslandNsga2Ga` the built-in `UniqueChromosome` could not finish a run before this phase (no objective values), so the user-visible change there is that `build()` fails earlier; the runs that really produced corrupt individuals were `IslandGa` runs. MIGRATION says so explicitly. Phase 99 is expected to address the objective values.

Next step for the orchestrator: GitHub #308 closes now that the phase is verified (per the roadmap note), and the milestone PR stays open until phases 95-104 are done.

---

_Verified: 2026-12-24T18:10:00Z_
_Verifier: Claude (gsd-verifier)_
