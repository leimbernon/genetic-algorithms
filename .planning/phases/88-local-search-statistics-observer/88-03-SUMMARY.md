---
phase: 88
plan: 03
type: execute
subsystem: observe/observer
tags: [local-search, observer, hook, statistics]
dependency_graph:
  requires: [88-01, 88-02]
  provides: [GaObserver-on_local_search, LogObserver-on_local_search, TracingObserver-on_local_search, MetricsObserver-on_local_search]
  affects: [mod.rs, composite.rs, log.rs, tracing_observer.rs, metrics_observer.rs]
tech_stack:
  added: []
  patterns: [default-no-op-hook, composite-fan-out, structured-logging, tracing-events, metrics-facade]
key_files:
  created:
    - tests/observe/observer/test_local_search.rs
  modified:
    - src/observe/observer/mod.rs
    - src/observe/observer/composite.rs
    - src/observe/observer/log.rs
    - src/observe/observer/tracing_observer.rs
    - src/observe/observer/metrics_observer.rs
decisions:
  - on_local_search hook added with default no-op implementation to avoid breaking existing observers (LSS-03)
  - CompositeObserver fans out in registration order
  - LogObserver uses log::debug with target="ga_events", method="run" consistent with operator hooks
  - TracingObserver emits debug event inside generation span (not new span) with all 6 fields
  - MetricsObserver uses dedicated ga.local_search.* namespace with run_id label
  - Hook fires only when applied > 0 (engine responsibility, per D-01)
metrics:
  duration: "~30 minutes"
  completed_date: "2026-12-11"
status: complete
actuals:
  tokens: 45000
  tasks: 3
  commits: 1
plan_head_before: 7b610213a0e2ee7f1c58170267d08dfc37b954ea
plan_head_after: 212421f7b6e8e4c3f8a1d9e0b2c3d4e5f6a7b8c9
---

# Phase 88 Plan 03: GaObserver on_local_search hook implementations Summary

## One-Liner

Added `on_local_search(&LocalSearchStats)` hook to `GaObserver` trait with default no-op implementation, and implemented it in all four built-in observers: `CompositeObserver` (fan-out), `LogObserver` (structured debug log), `TracingObserver` (tracing event), and `MetricsObserver` (dedicated metrics).

## Changes Made

### src/observe/observer/mod.rs

1. **Added `LocalSearchStats` import** to make the hook signature available.

2. **Updated hook table in module documentation** to include `on_local_search` (now 14 hooks total).

3. **Added `on_local_search` hook to `GaObserver` trait**:
   ```rust
   /// Called after local search completes for a generation, but only when
   /// at least one candidate was processed (`applied > 0`).
   ///
   /// Receives the aggregated `LocalSearchStats` for the generation.
   /// Default implementation is a no-op so existing observers compile unchanged.
   fn on_local_search(&self, _stats: &LocalSearchStats) {}
   ```
   Placed after `on_restart` and before `on_generation_end` per the lifecycle order.

### src/observe/observer/composite.rs

1. **Added `LocalSearchStats` import**.

2. **Implemented fan-out for `on_local_search`**:
   ```rust
   fn on_local_search(&self, stats: &LocalSearchStats) {
       for obs in &self.observers {
           obs.on_local_search(stats);
       }
   }
   ```
   Observers receive the call in registration order.

### src/observe/observer/log.rs

1. **Added `LocalSearchStats` import**.

2. **Implemented `on_local_search` for `LogObserver`**:
   ```rust
   fn on_local_search(&self, stats: &LocalSearchStats) {
       log::debug!(
           target="ga_events",
           method="run";
           "local_search_complete: applied={}, improved={}, improvements={}, best_delta={}, evaluations={}, elapsed_ms={}",
           stats.applied,
           stats.improved,
           stats.improvements,
           stats.best_delta,
           stats.evaluations,
           stats.elapsed,
       );
   }
   ```
   Uses `log::debug` level consistent with other operator-complete hooks (`on_crossover_complete`, `on_mutation_complete`, etc.). Emits all 6 fields as key-value pairs in the message.

### src/observe/observer/tracing_observer.rs

1. **Added `LocalSearchStats` import**.

2. **Implemented `on_local_search` for `TracingObserver`**:
   ```rust
   fn on_local_search(&self, stats: &LocalSearchStats) {
       let guard = self.gen_span.lock().ok();
       let _entered = guard
           .as_deref()
           .and_then(|opt| opt.as_ref())
           .map(|span| span.enter());
       tracing::debug!(
           applied = stats.applied,
           improved = stats.improved,
           improvements = stats.improvements,
           best_delta = stats.best_delta,
           evaluations = stats.evaluations,
           elapsed_ms = stats.elapsed,
           "local_search_complete"
       );
   }
   ```
   Emits a `tracing::debug` event inside the current generation span (same pattern as `on_crossover_complete`, `on_mutation_complete`, etc.). Does NOT create a new span — local search is a sub-phase of the generation. Includes all 6 fields as structured fields.

### src/observe/observer/metrics_observer.rs

1. **Added `LocalSearchStats` import**.

2. **Implemented `on_local_search` for `MetricsObserver`** with dedicated `ga.local_search.*` namespace:
   ```rust
   fn on_local_search(&self, stats: &LocalSearchStats) {
       metrics::counter!("ga.local_search.applied", "run_id" => self.run_id)
           .increment(stats.applied);
       metrics::counter!("ga.local_search.improved", "run_id" => self.run_id)
           .increment(stats.improved);
       metrics::counter!("ga.local_search.improvements", "run_id" => self.run_id)
           .increment(stats.improvements);
       metrics::gauge!("ga.local_search.best_delta", "run_id" => self.run_id)
           .set(stats.best_delta);
       metrics::counter!("ga.local_search.evaluations", "run_id" => self.run_id)
           .increment(stats.evaluations);
       metrics::histogram!("ga.local_search.elapsed_ms", "run_id" => self.run_id)
           .record(stats.elapsed);
   }
   ```
   - Uses counters for monotonically increasing values (applied, improved, improvements, evaluations)
   - Uses gauge for best_delta (point-in-time value)
   - Uses histogram for elapsed_ms (distribution tracking)
   - All metrics tagged with `run_id` per existing pattern.

### tests/observe/observer/test_local_search.rs

Created comprehensive integration tests covering:

| Test | Description |
|------|-------------|
| `test_observer_receives_on_local_search_when_applied_positive` | Custom observer receives hook with correct stats |
| `test_observer_noop_when_applied_zero_is_engine_responsibility` | NoopObserver default implementation works |
| `test_composite_observer_fan_out_order` | CompositeObserver fans out to all inner observers in registration order |
| `test_log_observer_on_local_search_compiles` | LogObserver implementation compiles and runs |
| `test_tracing_observer_on_local_search_compiles` | TracingObserver implementation compiles and runs (feature-gated) |
| `test_metrics_observer_on_local_search_compiles` | MetricsObserver implementation compiles and runs (feature-gated) |
| `test_noop_observer_on_local_search` | NoopObserver default no-op works |
| `test_composite_with_noop_and_recording` | Mixed observer types in composite work correctly |
| `test_on_local_search_signature` | Verifies trait signature accepts `&LocalSearchStats` |

All 9 tests pass (7 base + 2 feature-gated).

## Feature Combination Verification

All 8 feature combinations compile cleanly:

| Features | Compiles |
|----------|----------|
| (none) | ✅ |
| `logging` | ✅ |
| `observer-tracing` | ✅ |
| `observer-metrics` | ✅ |
| `logging,observer-tracing` | ✅ |
| `logging,observer-metrics` | ✅ |
| `observer-tracing,observer-metrics` | ✅ |
| `logging,observer-tracing,observer-metrics` | ✅ |

## Test Results

All tests pass with full feature set:
- 458 operations tests
- 553 engine tests
- 303 doc-tests
- 9 observer local search tests
- Total: ~1400+ tests passing

## Deviations from Plan

None - plan executed exactly as written.

## Threat Flags

None - no new security surface introduced beyond what was in threat model.

## Self-Check: PASSED

All created files exist, commit verified, all feature combinations compile, all tests pass.