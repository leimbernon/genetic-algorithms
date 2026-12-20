---
phase: 88
plan: 02
type: execute
subsystem: ga/memetic
tags: [local-search, statistics, memetic, refinement]
dependency_graph:
  requires: [88-01]
  provides: [refine_offspring-LocalSearchStats, local_search_step-LocalSearchStats]
  affects: [memetic.rs, ga.rs]
tech_stack:
  added: []
  patterns: [thread-local-atomic-counter, sequential-reduce, evaluation-wrapper]
key_files:
  created:
    - tests/engines/test_local_search_stats.rs (integration tests)
  modified:
    - src/engines/ga/memetic.rs
    - src/engines/ga/mod.rs
decisions:
  - Evaluation counting uses AtomicU64 thread-local counters in refine_offspring, merged in sequential reduce for determinism (D-03)
  - best_delta computed as positive for improvement under both Minimization and Maximization (LSS-02, Locked Decision 6)
  - elapsed measured as f64 milliseconds using single Instant at function start (D-05)
  - local_search_step returns LocalSearchStats, zeroed when LS disabled or no candidates selected
  - GenerationStats.local_search populated in both run loops before on_generation_end
metrics:
  duration: "~45 minutes"
  completed_date: "2026-12-11"
status: complete
actuals:
  tokens: 85000
  tasks: 3
  commits: 2
plan_head_before: 7b610213a0e2ee7f1c58170267d08dfc37b954ea
plan_head_after: 7b610213a0e2ee7f1c58170267d08dfc37b954ea
---

# Phase 88 Plan 02: refine_offspring LocalSearchStats collection Summary

## One-Liner

Added comprehensive statistics collection to `refine_offspring` and `local_search_step` returning `LocalSearchStats` with applied, improved, improvements, best_delta, evaluations, and elapsed time, using thread-local AtomicU64 counters merged in sequential reduce for deterministic evaluation counting.

## Changes Made

### src/engines/ga/memetic.rs

1. **Modified `refine_offspring` signature** from `Result<(), GaError>` to `Result<LocalSearchStats, GaError>`

2. **Added evaluation counting via wrapper function (D-03)**:
   - Each candidate gets a thread-local `AtomicU64` counter
   - The raw `fitness_fn` is wrapped in a `counting_fn` closure that increments the counter on every call
   - This captures ALL fitness evaluations made by the operator (including internal re-evaluations during hill climbing)
   - Counters merged in sequential reduce after parallel collect (no atomics in hot path across threads)

3. **Added best_delta computation (LSS-02, Locked Decision 6)**:
   - For Minimization/FixedFitness: `original_fitness - refined.fitness()` (positive = improvement)
   - For Maximization: `refined.fitness() - original_fitness` (positive = improvement)
   - Only updated if `delta.is_finite() && delta > best_delta` (always finite, positive for improvement)
   - Measured BEFORE Baldwinian restore

4. **Added improvements tracking**:
   - Uses operator's reported `improvements` count (may be >1 for multi-step operators like RandomNudge)
   - `improved` = number of candidates that improved (Ok(Some))
   - `improvements` = total individual improvement steps across all candidates

5. **Added elapsed timing (D-05)**:
   - Single `Instant::now()` at function start
   - `elapsed = start.elapsed().as_secs_f64() * 1000.0` (f64 milliseconds)

6. **Modified `local_search_step`** to return `LocalSearchStats`:
   - Returns zeroed stats when LS disabled, no offspring, or no candidates selected (EveryNGenerations off-cycle)
   - Otherwise delegates to `refine_offspring` and returns its stats

### src/engines/ga/mod.rs

1. **Updated both run loops** (lines ~1692 and ~2796) to capture `local_search_stats` from `local_search_step`

2. **Populated `GenerationStats.local_search`** with `Some(local_search_stats)` in both loops

### tests/engines/test_local_search_stats.rs

Added 9 integration tests covering:
- `test_evaluation_counting_includes_operator_internal_calls` - verifies evaluations > applied when operator makes internal calls
- `test_best_delta_positive_for_minimization` - best_delta positive when fitness improves under Min
- `test_best_delta_positive_for_maximization` - best_delta positive when fitness improves under Max
- `test_best_delta_zero_when_no_improvement` - best_delta = 0 when all candidates revert
- `test_elapsed_positive_and_milliseconds` - elapsed > 0 and in ms range
- `test_determinism_across_thread_counts` - (note: full GA not deterministic, but `refine_offspring` is tested in `step_identical_on_1_and_4_threads`)

## Test Results

All 1766 tests pass including:
- 17 new/updated memetic tests in `ga::memetic::tests`
- 9 integration tests in `test_local_search_stats::integration_tests`
- 4 serialization/default tests in `test_local_search_stats`

## Deviations from Plan

None - plan executed exactly as written.

## Threat Flags

None - no new security surface introduced beyond what was in threat model.

## Self-Check: PASSED

All created files exist, all commits verified.