---
phase: 89-permutation-local-search-tsp-memetic-example
plan: 02
type: execute
wave: 2
depends_on: ["89-01"]
subsystem: operations/local_search
tags: [local-search, memetic, permutation, simulated-annealing, tsp]
requirements: [PLS-02, PLS-03]
dependency_graph:
  requires: [89-01]
  provides:
    - SimulatedAnnealing / SimulatedAnnealingConfig (Swap / Insertion / TwoOpt / Mixed)
    - scale-free auto-calibrated initial temperature (target acceptance 0.4)
    - budget-derived geometric cooling with explicit overrides
  affects: [89-04, 89-05, 89-06]
tech_stack:
  added: []
  patterns:
    - Metropolis acceptance through the single gain() direction helper
    - best-so-far snapshot (allocated once, refreshed on strict best)
    - RNG-only randomness and ctx.expired() polling every 8 steps (calibration included)
key_files:
  created:
    - src/operations/local_search/simulated_annealing.rs
  modified:
    - src/operations/local_search.rs
    - src/operations.rs
    - tests/operations/test_local_search.rs
decisions:
  - "Defaults shipped (89-06 may retune): neighbourhood TwoOpt, max_iterations 1000, initial_temperature None (calibrate), target_acceptance 0.4, calibration_samples 30, final_temperature_ratio 0.01, cooling_rate None (derived)"
  - "T0 = mean uphill loss / -ln(target_acceptance); falls back to 1e-3 * max(|fitness|, 1) when no uphill move is sampled or the estimate is not finite/positive"
  - "alpha = final_temperature_ratio^(1/max_iterations) unless cooling_rate is Some; the config stays Copy"
  - "max_iterations counts annealing proposals only; calibration samples and a non-finite baseline evaluation are extra evaluations"
  - "The return value is the number of new-best events, so Ok(0) means the stored result equals the input; a walk that ends away from the best restores the best snapshot and its fitness"
  - "A zero-gain move is accepted (exp(0) = 1), so the walk can drift across plateaus; best-so-far keeps the result no worse than the input"
  - "The uniform draw is made for every finite candidate (also improving ones) so the RNG stream consumption does not depend on the outcome of a comparison"
metrics:
  duration: "~25 minutes"
  completed_date: "2026-12-14"
status: complete
actuals:
  tokens: 11800
  tasks: 2
  commits: 3
  plan_head_before: 807d6a3e09cb4b8e43068c4620007ec875e6cecf
  plan_head_after: 835d3c6d0a4e41415f7070754f24857231dd301d
---

# Phase 89 Plan 02: SimulatedAnnealing Summary

Built-in permutation simulated annealer for `UniqueChromosome`: geometric cooling with a budget-derived rate, `exp(gain / T)` acceptance through the shared `gain()` helper, a chi0-calibrated scale-free initial temperature, best-so-far return, and the same validity / deadline / tiny-n guarantees as hill climbing.

## What was built

- **`simulated_annealing.rs`**: `SimulatedAnnealingConfig` (Copy, serde under the feature, `Default`, `validate()`), `SimulatedAnnealing<G>` (`new`, `config`, manual `Clone` / `Debug`, `PhantomData<fn() -> G>`), one private `anneal` driver behind both `ChromosomeLocalSearch` impls (config and struct), both returning `requires_permutation() == true`. Pure crate-private helpers `initial_temperature_from_losses`, `fallback_temperature`, `derived_cooling_rate`, `accept`, plus `calibrate` and `propose` (uniform random kind for `Mixed`, D-08).
- **Re-exports** in `src/operations/local_search.rs` and `src/operations.rs`.
- **Tests**: 5 in-file helper unit tests and 11 `simulated_annealing_*` integration tests (tracer plus 10 guarantee tests).

## Defaults shipped

`TwoOpt`, `max_iterations = 1000`, `initial_temperature = None`, `target_acceptance = 0.4`, `calibration_samples = 30`, `final_temperature_ratio = 0.01`, `cooling_rate = None`. Plan 89-06 may retune them from benchmark data.

## TDD / execution record

Task 1 was the tracer: the full driver plus `simulated_annealing_improves_tour_inside_ga` ran inside a real memetic `Ga` (`improved > 0`) before the guarantee tests were added.

Task 2 wrote the guarantee tests against the Task 1 driver. They all passed on first run, so **no driver defect was found or fixed in Task 2** and there was no RED commit. To check that the tests bite, two mutations were applied and reverted: skipping the best-snapshot restore made `simulated_annealing_returns_best_seen` fail, and inverting the gain sign in the acceptance call made `simulated_annealing_explicit_temperature_and_cooling_override` fail (the greedy-versus-walk comparison). Source was restored and the tree was clean afterwards.

Tests worth noting:
- `returns_best_seen` runs a near random walk (`T0 = 1e6`, `alpha = 0.999999`) and asserts the final fitness is bitwise the minimum of every value the fitness fn returned. It is exact, not statistical: a rejected candidate is always worse than the current state, hence worse than best.
- `mixed_uses_all_move_types` classifies each proposal by diffing successive DNAs (swap-like, reversal, insertion) and requires all three over 200 proposals on n = 8.
- `stops_at_deadline_in_calibration_and_annealing` uses a 1 ms fitness and a 30 ms deadline with `calibration_samples = 1_000_000`, so a driver that ignored the deadline in calibration would run for ~17 minutes.
- Mirrored, idempotency and 1-vs-4-thread tests seed through `make_rng_stream`.

## Verification

- `cargo test --test test_operations simulated_annealing`: 11 passed.
- `cargo test --lib simulated_annealing`: 5 passed.
- `cargo test --test test_operations local_search`: 42 passed (no regression in 89-01 or earlier tests).
- `cargo test`: all pass. `cargo test --features serde`: one failure, `engines::test_f32_engines::f32_converge_eda`, which passes when rerun alone (flaky, unrelated; see Deferred Issues).
- `cargo clippy --all-targets`: nothing reported for the new files (pre-existing warnings in unrelated test files remain).
- `cargo doc --no-deps`: zero warnings (one redundant-link warning from this plan was fixed in `835d3c6`).
- `cargo check --target wasm32-unknown-unknown` with the rustup toolchain (RESEARCH Pitfall 11): clean.
- Acceptance greps: no `Instant::now`, no `make_rng()` in the operator; `gain(` used; two `requires_permutation` overrides; no `is_multiple_of` / `is_none_or` / `is_sorted`.

## Deviations from Plan

None - plan executed as written. One small addition: a `stops_at_deadline_in_calibration_and_annealing` test beyond the plan's list, to cover the "also during calibration" truth with a mid-run deadline (the plan's past-deadline test only covers the start).

## Deferred Issues

- `engines::test_f32_engines::f32_converge_eda` failed once in a full `cargo test --features serde` run and passed when rerun alone. It is an EDA f32 convergence test unrelated to local search (probably a seed race on the global RNG). Out of scope; logged in `deferred-items.md`.

## Known Stubs

None.

## Threat Flags

None. No new network, auth or file surface. T-89-06..T-89-09 mitigations are implemented and tested (every comparison through `gain()`, `validate()` range checks before any evaluation, finite-only acceptance with best updated via `ctx.is_better`, `ctx.expired()` polled every 8 samples and proposals).

## Self-Check: PASSED

- FOUND: src/operations/local_search/simulated_annealing.rs
- FOUND commits: 0c99ea3, a59d4ee, 835d3c6
