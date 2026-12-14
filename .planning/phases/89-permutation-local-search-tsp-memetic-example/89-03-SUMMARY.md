---
phase: 89-permutation-local-search-tsp-memetic-example
plan: 03
type: execute
wave: 2
depends_on: ["89-01"]
subsystem: engines/memetic
tags: [local-search, memetic, observability, delta-evaluation, stats, wasm]
requirements: [PLS-04]
dependency_graph:
  requires: [89-01]
  provides:
    - LocalSearchContext::penalties_active / with_penalties_active
    - LocalSearchContext::count_delta_evaluations / delta_evaluations
    - LocalSearchStats.delta_evaluations (#[serde(default)])
    - delta_evaluations in LogObserver, TracingObserver, MetricsObserver (ga.local_search.delta_evaluations)
    - strict LocalSearchStats.improved
    - wasm-safe refine_offspring timing
  affects: [89-04, 89-05]
tech_stack:
  added: []
  patterns:
    - private context fields with a builder (with_penalties_active) so LocalSearchContext::new keeps 4 arguments
    - per-candidate counter read after operator.improve and summed in the sequential reduce (deterministic)
key_files:
  created: []
  modified:
    - src/operations/local_search/context.rs
    - src/engines/ga/memetic.rs
    - src/stats.rs
    - src/observe/observer/log.rs
    - src/observe/observer/tracing_observer.rs
    - src/observe/observer/metrics_observer.rs
    - tests/engines/test_local_search_stats.rs
    - tests/observe/observer/test_local_search.rs
    - MIGRATION.md
decisions:
  - "LocalSearchContext keeps pub fields rng/generation/deadline/problem_solving; the two new fields are private and reachable only through methods (non_exhaustive struct, new() unchanged at 4 args)"
  - "penalties_active is true exactly when constraint fns are configured AND the PenaltyStrategy is not None (the same condition that makes the engine wrap the fitness fn in the penalty closure); constraints without a strategy report false"
  - "Delta evaluations are counted per candidate regardless of outcome (kept, reverted or error), mirroring full evaluations; an expired-deadline early return contributes 0"
  - "Both the context counter and the reduce sum use saturating adds (T-89-13)"
  - "Strict improved is decided from the per-candidate best_delta (strictly positive and finite only on a strict improvement); equal-fitness candidates are still kept (Lamarckian) or copied (Baldwinian), only the count changes"
metrics:
  duration: "~25 minutes"
  completed_date: "2026-12-14"
status: complete
actuals:
  tokens: 9200
  tasks: 3
  commits: 4
  plan_head_before: a9f50d3d44eec98e26990948559d4e167d2c2ee0
  plan_head_after: c31adf29c9a34a2d729b759ab27d853411eb8217
---

# Phase 89 Plan 03: Delta-evaluation counter, penalties flag and Phase 88 defect fixes Summary

`LocalSearchContext` now tells an operator whether the fitness function it received is penalised and lets it report delta-evaluation hook calls; those calls reach `GenerationStats.local_search.delta_evaluations` and all three field-emitting observers. The same function also gets the two Phase 88 fixes: `improved` counts strict improvements only, and `refine_offspring` no longer reads the clock on wasm32.

## What was built

- **`context.rs`**: private `penalties_active` and `delta_evaluations` fields (default false / 0), `with_penalties_active`, `penalties_active`, `count_delta_evaluations` (saturating), `delta_evaluations`. `new` still takes 4 arguments; the struct doc example gained a `penalties_active()` line.
- **`stats.rs`**: `LocalSearchStats.delta_evaluations: u64` after `evaluations`, `#[serde(default)]`, documented as not part of `evaluations`; module table and doc literal updated.
- **`memetic.rs`**: `StepContext.penalised` (set from the existing penalty match in `local_search_step`), context built with `.with_penalties_active(step.penalised)`, `ctx.delta_evaluations()` read after `operator.improve`, the per-candidate tuple and `RefineResult` alias gained one `u64`, sequential reduce sums it into the returned stats.
- **Observers**: `delta_evaluations={}` in the LogObserver message, `delta_evaluations` field on the TracingObserver event, counter `ga.local_search.delta_evaluations` in MetricsObserver (the module's metric catalogue table now also lists the `ga.local_search.*` series).
- **`MIGRATION.md`**: literal example updated plus one sentence on the new field.

## Phase 88 defect fixes

- **Strict improved (T-89-10)**: `total_improved` increments only when the candidate's per-candidate delta is `> 0.0`. A no-op operator now reports `applied == 10, improved == 0, best_delta == 0.0`; Halve still reports `improved == applied`.
- **Wasm clock (T-89-11)**: the `Instant::now()` in `refine_offspring` and the `elapsed` computation sit behind `#[cfg(not(target_arch = "wasm32"))]`, with a wasm twin setting `elapsed = 0.0`. The only remaining `Instant::now()` calls in the file are in the test module.

**No Phase 88 test expectation changed** because of the strict count: all pre-existing `local_search_stats` and `memetic` tests passed unmodified.

## TDD record

- Task 1 was the tracer (operator counter -> reduce -> `GenerationStats`, plus the penalties flag). Its tests passed on first run because the production wiring was written in the same step; the tracer was verified end-to-end with the custom `CountDelta` / probe operators inside a real `Ga`.
- Task 2 RED (`4139601`): `improved_counts_only_strict_improvements` failed on the intended assertion (`left: 10, right: 0`, NoOp counted as improved). GREEN (`680fce3`): strict count plus the wasm gate; test and wasm32 check pass.
- Task 3: observer emission verified by `delta_evaluations_reach_observers` (recorder sees 42, Log / Composite / Tracing / Metrics accept the stats without panicking). The log, tracing and metrics emissions themselves are not asserted on output (the existing observer tests are also compile-and-run only).

## Verification

- `cargo test --test test_engines -- local_search_stats`: 20 passed.
- `cargo test --test test_observe local_search`: 8 passed (10 with `observer-tracing,observer-metrics,logging`).
- `cargo test --lib memetic`: 17 passed.
- `cargo test`, `cargo test --features serde` and `cargo test --features observer-tracing,observer-metrics,logging`: no failing test result lines.
- `cargo clippy --all-targets --features observer-tracing,observer-metrics,logging`: nothing for the touched src files; the remaining warnings in `tests/engines/test_local_search_stats.rs` (unused `rand::Rng`, unused `call_count`, two others) are pre-existing in code this plan did not write.
- `cargo doc --no-deps`: zero warnings.
- `cargo check --target wasm32-unknown-unknown` (rustup toolchain, RESEARCH Pitfall 11): finished clean.

## Deviations from Plan

None - plan executed as written. Notes:

- Task 1 and Task 2 touch the same function; the strict-improved and wasm hunks were applied after the Task 1 commit so the commits stay atomic and Task 2 has a real RED commit.
- Extra test beyond the plan: `penalties_active_flag_false_with_constraints_but_no_strategy` (constraints configured, strategy None, flag must be false).
- The `delta_evaluations_summed_from_operator_counter` test also asserts `evaluations == 0` for an operator that makes no full fitness calls, pinning that delta calls do not leak into `evaluations`.

## Deferred Issues

`engines::test_f32_engines::f32_converge_eda` (flaky, already in `deferred-items.md`) did not fail in any run of this plan.

## Known Stubs

None.

## Threat Flags

None. No new network, auth or file surface. T-89-10 (strict improved, regression test), T-89-11 (wasm gate, wasm32 check), T-89-12 (`#[serde(default)]`, empty-JSON and round-trip tests extended) and T-89-13 (saturating adds) are implemented.

## Self-Check: PASSED

- FOUND: src/operations/local_search/context.rs (fn count_delta_evaluations, fn penalties_active)
- FOUND: src/stats.rs (pub delta_evaluations: u64)
- FOUND: src/engines/ga/memetic.rs (penalised: bool, with_penalties_active)
- FOUND: ga.local_search.delta_evaluations in metrics_observer.rs
- FOUND commits: c6cc316, 4139601, 680fce3, c31adf2
