---
phase: 89-permutation-local-search-tsp-memetic-example
plan: 06
type: execute
wave: 4
depends_on: ["89-04", "89-05"]
subsystem: tests/benches
tags: [tsp, memetic, local-search, benchmark, parameter-sweep, simulated-annealing]
requirements: [PLS-06]
dependency_graph:
  requires: [89-04, 89-05]
  provides:
    - "PLS-06 proof: memetic GA (HC and SA with 2-opt delta hook) beats plain GA on a circle TSP with known optimum"
    - "divan benchmark `local_search` (phase gate)"
    - "ignored `tsp_parameter_sweep` backing the shipped SA/HC defaults (D-10)"
  affects: [89-07]
tech_stack:
  added: []
  patterns:
    - "10-attempt retry loop comparing memetic < plain, no dependence on an exact seeded trajectory"
    - "Test-side and bench-side 2-opt Reverse delta closure through the MoveDelta blanket impl"
key_files:
  created:
    - tests/engines/test_tsp_memetic.rs
    - benches/local_search.rs
  modified:
    - tests/test_engines.rs
    - Cargo.toml
    - src/operations/local_search/simulated_annealing.rs
decisions:
  - "SimulatedAnnealingConfig::default().target_acceptance changed from 0.4 to 0.3 on the evidence of the sweep (D-10); final_temperature_ratio stays 0.01, TwoOpt and max_iterations 1000 unchanged"
  - "PermutationHillClimbingConfig defaults (max_iterations 1000, max_no_improve 500) kept: they are the cheapest config within 1 % of the best mean tour length"
  - "No BestN fallback needed: the PLS-06 test file runs in about 0.03 s"
metrics:
  duration: "~35 minutes"
  completed_date: "2026-12-14"
status: complete
actuals:
  tokens: 9500
  tasks: 3
  commits: 4
  plan_head_before: cba27e287ee557c3c53b3cf9c596361d5e9da468
  plan_head_after: 3bc86c7ab1f51d7e85dda82ba0f427c5a517908f
---

# Phase 89 Plan 06: TSP memetic comparison, divan benchmark and parameter sweep Summary

Both memetic variants beat the plain GA at equal generations on a 30-city circle TSP (known optimum), a divan benchmark compares the three variants, and the SA default `target_acceptance` moved to 0.3 on the evidence of a recorded sweep.

## What was built

**Task 1 (tracer, commit 49dcd46).** `tests/engines/test_tsp_memetic.rs`, declared in `tests/test_engines.rs`.
- Helpers: `circle_cities`, `random_cities`, `distance_matrix`, `tour_length`, `circle_optimum`, `reverse_delta` (closure, O(1) 2-opt; `Some(0.0)` for `Reverse(0, n - 1)`, `None` for Swap and Insert), `plain_ga`, `memetic_hc_ga`, `memetic_sa_ga`.
- Tests: `tsp_memetic_hill_climbing_beats_plain_ga`, `tsp_memetic_simulated_annealing_with_delta_beats_plain_ga` (also asserts the summed `delta_evaluations > 0`), `tsp_memetic_reverse_delta_matches_full_evaluation` (200 random tours and random `Reverse(i, j)`, within 1e-9).
- Settings on every side: n = 30, population 50, 30 generations, 25 couples, elitism 2, Tournament, Order, Inversion, `Survivor::Fitness`, Minimization.
- Observed gaps to the optimum (seed 1, the first attempt passed in every run): HC plain 207.1 % vs memetic 0.0 %; SA+delta plain 234.6 % vs memetic 0.0 %. The 10-attempt loop was never needed.
- Run time of the three tests: about 0.03 s, so the `BestN` fallback was not used.
- Tracer gate: `cargo test --test test_engines tsp_memetic` passed on two consecutive runs.

**Task 2 (commit 7af98b5).** `benches/local_search.rs` plus `[[bench]] name = "local_search"`, `harness = false`. Modules `plain_ga`, `memetic_hill_climbing`, `memetic_simulated_annealing_delta`, each with `circle_30` and `random_50` (`sample_count = 10`). `cargo bench --bench local_search --no-run` compiles (phase gate) and `-- --test` lists and runs all six benchmarks.

**Task 3 (commit cf45b51).** `#[ignore] tsp_parameter_sweep` and the SA default change. A style fix (3bc86c7) removed a redundant cast flagged by clippy.

## Parameter sweep (D-10)

Command: `cargo test --release --test test_engines tsp_parameter_sweep -- --ignored --nocapture`. 5 seeds per cell, same GA settings as the PLS-06 tests. "evals" and "delta evals" are means per run, summed over the 30 generations.

Circle, n = 30 (optimum 6.2717):

| config | mean len | gap | evals | delta evals |
|---|---|---|---|---|
| plain GA | 19.9738 | 218.48 % | 0 | 0 |
| SA chi0=0.3 ratio=0.01 | 6.2717 | -0.00 % | 1500 | 1545000 |
| SA chi0=0.3 ratio=0.001 | 6.2717 | -0.00 % | 1500 | 1545000 |
| SA chi0=0.4 ratio=0.01 | 6.2717 | 0.00 % | 1500 | 1545000 |
| SA chi0=0.4 ratio=0.001 | 6.2717 | -0.00 % | 1500 | 1545000 |
| SA chi0=0.5 ratio=0.01 | 6.3544 | 1.32 % | 1500 | 1545000 |
| SA chi0=0.5 ratio=0.001 | 6.2717 | -0.00 % | 1500 | 1545000 |
| HC max_iter=500 no_improve=250 | 6.2717 | -0.00 % | 614631 | 0 |
| HC max_iter=500 no_improve=500 | 6.2717 | -0.00 % | 747985 | 0 |
| HC max_iter=1000 no_improve=250 | 6.2717 | -0.00 % | 693689 | 0 |
| HC max_iter=1000 no_improve=500 | 6.2717 | -0.00 % | 1192089 | 0 |
| HC max_iter=2000 no_improve=250 | 6.2717 | -0.00 % | 747206 | 0 |
| HC max_iter=2000 no_improve=500 | 6.2717 | -0.00 % | 1239715 | 0 |

Random, n = 50 (seeded uniform in the unit square, no known optimum):

| config | mean len | evals | delta evals |
|---|---|---|---|
| plain GA | 15.7339 | 0 | 0 |
| SA chi0=0.3 ratio=0.01 | 6.9463 | 1500 | 1545000 |
| SA chi0=0.3 ratio=0.001 | 6.9779 | 1500 | 1545000 |
| SA chi0=0.4 ratio=0.01 | 7.2151 | 1500 | 1545000 |
| SA chi0=0.4 ratio=0.001 | 7.0754 | 1500 | 1545000 |
| SA chi0=0.5 ratio=0.01 | 7.1737 | 1500 | 1545000 |
| SA chi0=0.5 ratio=0.001 | 7.0960 | 1500 | 1545000 |
| HC max_iter=500 no_improve=250 | 5.9359 | 740427 | 0 |
| HC max_iter=500 no_improve=500 | 6.0129 | 750000 | 0 |
| HC max_iter=1000 no_improve=250 | 5.8752 | 1283928 | 0 |
| HC max_iter=1000 no_improve=500 | 5.8547 | 1474431 | 0 |
| HC max_iter=2000 no_improve=250 | 5.8494 | 1606353 | 0 |
| HC max_iter=2000 no_improve=500 | 5.8114 | 2465131 | 0 |

### Chosen defaults and why

- **`target_acceptance` = 0.3** (was 0.4). Rule used: best mean tour length, ties within 1 % broken by fewer full evaluations. On the circle every SA cell except `chi0=0.5 ratio=0.01` reaches the optimum, so it does not discriminate. On the random instance chi0 = 0.3 gives the two best means (6.9463 and 6.9779, 0.5 % apart), while 0.4 and 0.5 are 2 to 4 % worse (7.07 to 7.22). chi0 = 0.3 stays inside the 0.3 to 0.5 literature range. `final_temperature_ratio` stays 0.01: it is the best cell at chi0 = 0.3 and the two ratios are within 0.5 %. Full and delta evaluation counts do not vary across SA cells (the budget is fixed by `max_iterations`), so evaluations cannot break ties.
- **HC `max_iterations` = 1000, `max_no_improve` = 500** (unchanged). The best mean is 2000/500 (5.8114), but it costs 2.47 M full evaluations. Within 1 % of the best are 2000/250 (5.8494, 1.61 M), 1000/500 (5.8547, 1.47 M) and 2000/500; 1000/500 has the fewest evaluations, and it is the existing default. 1000/250 is 1.1 % off and was excluded.
- **Caveat.** 5 seeds per cell is a small sample, and the SA gap between chi0 = 0.3 and 0.4 on the random instance (about 3 %) is not far above seed noise. The sweep is reproducible (`--ignored`), so a larger run can overrule this.

The SA delta count is about 1.0 M per run against 1500 full evaluations (one verifying call per application), which is the intended effect of the 2-opt hook; HC without a hook pays 0.6 to 2.5 M full evaluations; on the random instance it reached a shorter mean tour (5.81 to 6.01) than SA (6.95 to 7.22).

## Deviations from Plan

None. The plan executed as written, with one process note: a clippy warning in the new test file (redundant `u64` cast) was fixed in a small follow-up commit.

## Verification

- `cargo test --test test_engines tsp_memetic`: 3 passed, repeated runs stay green; the sweep is `ignored` in the normal run.
- `cargo test --no-fail-fast` and `cargo test --features serde --no-fail-fast`: no failures.
- `cargo test --test test_operations local_search`: 50 passed with the new default; the SA doctest default assertion was updated to 0.3.
- `cargo bench --bench local_search --no-run` and `-- --test`: pass.
- `cargo clippy --all-targets`: no warnings from `test_tsp_memetic.rs` or `benches/local_search.rs` (remaining warnings are pre-existing in other test files).
- `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps`: clean.
- `cargo check --target wasm32-unknown-unknown` (rustup toolchain): passes.
- `grep -rniE "tsp" src/` over non-comment lines: 0 (no TSP code in the library).
- `cargo fmt` drift in `tests/engines/test_local_search_stats.rs` was not committed; only the two new files were formatted with `rustfmt`.

## Known Stubs

None.

## Threat Flags

None. T-89-22 (flaky or slow test): the PLS-06 tests take about 0.03 s and pass on the first seed with a 200 % plain-GA gap, so the retry loop is only a safety net. T-89-23: the hook is verified against full evaluation, and Swap/Insert return `None`. T-89-24: the sweep is reproducible and recorded above.

## Self-Check: PASSED

- FOUND: tests/engines/test_tsp_memetic.rs, benches/local_search.rs, `name = "local_search"` in Cargo.toml.
- FOUND: commits 49dcd46, 7af98b5, cf45b51, 3bc86c7 (ancestors of HEAD).
- `fn tsp_memetic_` count 3, `#[ignore` present, `tsp_parameter_sweep` present.
