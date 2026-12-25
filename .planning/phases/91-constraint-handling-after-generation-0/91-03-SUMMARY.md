---
phase: 91-constraint-handling-after-generation-0
plan: 03
subsystem: docs
tags: [constraints, documentation, changelog, migration, phase-gate]

requires:
  - phase: 91-01
    provides: feasibility rules in every generation, one-penalty guarantee on resume
  - phase: 91-02
    provides: Adaptive penalty window rule, re-pricing, lexicase parent pricing
provides:
  - docs/constraints.md rewritten against the real API and the 3.2.0 behaviour, with an example that compiles
  - CHANGELOG [3.2.0] Fixed entry for #297 and MIGRATION section "Constrained runs give different results"
  - docs/niching.md, docs/ARCHITECTURE.md and README.md aligned with the guide
  - Standard phase gate green on the finished phase
affects: [93-ga-rng, 94]

actuals:
  tokens: 3800
  tasks: 2
  commits: 2

tech-stack:
  added: []
  patterns:
    - "Guide examples are compiled once in a scratch crate that depends on the crate by path, then the crate is deleted"

key-files:
  created: []
  modified:
    - docs/constraints.md
    - docs/niching.md
    - docs/ARCHITECTURE.md
    - README.md
    - CHANGELOG.md
    - MIGRATION.md

key-decisions:
  - "The guide and the changelog describe what a user sees, with no internal helper names and no decision IDs"
  - "docs/ARCHITECTURE.md line 92 (history of the Phase 69 split) keeps its 11 and says that two submodules were added since, so it no longer contradicts the directory listing"

requirements-completed: [CON-01, CON-02, CON-03, CON-04]

duration: about 25min
completed: 2026-12-21
status: complete
commits: 2
plan_head_before: 8b8d8c9d2ba23d1b56b562577b26b859b759d36e
plan_head_after: e0abfa8
---

# Phase 91 Plan 03: Docs, CHANGELOG, MIGRATION and phase gate Summary

**The constraints guide now describes what the engine does in 3.2.0 and names only methods that exist, CHANGELOG and MIGRATION announce the changed constrained results and the reversed Adaptive direction, and the standard phase gate is green.**

## Accomplishments

- `docs/constraints.md`: removed the false statements (a fourth "Death" penalty kind, a `RepairOperator` trait, `with_constraints`, `with_genes_per_chromosome`, a constraint closure returning a `Vec`, and the claim that `total_violation` feeds the engine). Added: how the rules work in a run, how the Adaptive coefficient moves (window rule, a worked example for `window_size` 10, bounds, re-pricing, the reported best moving at a window boundary), "Things to know", and "Resuming a constrained run". Each statement was checked against `constraint_handling.rs`, `constraints.rs` and the `with_*` rustdoc.
- `CHANGELOG.md` `[3.2.0]`: `### Fixed — Constraint handling after generation 0 (GitHub #297, Phase 91)` below the MSRV block, with the reversed Adaptive direction, the lexicase parents that used to lose their Static, Dynamic or Adaptive penalty (seeded constrained lexicase runs change), and "seeded runs with constraint functions give different results".
- `MIGRATION.md`: `## Constrained runs give different results` at the end of the v3.1 to v3.2.0 section, with who is affected, what changes, what to check, and a link to the guide.
- `docs/niching.md` (two sentences), `docs/ARCHITECTURE.md` (`constraint_handling.rs` and `memetic.rs` added, count 13), `README.md` line 23 (no "Death").

## Task Commits

1. **Task 1: guide, niching, architecture, README** - `b67a8ae` (docs)
2. **Task 2: CHANGELOG and MIGRATION** - `e0abfa8` (docs)

## Example compiled

The usage example of `docs/constraints.md` (minimise x squared with x >= 2 and x <= 5, `Static` penalty, `Vec<fn(&[RangeGene<f64>]) -> f64>` constraints) was extracted into `main` of a scratch crate under the scratchpad depending on this crate by path, built with the 1.95 toolchain and run: no error, no warning, it printed `best x = 2.0000142837348713`. The first attempt failed to compile because the snippet called `dna()` without the `LinearChromosome` import; the import list in the guide was fixed and the second build was clean. The crate was deleted afterwards. The `Configuration` snippets are fragments and use the same constraint form.

## Verification (as observed)

Task 1 verify commands: the builder-method check printed no `missing ...` line and `.with_constraint_fns(` is present (exit 0); the absence/presence check (no `with_constraints`, `with_genes_per_chromosome`, `RepairOperator`, `Death` in the guide, no `Death` in the README, `window` and `constraint_handling.rs` and `constraint` present) exit 0.

Task 2 verify commands:

| Command | Result |
|---------|--------|
| changelog and migration structure check (heading, FeasibilityRules, Bean, MSRV entry still first) | exit 0 |
| `cargo test --quiet` | exit 0, 37 test binaries `test result: ok`, 1894 passed, 0 failed, 7 ignored |
| `cargo test --quiet --features serde` | exit 0, 37 binaries ok, 1963 passed, 0 failed, 7 ignored |
| `cargo test --quiet --test golden_tests` | `test result: ok. 4 passed; 0 failed` |
| `cargo test --quiet --test test_f64_fingerprint` | `test result: ok. 1 passed; 0 failed` |
| `cargo test --quiet --no-default-features` | exit 0, 37 binaries ok |
| `cargo test --quiet --all-features` | exit 0, 37 binaries ok |
| `cargo clippy --all-targets` and `--all-targets --all-features` | exit 0, 0 lines starting with `warning` or `error` |
| `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps` | exit 0 |
| `rustup run 1.95 cargo check --all-features` / `--no-default-features` | both exit 0, no `requires rustc` |
| `RUSTC=$(rustup which --toolchain 1.95 rustc) rustup run 1.95 cargo check --target wasm32-unknown-unknown --lib` | exit 0 |
| `cargo check --target wasm32-unknown-unknown --lib` with stable via `rustup run 1.95` and no `RUSTC` override | exit 101, `error[E0463]: can't find crate for core` (the environment problem named in 91-01: the Homebrew `rustc` comes first on PATH; not a code defect) |

Gates: `git diff --quiet 86290c9 -- tests/golden tests/golden_tests.rs tests/test_f64_fingerprint.rs tests/test_local_search_baseline.rs` exit 0 (no pinned value changed). The two commits of this plan touch only CHANGELOG.md, MIGRATION.md, README.md, docs/ARCHITECTURE.md, docs/constraints.md and docs/niching.md, with no source or test file. Acceptance greps: `Death` count in the guide 0 and in README 0, `constraint_handling.rs` in ARCHITECTURE 1 or more, `constraint` in niching 1 or more, `#297` in CHANGELOG 1 or more.

## Deviations from Plan

**1. [Rule 1 - Bug in own text] ARCHITECTURE.md line 92** also said "11 submodules" (history of the Phase 69 split) and would have contradicted the corrected list; one sentence added saying two were added since. Not a behaviour change.

**2. [Style] No decision IDs or internal helper names** in the guide, CHANGELOG or MIGRATION, as the orchestrator asked; the plan text had "(D-01)" style tags in the entries.

**3. [Addition] Extra statements in the guide, checked against the code:** the hall of fame keeps the fitness an entry had when it was added (deferred issue from 91-02), and the repair operator also runs on the initial population (`lifecycle.rs`), not only on offspring.

No Rule 4 change. No source, test or pinned file was touched.

## Issues Encountered

None. The bare 1.95 wasm check needs the `RUSTC` override in this environment (see the table).

## Known Stubs

None.

## Threat Flags

None. T-91-07 (changed results not announced) is covered by the CHANGELOG and MIGRATION checks of Task 2. T-91-08 (guide drifting from the API) is covered by the builder-method check and the compiled example.

## Left open

- Dynamic penalty weakness from 91-02 (generation 0 gives a factor of 0, so initial infeasible individuals carry no Dynamic penalty) is documented in the guide, not changed.
- Hall of fame entries keep the fitness they had when inserted; documented, not changed.
- Nothing was pushed, no PR opened, issue #297 untouched, as planned.

## Self-Check: PASSED

- Six edited files, the SUMMARY and both commits (`b67a8ae`, `e0abfa8`) verified present.
