---
phase: 92-wall-clock-limit-cooperative-stop-for-island-and-nsga-ii
plan: 03
subsystem: docs
tags: [docs, changelog, migration, requirements, roadmap, phase-gate, run-control]

requires:
  - phase: 92-wall-clock-limit-cooperative-stop-for-island-and-nsga-ii
    provides: "IslandGa run control (92-01) and Nsga2Ga / IslandNsga2Ga run control with RunOutcome (92-02)"
provides:
  - "CHANGELOG [3.2.0] Added entry for GitHub #300 Phase 92 and a MIGRATION subsection for the island time limit"
  - "Run control sections for IslandGa and the NSGA-II engines in docs/engines.md, with two examples compiled in a scratch crate"
  - "accurate IslandGaObserver and Nsga2Observer hook lists in docs/observer.md, docs/api-reference.md and README.md"
  - "configuration, multi-objective and architecture docs aligned with the shipped code"
  - "RUN-01 to RUN-07 wording and Phase 92 roadmap wording aligned with what was built; RUN-01 to RUN-07 marked complete"
  - "full phase gate record, including the public API diff against c886516"
affects: [94-island-and-nsga2-rng]

actuals:
  tokens: 14500
  tasks: 3
  commits: 3

tech-stack:
  added: []
  patterns:
    - "docs examples compiled in a scratch crate outside the repo, then deleted"

key-files:
  created: []
  modified:
    - CHANGELOG.md
    - MIGRATION.md
    - README.md
    - docs/engines.md
    - docs/observer.md
    - docs/api-reference.md
    - docs/configuration.md
    - docs/multi_objective.md
    - docs/ARCHITECTURE.md
    - .planning/REQUIREMENTS.md
    - .planning/ROADMAP.md

key-decisions:
  - "Docs describe the code as built, not the plan text: check order callback, fitness target (IslandGa only), time limit, migration; no final callback call when another criterion stops the run; the new hooks fire only on runs that return Ok; MetricsObserver and TracingObserver keep the empty default; a limit of zero or less stops after the first generation and NaN never stops"
  - "No internal helper names and no decision IDs in CHANGELOG, MIGRATION or the guides; decision IDs stay in the planning files"
  - "RUN-01 to RUN-07 were marked complete in this plan after the gate was green, as the orchestrator asked; the plan's own unchanged-checkbox criterion no longer applies"

patterns-established:
  - "Run control documented once per engine in docs/engines.md, with the hook lists in docs/observer.md and docs/api-reference.md"

requirements-completed: [RUN-01, RUN-02, RUN-03, RUN-04, RUN-05, RUN-06, RUN-07]

coverage:
  - id: D1
    description: "CHANGELOG, MIGRATION, engine guide, observer list and API reference name every new public item of Phase 92 and each name exists in src/"
    requirement: RUN-07
    verification:
      - kind: command
        ref: "name-existence grep over src/ for run_with_callback, generations_evolved, termination_cause, with_max_duration_secs, RunOutcome, into_front, on_island_run_terminated, on_nsga2_run_terminated, fitness_values, num_islands, migration_count, with_heterogeneous_configs"
        status: pass
      - kind: command
        ref: "scratch crate cargo check of both docs/engines.md run_with_callback examples"
        status: pass
    human_judgment: true
  - id: D2
    description: "Requirement and roadmap wording describes the shared max_duration_secs field and RunOutcome; superseded field path gone"
    requirement: RUN-02
    verification:
      - kind: command
        ref: "grep -cF 'limit_configuration.max_duration_secs' .planning/REQUIREMENTS.md and the Phase 92 ROADMAP section both print 0"
        status: pass
    human_judgment: false
  - id: D3
    description: "Full standard gate passes on the finished phase; no source or test change in this plan; public API has no removed or changed item against c886516"
    requirement: RUN-06
    verification:
      - kind: command
        ref: "cargo public-api diff c886516..HEAD --deny changed --deny removed"
        status: pass
      - kind: command
        ref: "git diff --stat bb14b43..HEAD -- src tests Cargo.toml prints nothing"
        status: pass
    human_judgment: false

duration: 17min
completed: 2026-12-22
status: complete
plan_head_before: bb14b4399ade6cb3bc11961dd545c39fd2e27c52
plan_head_after: d313474819a072f850529a6cdc485806f608248b
commits: 3
---

# Phase 92 Plan 03: Run control docs, requirement wording and phase gate Summary

**CHANGELOG, MIGRATION and the guides now describe the island time limit, `run_with_callback` on all three engines, `RunOutcome` and the two run-end hooks as built; RUN-01 to RUN-07 and the Phase 92 roadmap wording match the shipped design; the full phase gate is green and the public API diff against c886516 shows nothing removed or changed.**

## Performance

- **Duration:** about 17 min of wall time
- **Completed:** 2026-12-22
- **Tasks:** 3 (1 tracer, 2 auto); no source or test file touched
- **Files modified:** 11

## Accomplishments

- CHANGELOG `[3.2.0]` has a `### Added — Wall-clock limit and cooperative stop for IslandGa and NSGA-II (GitHub #300, Phase 92)` entry after the Phase 91 one; the MSRV entry is still the first heading of the release. It states the one behaviour change (a limit on the first island configuration is now honoured), the opt-in additions, the check order and the zero / NaN limit behaviour.
- MIGRATION `Upgrading from v3.1 to v3.2.0` gains "`IslandGa` now applies `max_duration_secs`": who is affected, how to keep the old behaviour, what is new and opt-in, what is unchanged, what to check.
- `docs/engines.md`: the `IslandGa` field table now lists the real `IslandConfiguration` fields and defaults and the constructors; both `IslandGa` and `Nsga2Ga` have a `### Run control` section (where the limit is read from, the callback schedule and arguments, what Break does, how to read the generation count and the cause, the run-end hook), plus a paragraph for `IslandNsga2Ga`. The objective sentence names `VectorFitness::fitness_values`. Both `rust,no_run` examples were compiled in a scratch crate outside the repo (deleted afterwards).
- `docs/observer.md`, `docs/api-reference.md` and `README.md` list the hooks the island and NSGA-II sub-traits really have, including the two run-end hooks; the stale island hook, the wrong `nsga2::Nsga2::with_observer` path and the stale island fields are gone.
- `docs/configuration.md` says which engines honour `max_duration_secs`; `docs/multi_objective.md` lists `RunOutcome<F>`; `docs/ARCHITECTURE.md` shows `run_control.rs` and `run_outcome.rs`.
- REQUIREMENTS RUN-01, RUN-02, RUN-03, RUN-06, RUN-07 and the out-of-scope row, and ROADMAP Phase 92 criteria 1, 3 and 4, its notes, both settle-during-planning bullets and milestone decision rows 1 and 5, describe what was built. Decision rows are annotated "superseded", not deleted.

## Task Commits

1. Task 1: `6d18973` docs(92-03): run control for IslandGa and the NSGA-II engines in CHANGELOG, MIGRATION and guides
2. Task 2: `4d97f1e` docs(92-03): configuration reference, README, multi-objective guide and architecture tree
3. Task 3: `d313474` docs(92-03): align RUN-01 to RUN-07 and Phase 92 roadmap wording with what was built

## Gate results

Start commit of this plan: `bb14b43`. All commands run on the main working tree at HEAD `4d97f1e` for the code gate (no code changed afterwards) unless noted.

| Gate | Result |
|------|--------|
| Task 1 verify: name-existence grep over `src/`, hook name in CHANGELOG, engines.md and observer.md | exit 0, no MISSING line |
| Task 1 verify: MSRV first heading and `GitHub #300, Phase 92` inside the 3.2.0 section | exit 0 |
| Task 1 acceptance greps | CHANGELOG marker 1; MIGRATION section `max_duration_secs` 4, `run_with_callback` 2; engines.md `run_with_callback` 7, `RunOutcome` 2, `with_max_duration_secs` 4; observer.md `on_island_run_terminated` 2, `on_nsga2_run_terminated` 2; api-reference.md `on_island_run_terminated` 1; stale `on_migration_complete`, `get_fitness_objectives`, `number_of_islands` all 0 |
| Task 2 verify and acceptance greps | exit 0; `nsga2::Nsga2::with_observer` in README 0; `run_with_callback` in README 1 |
| Task 3 acceptance greps | `limit_configuration.max_duration_secs` in REQUIREMENTS 0 and in the Phase 92 ROADMAP section 0; `RunOutcome` in REQUIREMENTS 2; `on_island_run_terminated` in REQUIREMENTS 1; `RunOutcome` in the Phase 92 criteria range 1; `superseded` in ROADMAP 2 |
| `cargo test --quiet` (default) | exit 0 |
| `cargo test --quiet --features serde` | exit 0 |
| `cargo test --quiet --all-features` | exit 0 |
| `cargo test --quiet --no-default-features` | exit 0 |
| `cargo test --quiet --no-default-features --features logging` | first run: 1 failure, `operations::test_local_search::contract_custom_operator_runs_end_to_end` (the known flaky unseeded contract test, older than this phase); rerun once: exit 0 |
| `cargo test --quiet --test golden_tests` / `test_f64_fingerprint` / `test_local_search_baseline` / `test_run_control_determinism` | 4 / 1 / 1 / 1 passed |
| `cargo clippy --all-targets` and `--all-features` | exit 0, no `warning` or `error` line |
| `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps` | clean |
| `cargo fmt --check` | exit 0 |
| wasm32 check on 1.95 (`RUSTC=$(rustup which --toolchain 1.95 rustc) rustup run 1.95 cargo check --target wasm32-unknown-unknown --lib`) | passes |
| `cargo semver-checks --version` | not installed (`no such command`); `cargo public-api` is the binding check |
| `cargo +nightly public-api diff c886516..HEAD --deny changed --deny removed` (throwaway worktree of the committed HEAD, main tree's `Cargo.lock` copied in, `PATH="$HOME/.cargo/bin:$PATH"`) | exit 0 |
| `git worktree list` after remove and prune | one line, the main tree |
| `git diff --stat bb14b43..HEAD -- src tests Cargo.toml` | prints nothing |

### Public API diff

```
Removed items from the public API
(none)

Changed items in the public API
(none)

Added items to the public API
```

The added section lists, for the whole phase: `multi_objective::RunOutcome<F>` and its module, `Nsga2Ga` and `IslandNsga2Ga` `with_max_duration_secs` and `run_with_callback`, `IslandGa::{run_with_callback, generations_evolved, termination_cause}`, `IslandGaObserver::on_island_run_terminated` and `Nsga2Observer::on_nsga2_run_terminated` with their composite, log and noop impls, plus the blanket-trait impls the tool prints per type.

## Deviations from Plan

### Instruction-driven changes (not bugs)

**1. RUN-01 to RUN-07 marked complete here.**
- The plan says not to tick requirement checkboxes and has an acceptance gate that the checkbox count stays as found. The orchestrator's instruction for this run was to mark RUN-01 to RUN-07 complete in REQUIREMENTS.md once the gate is green, so the gate was green first and `requirements mark-complete` was run for all seven (checkbox and traceability row). The unchanged-checkbox criterion therefore no longer holds, by instruction. GitHub #300 was not touched.

**2. Scope-level doc fix not in the plan list: `StoppingConfig`.**
- **Found during:** Task 2, while writing docs/configuration.md.
- **Issue:** `GaConfiguration::max_duration_secs` is a crate-private field, set through `StoppingConfig::with_max_duration_secs` and read through `max_duration_secs()`. The first draft of engines.md called it a plain field.
- **Fix:** engines.md names the `StoppingConfig` method that sets the limit.
- **Files modified:** docs/engines.md
- **Commit:** 4d97f1e

### Auto-fixed Issues

**3. [Rule 1 - Bug in my own draft] `best.fitness()` in the IslandGa example**
- **Found during:** the scratch-crate compile of the example (Task 1)
- **Issue:** `Binary` exposes `fitness` as a public field and the trait method needs an import, so `best.fitness()` did not compile.
- **Fix:** the example reads `best.fitness`.
- **Files modified:** docs/engines.md (before the Task 1 commit)

### Process notes

- `cargo semver-checks` is not installed; not installed by this plan.
- The docs follow the code and the two earlier SUMMARY files where the plan text differed: the order is callback, fitness target, time limit, then migration; no final callback call when another criterion stops the run; the new hooks fire only on runs that return Ok; `MetricsObserver` and `TracingObserver` keep the empty default for the new hooks; `RunOutcome<F>` is generic over the two front types; a limit of zero or less stops after the first generation and NaN never stops; `IslandGa` reads only the first island configuration's limit.
- STATE.md's phase pointer was left to the orchestrator.

## Known Stubs

None.

## Threat Flags

None. This plan changes documentation and planning files only.

## Open for later phases

- Phase 94 re-pins the three seeded fingerprints in `tests/test_run_control_determinism.rs` deliberately when it fixes seeding for `IslandGa`, `Nsga2Ga` and `IslandNsga2Ga`.
- GitHub #300 stays open until Phase 94 is verified; #301 covers run control for the other multi-objective engines.
- The final audit of all docs and the replacement of `Unreleased` in the CHANGELOG belong to the milestone close-out, after Phase 94.

## Self-Check: PASSED

- Files exist: CHANGELOG.md, MIGRATION.md, README.md, docs/engines.md, docs/observer.md, docs/api-reference.md, docs/configuration.md, docs/multi_objective.md, docs/ARCHITECTURE.md, .planning/REQUIREMENTS.md, .planning/ROADMAP.md.
- Commits `6d18973`, `4d97f1e`, `d313474` are ancestors of HEAD.
