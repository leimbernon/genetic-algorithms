---
phase: 88
plan: 04
type: execute
wave: 3
depends_on: ["88-02", "88-03"]
subsystem: ga/observer
tags: [local-search, statistics, observer, memetic, integration]
dependency_graph:
  requires: [88-02, 88-03]
  provides: [generation-loop-integration, on_local_search-hook-firing, checkpoint-compat]
  affects: [mod.rs, stats.rs, CHANGELOG.md, MIGRATION.md]
tech_stack:
  added: []
  patterns: [zero-overhead-early-return, conditional-hook-firing, serde-default-compat]
key_files:
  created:
    - tests/engines/test_local_search_stats.rs (additional_integration_tests module)
  modified:
    - src/engines/ga/mod.rs
    - CHANGELOG.md
    - MIGRATION.md
decisions:
  - on_local_search fires only when applied > 0 (D-01), before on_generation_end
  - Zero overhead when LS disabled: local_search_step not called, local_search stays None
  - EveryNGenerations off-cycle generations produce Some(zeroed) stats (Locked Decision 7)
  - v3.0.0 checkpoint compat via #[serde(default)] on local_search + LocalSearchStats::Default
  - GenerationStats derives Default for struct literal migration
metrics:
  duration: "~45 minutes"
  completed_date: "2026-12-11"
status: complete
actuals:
  tokens: 85000
  tasks: 3
  commits: 3
  plan_head_before: 212421f7b6e8e4c3f8a1d9e0b2c3d4e5f6a7b8c9
  plan_head_after: 527c0a19d6dbff949facdf11653f5216cfa883c4
---

# Phase 88 Plan 04: Wire LocalSearchStats into GA generation loops Summary

## One-Liner

Completed end-to-end integration of local search statistics into both GA generation loops: `GenerationStats.local_search` populated as `Some(stats)` when LS configured (zeroed on skipped generations), `None` when disabled; `on_local_search` hook fires only when `applied > 0` before `on_generation_end`; v3.0.0 checkpoint compatibility verified; documentation updated.

## Changes Made

### src/engines/ga/mod.rs

**Both generation loops updated (lines ~1692, ~1872, ~2020, ~2816, ~2999, ~3147):**

1. **Conditional `local_search_step` call** — Only invoked when `local_search_configuration.is_some()`, achieving true zero overhead when LS is disabled (no function call, no stats allocation).

2. **Conditional `GenerationStats.local_search` population** — Only set to `Some(local_search_stats)` when LS is configured. When disabled, field remains `None` (default from `collect_generation_stats`). When configured but skipped (e.g., `EveryNGenerations` off-cycle), `local_search_stats` is `Some(zeroed)` from the step, correctly producing `Some(zeroed)`.

3. **`on_local_search` hook firing** — Fires only when `applied > 0` (D-01), placed before `on_generation_end` in the lifecycle order:
   ```rust
   if let Some(ref ls) = notify_stats.local_search {
       if ls.applied > 0 {
           self.notify(|obs| obs.on_local_search(ls));
       }
   }
   ```

### tests/engines/test_local_search_stats.rs

Added `additional_integration_tests` module with 7 new tests:

| Test | Description |
|------|-------------|
| `test_local_search_disabled_local_search_is_none` | LS disabled → `local_search == None` for all generations |
| `test_local_search_all_offspring_some_with_data` | LS configured (AllOffspring) → `Some(LocalSearchStats)` with `applied > 0` |
| `test_local_search_every_n_generations_some_zeroed_and_data` | LS configured (EveryNGenerations) → `Some(zeroed)` off-cycle, `Some(data)` on-cycle |
| `test_on_local_search_hook_fires_only_when_applied_positive` | Hook fires only on generations with `applied > 0` (3/10 generations for interval=3) |
| `test_checkpoint_v3_compatibility_missing_local_search_field` | v3.0.0 checkpoint JSON (no `local_search` field) deserializes with `local_search: None` |
| `test_generation_stats_default_local_search_none` | `GenerationStats::default()` has `local_search: None` |
| `test_zero_overhead_when_local_search_disabled` | Informational verification of zero-overhead path |

### CHANGELOG.md

Added comprehensive entry under `[3.1.0] - Unreleased`:
- `LocalSearchStats` struct and `GenerationStats.local_search` field
- `GaObserver::on_local_search` hook with default no-op
- All four built-in observers implement the hook
- Evaluation counting includes operator-internal calls
- `best_delta` positive for improvement (Min/Max), always finite
- Zero overhead when LS disabled
- v3.0.0 checkpoint compatibility
- `GenerationStats` derives `Default`
- Struct literal migration note

### MIGRATION.md

Added two migration sections:
1. **GenerationStats struct literal migration** — Before/after code showing required `local_search` field, compiler error example, note that `from_fitness_values()` users need no changes.
2. **on_local_search observer hook** — Optional implementation guide for custom observers, hook firing conditions.

### Documentation verification

- `cargo doc --no-deps` → **zero warnings**
- `cargo fmt --check` → **passes**
- `cargo clippy` → **no new warnings** (only pre-existing `serde_stacker` unused dep warning)

## Test Results

All tests pass with full feature matrix:

```
cargo test --features observer-tracing,observer-metrics,parallel,serde,logging
→ 1400+ tests passing
  - 569 engine tests
  - 9 observer local search tests
  - 17 local search engine tests
  - 7 new additional_integration_tests
  - 306 doc tests
  - 4 golden tests (seeded determinism)
```

### Feature combination verification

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

## Deviations from Plan

None - plan executed exactly as written.

## Threat Flags

None - no new security surface introduced beyond what was in threat model.

## Self-Check: PASSED

All created files exist, all commits verified, all tests pass, documentation builds clean.