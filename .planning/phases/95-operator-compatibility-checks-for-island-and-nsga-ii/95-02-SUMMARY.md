---
phase: 95-operator-compatibility-checks-for-island-and-nsga-ii
plan: 02
subsystem: documentation
tags: [operator-compat, rustdoc, changelog, migration, docs, phase-gate]

requires:
  - phase: 95-operator-compatibility-checks-for-island-and-nsga-ii
    provides: "LinearChromosome::check_operators and the engine calls (plan 95-01)"
provides:
  - "Complete rustdoc of LinearChromosome::check_operators with the D-04 limit and an override example"
  - "OperatorCompat module and trait docs that say which engines read the trait"
  - "# Errors sections of build, validate, run and run_with_callback on the three engines name GaError::ConfigurationError"
  - "CHANGELOG [3.2.0] block and MIGRATION section for the behaviour change (default crossover Uniform)"
  - "docs/ pages chromosomes, traits, validators, engines and multi_objective describe the check"
  - "Recorded phase gate: every CI feature combination, golden and pin tests, clippy, rustdoc, fmt, wasm32"
affects: [97, 99, 100, 101, 103]

actuals:
  tokens: 6800
  tasks: 3
  commits: 2

plan_head_before: cf09a67c4985f6b4779950782c50417fc0851365
commits: 2
plan_head_after: cff1b91c7e2e808ac3be2fd47e44ef73051463ff

tech-stack:
  added: []
  patterns:
    - "The limit of a default-bodied trait method is stated in the rustdoc of both traits, in docs/traits.md and in MIGRATION"

key-files:
  created: []
  modified:
    - src/traits/linear_chromosome.rs
    - src/traits/operator_compat.rs
    - src/engines/island/mod.rs
    - src/engines/island/nsga2.rs
    - src/engines/nsga2/mod.rs
    - CHANGELOG.md
    - MIGRATION.md
    - docs/chromosomes.md
    - docs/traits.md
    - docs/validators.md
    - docs/engines.md
    - docs/multi_objective.md

key-decisions:
  - "The new MIGRATION section is titled after the engines, not '`UniqueChromosome` accepts other operators', because a section with that title already exists at the end of the file"
  - "The override example in the OperatorCompat rustdoc and in docs/traits.md and MIGRATION is a text or ignore block, since `Self` only compiles inside an impl; the check_operators rustdoc example is no_run like its neighbours"

requirements-completed: [OPC-03]

coverage:
  - id: D1
    description: "Rustdoc of check_operators, OperatorCompat and the three engines states when the check runs, the error, and the D-04 limit"
    requirement: "OPC-03"
    verification:
      - kind: other
        ref: "cargo test --quiet --doc (399 passed, 10 ignored) and RUSTDOCFLAGS='-D warnings' cargo doc --no-deps exit 0"
        status: pass
      - kind: other
        ref: "grep acceptance counts of Task 1 (4/4/4 ConfigurationError lines, 4 check_operators in operator_compat.rs, 6 OperatorCompat doc lines in linear_chromosome.rs)"
        status: pass
    human_judgment: false
  - id: D2
    description: "CHANGELOG and MIGRATION record the behaviour change, the default crossover Uniform, the operators to choose from and the limit for custom types"
    requirement: "OPC-03"
    verification:
      - kind: other
        ref: "grep acceptance counts of Task 2 (Phase 95, #308, default crossover is `Uniform`, PermutationInsert x3, MultiGroupOx, check_operators in six files)"
        status: pass
    human_judgment: false
  - id: D3
    description: "The documented claims do not overstate the check: no mention of custom OperatorCompat-only types being checked by the engines, and the engines outside the phase named as unchecked"
    requirement: "OPC-03"
    verification: []
    human_judgment: true
    rationale: "Whether the wording promises more than the check does is a reading judgment (prohibition 1 of the plan, verification: judgment)"
  - id: D4
    description: "Standard phase gate passes with the pins and Ga unedited"
    requirement: "OPC-03"
    verification:
      - kind: other
        ref: "gate commands of Task 3, totals in the Verification Results section"
        status: pass
      - kind: other
        ref: "git diff --quiet daba8a6 -- <pin and golden files> exit 0; git diff --quiet daba8a6 -- src/engines/ga exit 0"
        status: pass
    human_judgment: false

duration: 20min
completed: 2026-12-24
status: complete
---

# Phase 95 Plan 02: Document the operator check and run the phase gate Summary

**The new `LinearChromosome::check_operators` check, its behaviour change (the default `Uniform` crossover is now rejected for permutation runs on `IslandGa`, `Nsga2Ga` and `IslandNsga2Ga`) and its D-04 limit for custom types are documented in rustdoc, CHANGELOG, MIGRATION and five docs pages, and the standard gate passes in every CI feature combination with the pins unedited.**

## Performance

- **Duration:** 20 min
- **Started:** 2026-12-24T17:08:00Z
- **Completed:** 2026-12-24T17:28:00Z
- **Tasks:** 3
- **Files modified:** 12 (5 source files, comments only; CHANGELOG, MIGRATION and 5 docs pages)

## Accomplishments

- `check_operators` has complete rustdoc: when it runs (`validate()`, so `build()` and `run()` too; once per `ga_configs` entry on `IslandGa`), the default, the built-in overrides, the `ConfigurationError` an override should return, the D-04 limit, and a `no_run` example of an override that calls `operator_compat_check` for `Self`. The placeholder sentence that named a plan number is gone. The method is also listed in the trait docs.
- `OperatorCompat` says in its module docs and trait docs that only `Ga::build()` reads it, that the three engines read `check_operators`, and what a custom type must override. It links to the method.
- The `# Errors` sections of `build()`, `validate()`, `run()` and `run_with_callback` of the three engines name `GaError::ConfigurationError`. `IslandGa` adds that every `ga_configs` entry is checked, also those beyond `num_islands`, and that the message names the config index.
- CHANGELOG has a "Fixed — Operator compatibility checks for IslandGa and NSGA-II (GitHub #308, Phase 95)" block after the Phase 94 block. MIGRATION has a new last section with who is affected, what changes, the exact effect on the NSGA-II engines, a table of the accepted operators of `UniqueChromosome` and `MultiUniqueChromosome`, what to choose, the D-04 limit with the override to add, and what to check after upgrading.
- docs/chromosomes.md, docs/traits.md, docs/validators.md, docs/engines.md and docs/multi_objective.md describe the check. The `OperatorCompat` row of docs/traits.md names `Ga` and points to a new subsection. docs/multi_objective.md says that only `Nsga2Ga` and `IslandNsga2Ga` check, and that the other engines leave valid operators to the user.

## Task Commits

1. **Task 1: Rustdoc of `check_operators`, `OperatorCompat` and the three engines** - `ed4a152` (docs)
2. **Task 2: CHANGELOG, MIGRATION and the docs/ pages** - `cff1b91` (docs)
3. **Task 3: Phase gate** - no commit; it changes no file. Evidence is in this SUMMARY.

**Plan metadata:** `.planning/` is gitignored, so the close-out files are written on disk and left for the orchestrator.

## Files Created/Modified

- `src/traits/linear_chromosome.rs` - full rustdoc of `check_operators`, two list entries in the trait docs
- `src/traits/operator_compat.rs` - "Which engines read this trait" module section and a limit section in the trait docs
- `src/engines/island/mod.rs`, `src/engines/island/nsga2.rs`, `src/engines/nsga2/mod.rs` - `# Errors` text of four methods each
- `CHANGELOG.md`, `MIGRATION.md` - the behaviour change and the upgrade section
- `docs/chromosomes.md`, `docs/traits.md`, `docs/validators.md`, `docs/engines.md`, `docs/multi_objective.md` - one to three sentences each, plus a short subsection in traits.md

## Decisions Made

- The MIGRATION section is titled "`IslandGa`, `Nsga2Ga` and `IslandNsga2Ga` check the operators of permutation chromosomes". The plan named it "`UniqueChromosome` accepts other operators", but a section with that exact title already exists at the end of MIGRATION.md (the `Ga::build()` change for `Cycle` and `PermutationInsert`); a second heading with the same text would be ambiguous.
- Intra-doc links in the engine files use the in-scope name ``[`LinearChromosome::check_operators`]``, because rustdoc with `-D warnings` rejects a redundant explicit target there.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 1 - Bug] Redundant explicit intra-doc link targets**
- **Found during:** Task 1 verify (`RUSTDOCFLAGS="-D warnings" cargo doc`)
- **Issue:** `[`LinearChromosome::check_operators`](crate::traits::LinearChromosome::check_operators)` in the three engine files failed with `redundant explicit link target`, because `LinearChromosome` is imported there.
- **Fix:** Used the shorter link ``[`LinearChromosome::check_operators`]`` in those three files; kept the explicit target in `operator_compat.rs` and `linear_chromosome.rs`, where it is needed or not redundant.
- **Files modified:** src/engines/island/mod.rs, src/engines/island/nsga2.rs, src/engines/nsga2/mod.rs
- **Verification:** `cargo doc --no-deps` with `-D warnings` exits 0
- **Committed in:** ed4a152 (part of the Task 1 commit; the failing form was never committed)

**2. [Plan wording] MIGRATION section title** - see Decisions Made. The title differs from the plan; the content is as specified.

---

**Total deviations:** 1 auto-fixed (Rule 1), 1 wording change
**Impact on plan:** None on scope. Code was not changed; the gate needed no fix commit.

## Issues Encountered

- The first run of the three-command default group was backgrounded by the harness after 180 s and its output was truncated, so the gate was rerun through a small script that records the totals of each command (`gate.sh` in the job scratch directory). The totals below come from that rerun.
- The known intermittent `test_constraints` `baldwinian::adaptive_prices_the_refined_objective_on_the_own_violation` did not fail in any gate command (it runs in the default, serde, all-features and the other feature runs). Nothing to record beyond `deferred-items.md`.

## Verification Results

Task acceptance, all run after the final commit:

- Task 1: `GaError::ConfigurationError` doc lines 4 / 4 / 4 (island/mod.rs, island/nsga2.rs, nsga2/mod.rs); `check_operators` in operator_compat.rs 4; `OperatorCompat` doc lines in linear_chromosome.rs 6. Comment-only: `git diff cf09a67..HEAD -- src` has 0 added or removed lines that are not a doc comment, a comment or blank. Checked.
- Task 2: `Phase 95` in CHANGELOG 1; `#308` in CHANGELOG 1 and MIGRATION 1; ``default crossover is `Uniform` `` in CHANGELOG, MIGRATION and docs/chromosomes.md 1 each; ``PermutationInsert`` in CHANGELOG 3; ``MultiGroupOx`` in MIGRATION 1; `check_operators` in CHANGELOG 1, MIGRATION 4, chromosomes 2, traits 3, validators 1, multi_objective 1; `chromosomes.md` in engines.md 2; the old row text in traits.md 0. The operator lists in CHANGELOG and MIGRATION were compared with `valid_crossovers` and `valid_mutations` in `src/types/chromosomes/unique.rs` (lines 80-98) and `multi_unique.rs` (lines 195-205): equal.
- Verify command of Tasks 1 and 2: `cargo test --quiet --doc` 399 passed, 0 failed, 10 ignored (9 before this plan; the extra one is the `rust,ignore` block in docs/traits.md, which is not compiled); `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps` exit 0.

Task 3 gate, test counts (passed / failed / ignored, summed over every test binary of the command):

| Command | Passed | Failed | Ignored |
|---------|-------:|-------:|--------:|
| `cargo test --quiet` | 2158 | 0 | 13 |
| `cargo test --quiet --features serde` | 2229 | 0 | 12 |
| `cargo test --quiet --all-features` | 2316 | 0 | 12 |
| `cargo test --quiet --no-default-features` | 2044 | 0 | 3 |
| `cargo test --quiet --no-default-features --features logging` | 2148 | 0 | 13 |
| `--test golden_tests` | 4 | 0 | 0 |
| `--test test_f64_fingerprint` | 1 | 0 | 0 |
| `--test test_local_search_baseline` | 1 | 0 | 0 |
| `--test test_run_control_determinism` | 1 | 0 | 0 |
| `--features visualization` | 2187 | 0 | 13 |
| `--features benchmarks` | 2190 | 0 | 13 |
| `--features observer-tracing` | 2165 | 0 | 13 |
| `--features observer-metrics` | 2167 | 0 | 13 |

- `cargo clippy --all-targets` and `cargo clippy --all-targets --all-features`: 0 lines starting with `warning` or `error`.
- `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps`: finished, no warning. `cargo fmt --check`: clean.
- `RUSTC=$(rustup which --toolchain 1.95 rustc) rustup run 1.95 cargo check --target wasm32-unknown-unknown --lib`: finished with no errors.
- Pin gate: `git diff --quiet daba8a6 -- tests/test_run_control_determinism.rs tests/test_f64_fingerprint.rs tests/test_local_search_baseline.rs tests/golden_tests.rs tests/golden` exit 0. `Ga` gate: `git diff --quiet daba8a6 -- src/engines/ga` exit 0. No pin, golden file or `Ga` file was edited in the phase.
- Requirement evidence: OPC-01 is covered by the `operator_compat_` tests of plan 95-01 (D1, D2, D4 of its coverage block) and still passes in the gate; OPC-02 by the RED-first commits and tests of 95-01 (D3, D5); OPC-03 by the CHANGELOG, MIGRATION, rustdoc and docs/ pages of this plan (acceptance greps above).

## Known Stubs

None.

## Threat Flags

None. This plan changes comments and documentation only. T-95-04 is mitigated by the D-04 limit text in both traits, docs/traits.md and MIGRATION, and by the sentence in docs/multi_objective.md that names the unchecked engines. T-95-05 is mitigated by the comparison with `valid_crossovers` and `valid_mutations`. T-95-06 is mitigated by the no-diff gate on the pins.

## User Setup Required

None - no external service configuration required.

## Next Phase Readiness

- Phase 95 has both plans done; it is ready for verification. GitHub #308 is not closed and nothing was pushed, as the plan requires.
- The roadmap sets the `[3.2.0]` release date at milestone close; it was not touched.
- Phases 97, 99, 100, 101 and 103 edit the same engine files later; the new `# Errors` text and `validate()` check position are what they build on.

## Self-Check: PASSED

- All 12 modified files exist.
- Commits ed4a152 and cff1b91 are ancestors of HEAD.
- The acceptance criteria of Tasks 1 and 2 and the gate of Task 3 were run after the last commit and pass.

---
*Phase: 95-operator-compatibility-checks-for-island-and-nsga-ii*
*Completed: 2026-12-24*
