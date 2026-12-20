---
phase: 89-permutation-local-search-tsp-memetic-example
plan: 04
type: execute
wave: 3
depends_on: ["89-02", "89-03"]
subsystem: operations/local_search
tags: [local-search, delta-evaluation, hill-climbing, simulated-annealing, hook]
requirements: [PLS-04, PLS-03]
dependency_graph:
  requires: [89-02, 89-03]
  provides:
    - "operations::MoveDelta<G> trait (+ closure blanket impl)"
    - "PermutationHillClimbing::with_delta / has_delta"
    - "SimulatedAnnealing::with_delta / has_delta"
    - "evaluate_move hook path with penalty bypass and delta counting"
    - "finish_after_delta (D-03 final re-evaluation and restore-start)"
  affects: [89-05, 89-06, 89-07]
tech_stack:
  added: []
  patterns:
    - "Option<Arc<dyn MoveDelta<G>>> replaces the PhantomData marker on both operator structs"
    - "start-state snapshot taken only when a hook is usable (hook set and no penalties)"
    - "delta use detected as ctx.delta_evaluations() growing during the call"
key_files:
  created: []
  modified:
    - src/operations/local_search/neighbourhood.rs
    - src/operations/local_search/permutation_hill_climbing.rs
    - src/operations/local_search/simulated_annealing.rs
    - src/operations.rs
    - tests/operations/test_local_search.rs
decisions:
  - "MoveDelta<G>: Send + Sync with fn delta(&self, dna: &[G], mv: PermutationMove) -> Option<f64>; dna is the current unmodified DNA, Some(d) is new - old in the fitness function's units and sign, None means evaluate fully"
  - "Counting rule: only hook calls that return Some are counted (ctx.count_delta_evaluations(1)); a None is followed by a full evaluation counted in evaluations, so a move is never counted twice"
  - "evaluate_move returns a crate-private MoveEvaluation { candidate, applied }; the planned used_delta field was dropped because it is exactly !applied and would be an unread field (dead_code)"
  - "D-03 applies when ctx.delta_evaluations() grew during the call: one fitness_fn call on the final DNA is stored, and the start DNA and fitness are restored when that value is not strictly better than the start; the returned improvement count is then 0"
  - "NaN and infinite deltas give a non-finite candidate, which both operators already refuse to accept"
metrics:
  duration: "~30 minutes"
  completed_date: "2026-12-14"
status: complete
actuals:
  tokens: 11500
  tasks: 2
  commits: 1
  plan_head_before: 55b6f59bb04241a150cae9a4418cd5275914b073
  plan_head_after: 406cb6a
---

# Phase 89 Plan 04: Delta-evaluation hook for permutation local search Summary

`PermutationHillClimbing` and `SimulatedAnnealing` accept an optional `MoveDelta` hook through `with_delta(Arc<..>)`. The hook scores a move in O(1) from the unmodified DNA. It is bypassed while penalties are active, falls back to full evaluation on `None`, and is always followed by one verifying full evaluation, so a stored fitness stays exact even with a wrong hook.

## Final contract

```rust
pub trait MoveDelta<G>: Send + Sync {
    fn delta(&self, dna: &[G], mv: PermutationMove) -> Option<f64>;
}
impl<G, F> MoveDelta<G> for F
where F: Fn(&[G], PermutationMove) -> Option<f64> + Send + Sync { .. }
```

- `dna`: current DNA before the move. `Some(new_fitness - old_fitness)` in the fitness function's own units and sign; operators apply Minimization/Maximization themselves. `None`: evaluate fully.
- Re-exported as `operations::MoveDelta` (src/operations.rs). `src/operations/local_search.rs` was not edited (owned by 89-05).
- Counting rule: only calls that return `Some` count, via `ctx.count_delta_evaluations(1)`, and surface as `LocalSearchStats.delta_evaluations`. A `None` is followed by a full evaluation counted in `evaluations`.

## What was built

- **neighbourhood.rs**: `MoveDelta` trait with rustdoc contract and a closure example, `MoveEvaluation`, `evaluate_move(individual, mv, current, fitness_fn, hook, ctx)`, `hook_usable`, `finish_after_delta`.
- **permutation_hill_climbing.rs**: `delta` field replaces `PhantomData`; `with_delta`, `has_delta`; Debug prints `has_delta`; `Climb` carries the hook; a delta-evaluated move is applied on acceptance and never undone, an applied one is undone on rejection; best-improvement re-applies the best move after the pass (probes leave the DNA unchanged).
- **simulated_annealing.rs**: same field and methods; hook passed through calibration and the annealing loop.
- **Config-level impls** (`PermutationHillClimbingConfig`, `SimulatedAnnealingConfig`) pass `None` as the hook.
- **Tests (8, `delta_hook_*`)**: exact Swap hook inside a Ga with `delta_evaluations > 0`; direct-call equality with the no-hook run and a drop in full calls (exactly 1 verifying call); SA with an exact Reverse hook on a circle tour; always-None equals no hook for both operators; penalty bypass at operator and Ga level (hook counter stays 0); lying hook (`Some(-1000.0)`) keeps fitness current and never worse; NaN and negative-infinity hooks are never accepted.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 3 - Blocking] Dropped `MoveEvaluation.used_delta`**
- **Found during:** Task 1 build
- **Issue:** the field equals `!applied` and nothing reads it; an unread field fails clippy under dead_code.
- **Fix:** kept `candidate` and `applied`; delta use is detected from the context counter growing.
- **Files modified:** src/operations/local_search/neighbourhood.rs

### Process deviation

Both tasks landed in one commit (`406cb6a`) instead of one per task: the SA signature change in Task 1 and the SA hook in Task 2 touch the same functions, and the tests share one file, so a clean split was not practical.

## Verification

- `cargo test` and `cargo test --features serde`: all pass (the 8 new tests, the 89-01/89-02 `permutation_hc` / `simulated_annealing` tests, and the new `MoveDelta` doctest).
- `cargo clippy --all-targets` and `--features serde`: no warnings in touched files. Remaining warnings are in untouched test files (`tests/engines/test_local_search_stats.rs`, `tests/observe/...`), pre-existing.
- `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps`: clean.
- `cargo check --target wasm32-unknown-unknown`: **not run**, the `wasm32-unknown-unknown` target is not installed in this environment (E0463 on `core`). The new code uses no `Instant`, no rayon and no new dependency. CI (`wasm-check.yml`) will confirm.
- `cargo fmt` also reformatted `tests/engines/test_local_search_stats.rs` (pre-existing drift); that change was reverted and is not part of the commit.

## Flagged assumption (PLS-04)

A panicking user hook propagates like a panicking fitness function and is not caught (documented in the `MoveDelta` rustdoc). Reviewer should confirm at verify time.

## Known Stubs

None.

## Threat Flags

None. T-89-14, T-89-15 and T-89-16 are mitigated and tested; T-89-17 is accepted and documented.

## Self-Check: PASSED

- FOUND: src/operations/local_search/neighbourhood.rs (`pub trait MoveDelta`)
- FOUND: `pub fn with_delta` in both operator files
- FOUND: commit 406cb6a
- 8 `fn delta_hook_` tests present and passing
