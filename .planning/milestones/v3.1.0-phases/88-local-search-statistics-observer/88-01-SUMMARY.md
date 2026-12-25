---
phase: 88
plan: 01
type: execute
subsystem: stats
tags: [local-search, statistics, types, foundation]
dependency_graph:
  requires: []
  provides: [LocalSearchStats, GenerationStats.local_search, Default-derives]
  affects: [stats.rs, hill_climb/engine.rs, permutate/engine.rs, ga/mod.rs]
tech_stack:
  added: []
  patterns: [serde-default-field, Default-derive, struct-literal-update]
key_files:
  created:
    - tests/engines/test_local_search_stats.rs (unit tests)
  modified:
    - src/stats.rs
    - src/engines/hill_climb/engine.rs
    - src/engines/permutate/engine.rs
    - src/engines/ga/mod.rs
decisions:
  - LocalSearchStats defined with 6 fields in requirements order: applied, improved, improvements, best_delta, evaluations, elapsed (D-04, D-05)
  - All fields annotated with #[serde(default)] for forward compatibility
  - GenerationStats.local_search: Option<LocalSearchStats> with #[serde(default)] for v3.0.0 checkpoint compatibility (LSS-05)
  - Both LocalSearchStats and GenerationStats derive Default (D-06, LSS-05)
  - All 4 in-repo GenerationStats construction sites updated with local_search: None (D-07)
  - from_fitness_values returns local_search: None in both empty and normal paths
metrics:
  duration: "~20 minutes"
  completed_date: "2026-12-11"
status: complete
actuals:
  tokens: 45000
  tasks: 3
  commits: 2
plan_head_before: 7b610213a0e2ee7f1c58170267d08dfc37b954ea
plan_head_after: 7b610213a0e2ee7f1c58170267d08dfc37b954ea
---

# Phase 88 Plan 01: LocalSearchStats Foundation Types and Struct Literals Summary

## One-Liner

Created `LocalSearchStats` struct in `src/stats.rs`, added `local_search: Option<LocalSearchStats>` field to `GenerationStats`, derived `Default` for both, and updated all 4 in-repo `GenerationStats` construction sites — establishing the statistics data structure and serialization compatibility for Phase 88.

## Changes Made

### src/stats.rs

1. **Added `LocalSearchStats` struct** with fields in requirements order:
   - `applied: u64` — number of offspring candidates that received local search
   - `improved: u64` — number of candidates whose fitness improved
   - `improvements: u64` — total individual improvements across candidates
   - `best_delta: f64` — best fitness delta (positive = improvement, always finite)
   - `evaluations: u64` — fitness evaluations consumed by local search
   - `elapsed: f64` — wall-clock time in milliseconds (D-05)

2. **Derives**: `Debug, Clone, Default, PartialEq` + `#[cfg_attr(feature="serde", derive(Serialize, Deserialize))]`

3. **Serde attributes**: Every field annotated with `#[cfg_attr(feature="serde", serde(default))]` for forward compatibility

4. **Extended `GenerationStats`**:
   - Added `local_search: Option<LocalSearchStats>` field with `#[serde(default)]` (LSS-05 checkpoint compat)
   - Added `#[derive(Default)]` to GenerationStats (required for LSS-05)
   - Updated `from_fitness_values` to include `local_search: None` in both empty-slice and normal return paths

5. **Documentation**: Added doc-comment with examples matching RESEARCH.md code example

### src/engines/hill_climb/engine.rs

- Updated `GenerationStats` struct literal (around line 147) to include `local_search: None` (D-07)

### src/engines/permutate/engine.rs

- Updated `GenerationStats` struct literal (around line 118) to include `local_search: None` (D-07)

### src/engines/ga/mod.rs

- Verified no direct `GenerationStats { ... }` struct literals exist — both run loops use `collect_generation_stats` which calls `from_fitness_values` (already updated)

### tests/engines/test_local_search_stats.rs

Created test file with 9 tests:
- `test_local_search_stats_default_all_zero` — all fields zero
- `test_generation_stats_default_compiles` — compiles, zeroed, local_search=None
- `test_generation_stats_from_fitness_values_local_search_none` — returns None
- `test_generation_stats_from_fitness_values_empty_local_search_none` — empty slice returns None
- **Serde tests** (require `serde` feature):
  - `test_local_search_stats_serde_roundtrip` — full round-trip with all fields
  - `test_local_search_stats_serde_default_fields` — empty JSON deserializes to defaults
  - `test_generation_stats_serde_roundtrip_with_local_search` — Some(LocalSearchStats)
  - `test_generation_stats_serde_roundtrip_local_search_none` — None
  - `test_generation_stats_serde_missing_local_search_field` — v3.0.0 JSON without field deserializes to None

## Test Results

```
cargo test --test test_engines -- local_search_stats
# 9 passed (4 without serde, 5 with serde)

cargo check --features serde
# Passes cleanly
```

## Deviations from Plan

None - plan executed exactly as written.

## Threat Flags

None - no new security surface beyond threat model (T-88-01 mitigated by serde(default)).

## Self-Check: PASSED

All created files exist, all commits verified.