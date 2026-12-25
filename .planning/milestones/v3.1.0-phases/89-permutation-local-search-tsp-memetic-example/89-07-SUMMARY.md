---
phase: 89-permutation-local-search-tsp-memetic-example
plan: 07
type: execute
wave: 5
depends_on: ["89-06"]
subsystem: examples/docs
tags: [tsp, memetic, example, docs, changelog, phase-gate]
requirements: [PLS-07, PLS-06]
dependency_graph:
  requires: [89-06]
  provides:
    - "examples/tsp_local_search.rs: runnable plain GA vs memetic HC vs memetic SA + 2-opt delta hook (closes #153)"
    - "rewritten docs/memetic.md plus README, docs/examples.md, docs/benchmarks.md, CHANGELOG entries"
    - "89-VALIDATION.md signed off after the full phase gate"
  affects: [verify-work]
tech_stack:
  added: []
  patterns:
    - "Fitness function wrapped with Arc<AtomicU64> to count full evaluations per variant"
    - "Example-side O(1) 2-opt delta hook through the MoveDelta closure impl (no TSP code in the library)"
key_files:
  created:
    - examples/tsp_local_search.rs
  modified:
    - Cargo.toml
    - .github/workflows/examples-smoke.yml
    - docs/memetic.md
    - docs/examples.md
    - docs/benchmarks.md
    - README.md
    - CHANGELOG.md
    - tests/observe/visualization/test_visualization.rs
    - .planning/phases/89-permutation-local-search-tsp-memetic-example/89-VALIDATION.md
    - .planning/phases/89-permutation-local-search-tsp-memetic-example/deferred-items.md
decisions:
  - "Example uses default operator configs (no with_local_search_configuration call); the builder-order warning is documented in the module doc and in docs/memetic.md instead"
  - "Example closing sentence is computed from the run (it says the memetic variants beat the plain GA only when both did) so it can never claim a win that did not happen"
  - "Run hint is RUST_LOG=debug, not info: LogObserver emits local-search stats at debug level"
metrics:
  duration: "~40 minutes"
  completed_date: "2026-12-14"
status: complete
actuals:
  tokens: 11100
  tasks: 3
  commits: 3
  plan_head_before: 01a0aeb0de6aa75b81428f7fafac0e50de30e714
  plan_head_after: eafea8d6adf77eb5d332b278815f0059019519c2
---

# Phase 89 Plan 07: TSP memetic example, memetic guide rewrite and phase gate Summary

A runnable `tsp_local_search` example (plain GA vs memetic hill climbing vs memetic simulated annealing with a 2-opt delta hook, with honest evaluation counts), a full rewrite of `docs/memetic.md`, and the full phase gate with the validation sign-off.

## What was built

**Task 1 (tracer, commit b10f63f).** `examples/tsp_local_search.rs`, `[[example]] tsp_local_search` with `required-features = ["logging"]`, and a matrix entry in `.github/workflows/examples-smoke.yml`.
- 40 cities on a circle, optimum `n * 2 * sin(pi / n)` = 6.2767. `UniqueChromosome<i32>`, `Crossover::Order`, `Mutation::Inversion`, population 60, 60 generations, 30 couples, elitism 2, Tournament, `Survivor::Fitness`, seed 42, rayon pinned to one thread.
- Three variants with identical settings: plain; `LocalSearch::PermutationHillClimbing(default)`; `SimulatedAnnealing::new(default).with_delta(reverse_delta)` through `with_local_search_operator`. `LogObserver` is attached to the memetic runs.
- Full evaluations are counted by wrapping the fitness function with an `Arc<AtomicU64>`; local-search and delta evaluations are summed from `ga.stats()`.
- `run_with_callback` prints a progress line every 10 generations (best tour and gap).
- Final table, documented optimum, best route and a closing sentence that states the comparison is at equal generations, not at equal evaluations.
- Tracer gate: the example ran end to end in release in about 3 s (target was under 60 s) before any docs were written.

Reference run (`cargo run --example tsp_local_search --release`, seed 42):

| variant | best tour | gap | full evals | of which LS | delta evals |
|---|---|---|---|---|---|
| plain GA | 23.5231 | 274.77 % | 3 660 | 0 | 0 |
| memetic HC | 6.2767 | 0.00 % | 3 070 495 | 3 066 835 | 0 |
| memetic SA + 2-opt delta | 6.9005 | 9.94 % | 7 260 | 3 600 | 3 708 000 |

SA with these defaults does not reach the optimum at n = 40 / 60 generations; the example and the docs report that as is. HC reaches it at about 840 times the plain GA's evaluations (D-14).

**Task 2 (commit 8184670).** `docs/memetic.md` rewritten: operator choice table, `ChromosomeLocalSearch` (incl. `requires_permutation`) and `LocalSearchContext` (incl. `penalties_active`, `count_delta_evaluations`), moves and neighbourhoods, `PermutationHillClimbing` and `SimulatedAnnealing` config tables with the shipped defaults, acceptance, T0 calibration and cooling formulas, the `MoveDelta` contract with the 2-opt example and the whole-tour case, enum variants vs structs, the `build()` guard, builder order (`with_local_search_configuration` before `with_local_search`), statistics, the TSP walkthrough with the table above, performance notes. README, `docs/examples.md`, `docs/benchmarks.md` (new `local_search` bench entry) and CHANGELOG (`### Added — Permutation local search`, `### Fixed — Local search statistics`) updated. `cargo doc --no-deps`: zero warnings.

**Task 3 (commit eafea8d plus validation sign-off).** Full gate run; one pre-existing hard error fixed (see Deviations); `89-VALIDATION.md` set to `status: validated`, `nyquist_compliant: true`, `wave_0_complete: true`, every row green.

## Phase gate results

| Check | Result |
|---|---|
| `cargo test` | pass, 0 failures |
| `cargo test --features serde` | pass, 0 failures |
| `cargo clippy --all-targets --all-features` | compiles; no warnings in `src/`, `examples/`, `benches/` or any phase 89 file; warnings remain in older test files (see Deferred Issues) |
| `cargo doc --no-deps` | zero warnings |
| wasm32 (rustup toolchain) | `Finished` |
| `cargo test --test golden_tests` | 4 passed |
| `cargo check --no-default-features` | no errors |
| `cargo check --features observer-tracing,observer-metrics,logging` | Finished |
| `cargo bench --bench local_search --no-run` | Executable built; `-- --test` lists `circle_30` and `random_50` |
| `cargo run --example tsp_local_search --release` | runs in about 3 s, prints optimum, deltas, route |
| per-row VALIDATION commands (`permutation_hc`, `simulated_annealing`, `delta_hook`, `local_search_stats`, `permutation_guard` plain and serde, `tsp_memetic` twice, doctest) | all pass |

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 3 - Blocking] `GenerationStats` literals missing `local_search` in visualization tests**
- **Found during:** Task 3 (`cargo clippy --all-targets --all-features`)
- **Issue:** `tests/observe/visualization/test_visualization.rs` built two `GenerationStats` literals without the `local_search` field (E0063), so `test_observe` did not compile under `--all-features`. The break dates from Phase 88; the default feature set never compiles that file.
- **Fix:** added `local_search: None` to both literals.
- **Files modified:** `tests/observe/visualization/test_visualization.rs`
- **Commit:** eafea8d
- **Verification:** `cargo test --all-features --test test_observe`: 108 passed.

**2. [Rule 1 - Bug] Wrong log level in the run hint**
- **Found during:** Task 2
- **Issue:** the plan said `RUST_LOG=info` shows the `LogObserver` local-search lines, but `LogObserver::on_local_search` logs at debug level.
- **Fix:** the example doc and `docs/memetic.md` say `RUST_LOG=debug`. Folded into the docs commit 8184670 (it touches `examples/tsp_local_search.rs`, one line).

### Plan wording not met literally

The plan's gate says `cargo clippy --all-targets --all-features` "with no warnings". Warnings remain in test files that predate phase 89 (see below). Nothing in this phase's code produces a warning. This is a deviation from the letter of the criterion; the cause is out of scope.

## Deferred Issues

Logged in `deferred-items.md`: pre-existing clippy warnings in `tests/operations/test_f32_bounds.rs`, `test_f32_coverage.rs`, `tests/observe/observer/test_local_search.rs`, `tests/observe/test_checkpoint_f32.rs`, `tests/engines/test_local_search_stats.rs` (added in 527c0a1 / 7b61021, before phase 89) and the manifest warning `unused dependency serde_stacker`. The flaky `f32_converge_eda` did not fail in this run.

## Known Stubs

None.

## Threat Flags

None. T-89-25 (misleading performance claim): the example prints full, local-search and delta evaluations for every variant, and the docs and the closing sentence state the comparison is at equal generations (conditional on the run, so it cannot overclaim). T-89-26: the example runs in about 3 s release, far under the 5-minute smoke timeout. T-89-27: the builder-order warning is in the example module doc and `docs/memetic.md`. No new crates.

## Closing comment for GitHub issue #153 (for /gsd-verify-work to post with the #296 close)

> Closed by the memetic TSP example added in v3.1.0 (`examples/tsp_local_search.rs`).
>
> Two naming and design choices differ from the original proposal, on purpose:
>
> - **Name:** the example is `tsp_local_search`, not `tsp`. It is a comparison of local search strategies on a TSP instance (plain GA vs memetic hill climbing vs memetic simulated annealing with a 2-opt delta hook), not a general TSP solver, and `tsp_local_search` sits naturally beside `memetic_rastrigin` and `memetic_nqueens`.
> - **Representation:** it uses `UniqueChromosome<i32>`, not `Range<i32>`. A tour must contain every city exactly once, and `UniqueChromosome` guarantees that by construction (Order crossover and Inversion mutation keep the permutation valid). A `Range<i32>` chromosome cannot, and the new `PermutationHillClimbing` and `SimulatedAnnealing` operators are rejected at `build()` on non-permutation encodings.
>
> The example uses 40 cities on a circle so the optimum is known exactly, prints the gap, the full and delta evaluation counts of each variant, progress lines from `run_with_callback`, and the best route. The comparison is at equal generations, and the output says so: the memetic variants spend more evaluations. The 2-opt delta hook lives in the example; the library has no TSP-specific code. See `docs/memetic.md` for the full guide.

## Self-Check: PASSED

- FOUND: examples/tsp_local_search.rs, `name = "tsp_local_search"` in Cargo.toml, `tsp_local_search` in .github/workflows/examples-smoke.yml.
- FOUND: docs/memetic.md contains MoveDelta, PermutationHillClimbing, SimulatedAnnealing, delta_evaluations, tsp_local_search; README, docs/examples.md, docs/benchmarks.md and CHANGELOG entries.
- FOUND: commits b10f63f, 8184670, eafea8d (ancestors of HEAD); `commits: 3` measured from the ledger.
- FOUND: `nyquist_compliant: true` and `wave_0_complete: true` in 89-VALIDATION.md.
