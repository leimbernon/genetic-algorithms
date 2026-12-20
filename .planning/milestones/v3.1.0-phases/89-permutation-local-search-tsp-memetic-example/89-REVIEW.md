---
phase: 89-permutation-local-search-tsp-memetic-example
reviewed: 2026-12-14T00:00:00Z
depth: standard
files_reviewed: 28
files_reviewed_list:
  - .github/workflows/examples-smoke.yml
  - Cargo.toml
  - benches/local_search.rs
  - examples/tsp_local_search.rs
  - src/engines/ga/memetic.rs
  - src/engines/ga/mod.rs
  - src/observe/observer/log.rs
  - src/observe/observer/metrics_observer.rs
  - src/observe/observer/tracing_observer.rs
  - src/operations.rs
  - src/operations/local_search.rs
  - src/operations/local_search/adapter.rs
  - src/operations/local_search/context.rs
  - src/operations/local_search/neighbourhood.rs
  - src/operations/local_search/permutation_hill_climbing.rs
  - src/operations/local_search/simulated_annealing.rs
  - src/stats.rs
  - src/traits/operator_compat.rs
  - src/traits/operators.rs
  - src/types/chromosomes/unique.rs
  - src/validators/generic_validator.rs
  - tests/engines/local_search.rs
  - tests/engines/test_local_search_stats.rs
  - tests/engines/test_tsp_memetic.rs
  - tests/observe/observer/test_local_search.rs
  - tests/observe/visualization/test_visualization.rs
  - tests/operations/test_local_search.rs
  - tests/test_engines.rs
findings:
  critical: 0
  warning: 2
  info: 4
  total: 6
  necessity: 0
status: issues_found
---

# Phase 89: Code Review Report

**Reviewed:** 2026-12-14
**Depth:** standard
**Files Reviewed:** 28
**Status:** issues_found

## Summary

I reviewed the diff against `9a7bd60` for the permutation local-search phase. It adds the reorder-only neighbourhood moves, `PermutationHillClimbing`, `SimulatedAnnealing`, the `MoveDelta` hook, the `requires_permutation` and `is_permutation_encoding` build-time guards, the `delta_evaluations` stat, the TSP example, and the bench. I also read the `memetic.rs` wiring, the observers, and the validators.

I traced the core logic by hand and found no crashes, data-loss paths or security issues:

- Move decode, apply and undo are exact inverses. `pair_at` and the Insertion decode are bijections.
- `ScanOrder` visits every index once and its wrap arithmetic cannot overflow.
- The hill-climb accept/undo bookkeeping is balanced for both the hooked and the non-hooked paths. In `BestImprovement`, probes never leave the DNA modified.
- SA returns the best solution seen. Non-finite candidates are never accepted.
- `finish_after_delta` always re-verifies with the real fitness function and restores the start DNA when the result is not strictly better, so a wrong hook cannot leave a stale or worse stored fitness.
- Penalty gating works: `penalised` is carried in `StepContext`, and the hook is bypassed when penalties are active.
- WASM gating of `Instant` in `refine_offspring` is correct. The new code adds no unconditional `par_iter` and no unconditional `Instant::now`.
- The `reverse_delta` hook in the example and bench is mathematically correct, including the `i==0 && j==n-1` and `a==d` edge cases.

The remaining issues are a documentation error in the example, a stop-rule interaction that can end a search before a local optimum, and a few low-severity robustness and test-quality points.

No necessity findings. The `necessity-review.md` rubric was read.

## Warnings

### WR-01: Example documentation states the wrong default neighbourhood

**File:** `examples/tsp_local_search.rs:30-31`
**Issue:** The module docs say `PermutationHillClimbing` runs "with its default configuration (swap neighbourhood, first improvement)". `PermutationHillClimbingConfig::default()` uses `PermutationNeighbourhood::TwoOpt` (`permutation_hill_climbing.rs:142`, documented at `:49`, asserted in the doctest at `:96`). The example is the user-facing showcase for this phase and is the likely source readers copy from. It misdescribes the algorithm being compared against SA, whose docs correctly say 2-opt. A reader will conclude that HC and SA used different neighbourhoods when they did not.
**Fix:**
```text
2. `PermutationHillClimbing` with its default configuration (2-opt neighbourhood, first
   improvement). Every candidate move is a full fitness evaluation.
```

### WR-02: `max_no_improve` can end a search before a local optimum, which contradicts the documented pass semantics

**File:** `src/operations/local_search/permutation_hill_climbing.rs:287-291, 403-441` (documented at `:37-42, :71-76`)
**Issue:** `halted()` stops on `no_improve >= max_no_improve`, and the default is `500`. A neighbourhood pass has `n(n-1)/2` moves (`Swap`, `TwoOpt`) or `n(n-1)` moves (`Insertion`). For the default `TwoOpt` this exceeds 500 once `n >= 33`; the example uses `n = 40`, which gives 780 moves.

- In `BestImprovement { sample_size: None }` the docs say each pass "evaluates the whole neighbourhood". It does not. If the first 500 randomly ordered probes contain no improving move, the pass returns `(0, halted = true)` and the whole search ends. This happens even when an improving move sits in the unscanned remainder. Near a local optimum with few improving moves the premature stop is likely: with a single improving move among 780, the chance that it falls outside the first 500 probes is about 36%.
- `FirstImprovement` has the same effect. The documented stop reason "a whole pass without an improving move (a true local optimum)" is unreachable for large `n`. The search stops on patience, not on optimality.
- The behaviour is stated as a stop rule, but it interacts badly with `BestImprovement`. The result is silently weaker local search, with no signal to the caller that a pass was cut short.

**Fix:** Pick one of these:
1. Do not apply the `no_improve` patience check inside a single `BestImprovement` full-neighbourhood pass. Count patience per pass, or only for sampled passes.
2. Scale the default: `max_no_improve: usize::MAX`, or derive it from the neighbourhood size.
3. At minimum, document on `BestImprovement { sample_size: None }` and on `max_no_improve` that a pass can be cut short when the neighbourhood is larger than `max_no_improve`, and that "true local optimum" is guaranteed only if `max_no_improve >= move_count`.

## Info

### IN-01: `move_count` / `pair_at` / `decode_move` use unchecked `usize` arithmetic that overflows on 32-bit targets

**File:** `src/operations/local_search/neighbourhood.rs:95-102`
**Issue:** `n * (n - 1)` for `Insertion` overflows a 32-bit `usize` at `n >= 65_537`. `n * (n - 1) / 2` for `Swap` and `TwoOpt` overflows at `n >= 92_683`. `wasm32-unknown-unknown` is a mandatory target for this crate. The overflow panics in debug builds and wraps in release. A wrapped count makes `random_range(0..count)` and `decode_move` produce wrong or out-of-range indices (`decode_move` only has a `debug_assert`). The sizes are unrealistic for permutation local search, whose decode is O(n) per move, so the severity is low. It remains an unguarded precondition on a supported target.
**Fix:** Use `checked_mul` / saturating arithmetic in `move_count` and treat overflow as "no moves". Alternatively, document a maximum DNA length.

### IN-02: `LocalSearch::PermutationHillClimbing` docs mention `or-opt`, which is not implemented

**File:** `src/operations/local_search.rs:63`
**Issue:** The variant docs say "reorder-only moves (swap, 2-opt, or-opt)". The neighbourhoods are `Swap`, `Insertion` (single-gene remove-and-reinsert) and `TwoOpt`. Or-opt normally means moving a segment of 1-3 cities. The `Insertion` neighbourhood is only the 1-city case.
**Fix:** Say "swap, insertion, 2-opt (segment reversal)".

### IN-03: The TSP memetic tests retry up to 10 seeds and rely on unseeded global RNG for initialization

**File:** `tests/engines/test_tsp_memetic.rs:146-170, 34`
**Issue:** `compare()` returns on the first seed where the memetic GA beats the plain GA and fails only after 10 misses. This passes when memetic wins by chance on any seed, so it is a weak regression signal. A real regression that halves the benefit would still pass. The initialization function `unique_random_initialization` draws from the global RNG. The tests call `with_rng_seed` only and never `rng::set_seed`, and other tests in the same binary can reseed or advance the global counter concurrently. Per-seed outcomes are therefore not reproducible, so the "seed N" diagnostics in the failure message may not reproduce.
**Fix:** Make the claim deterministic and stronger. Call `rng::set_seed(Some(seed))` before each run and serialize it with the other global-RNG tests. Or compare a mean over seeds, or assert a margin, for example `mem < plain * 0.95` on average across seeds.

### IN-04: Deadline tests construct `Instant::now() - Duration`, which can panic on a freshly booted host

**File:** `tests/operations/test_local_search.rs:951, 1484, 2006`
**Issue:** `Instant::now() - Duration::from_secs(1)` panics on platforms where the monotonic clock origin is less than 1 s ago, such as a just-booted CI VM or container, because `Instant` subtraction is not saturating there. The risk is rare but it makes the tests environment-dependent.
**Fix:** Use `Instant::now().checked_sub(Duration::from_secs(1)).unwrap_or_else(Instant::now)`. A deadline equal to `now` already counts as expired in `ctx.expired()` (`>=`).

---

_Reviewed: 2026-12-14_
_Reviewer: Claude (gsd-code-reviewer)_
_Depth: standard_
