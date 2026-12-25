# Requirements: genetic_algorithms v3.2.0 — Run Control, Reproducibility & Constraint Fixes

**Defined:** 2026-12-20
**Core Value:** Users can solve complex optimization problems with composable, performant genetic algorithms — without fighting the library
**GitHub milestone:** https://github.com/leimbernon/genetic-algorithms/milestone/14 (#297, #299, #300, #303-#313)

Minor release — additive APIs only. `run()` signatures unchanged. Every item compiles for `wasm32-unknown-unknown` (time checks gated).

## v1 Requirements

### Run control (#300)

- [x] **RUN-01**: `IslandGa` honours `GaConfiguration::max_duration_secs` of its first island configuration, checked once per generation; with a 1 s limit it returns within ~one generation of it (check gated off on wasm32)
- [x] **RUN-02**: `Nsga2Ga` honours the same wall-clock limit, `GaConfiguration::max_duration_secs` of its `ga_config`, settable with a new `with_max_duration_secs(f64)` builder (default `None`; no new `Nsga2Configuration` field, Phase 92 D-01), checked once per generation
- [x] **RUN-03**: Island NSGA-II honours the same wall-clock limit and builder
- [x] **RUN-04**: `IslandGa::run_with_callback` — a callback returning `ControlFlow::Break(())` stops the run before the next generation
- [x] **RUN-05**: `Nsga2Ga::run_with_callback` and the island NSGA-II equivalent, same semantics as RUN-04
- [x] **RUN-06**: `IslandGa` gets `generations_evolved()` and `termination_cause()` accessors; `Nsga2Ga` and island NSGA-II report the same two values through the `RunOutcome` returned by their `run_with_callback` (no new fields, Phase 92 D-05); all use existing `TerminationCause` variants (`TimeLimitReached`, `CallbackRequested`, `FitnessTargetReached`, `GenerationLimitReached`)
- [x] **RUN-07**: Existing observer notification points preserved; the new run-end hooks `IslandGaObserver::on_island_run_terminated` and `Nsga2Observer::on_nsga2_run_terminated` receive the real termination cause and the generation count (Phase 92 D-07)

### Reproducible seeding (#300)

- [x] **RNG-01**: `Ga` owns a per-run RNG context seeded from `with_rng_seed`; selection, crossover, mutation and survivor draw from deterministic streams keyed by generation/individual instead of the global counter
- [x] **RNG-02**: A seeded `Ga` run gives the same best fitness with `with_threads(1)` and `with_threads(4)`
- [x] **RNG-03**: `IslandGa` derives distinct deterministic streams per island and for migration; seeded runs are thread-count independent
- [x] **RNG-04**: `Nsga2Ga` and island NSGA-II use the per-run context with the same thread-count independence
- [x] **RNG-05**: Two seeded runs on different threads of one process do not affect each other's results
- [x] **RNG-06**: `rng::set_seed` / `make_rng` keep working as a compatibility shim; unseeded behaviour unchanged; the changed numeric output of seeded runs (and re-pinned f64 fingerprints) is documented in CHANGELOG and MIGRATION

### Constraint handling (#297)

- [x] **CON-01**: `ConstraintHandling::FeasibilityRules` is applied to offspring every generation in both the standard and lexicase run loops
- [x] **CON-02**: `worst_feasible` respects `ProblemSolving`: feasible individuals always outrank infeasible ones under minimisation and maximisation
- [x] **CON-03**: `PenaltyStrategy::Adaptive` updates its coefficient every `window_size` generations during the run
- [x] **CON-04**: Tests cover CON-01..03 under both minimisation and maximisation

### MSRV (#299)

- [x] **MSRV-01**: `rust-version = "1.95"` in `Cargo.toml`; the crate builds and tests on 1.95 across feature combinations and wasm32
- [x] **MSRV-02**: A CI workflow runs `cargo check` and `cargo test` on toolchain 1.95
- [x] **MSRV-03**: New compiler/clippy warnings on stable fixed; the MSRV change is stated clearly in CHANGELOG and README

### Operator compatibility (#308)

- [x] **OPC-01**: `IslandGa`, `Nsga2Ga` and `IslandNsga2Ga` reject crossover and mutation that are invalid for the chromosome at `build()`, as `Ga` does
- [x] **OPC-02**: One test per engine with a permutation chromosome
- [x] **OPC-03**: The behaviour change is recorded in CHANGELOG and MIGRATION

### CI gates (#303, #304)

- [ ] **GATE-01**: The cause of the `test_suite_s` and `dep_count` differences reported by `build-perf-gate` is confirmed and recorded
- [ ] **GATE-02**: `build-perf-gate` is green, by fixing the regression or by a baseline captured on the CI runner with the reason recorded
- [x] **GATE-03**: `cargo clippy --all-targets --no-default-features -- -D warnings` passes and CI runs it
- [x] **GATE-04**: `test_suite_s` is report-only in `build-perf-gate`: printed, never a failure

### Flaky test (#313)

- [x] **TEST-01**: `adaptive_prices_the_refined_objective_on_the_own_violation` passes in at least 1000 runs in a row with its cause known and fixed, without a wider tolerance, `#[ignore]` or retries

### Per-run RNG review findings (#305)

Each one is fixed, or documented with the reason for not fixing it.

- [x] **REV-01**: Jobs that a rayon worker runs while user code waits do not draw from the waiting item's stream (WR-01) — closed as a documented limit, not fixed: rayon gives the engine no way to set the context of a job it did not create
- [x] **REV-02**: Migration draws are pinned by a test, and the zdt1 golden checks more than the front size (WR-02)
- [x] **REV-03**: Island loop bodies are shared across the `parallel` cfg gates (WR-03)
- [x] **REV-04**: The seed-holder thread in `tests/test_rng_isolation.rs` stops when an assertion fails (IN-01)
- [x] **REV-05**: The `rng` module docs name `IslandGa::initialize()` as an exception to the 3.1 behaviour (IN-02)

### Run loop consolidation (#307)

- [ ] **LOOP-01**: The standard and lexicase run loops share one parameterized inner loop, with no public API change and unchanged seeded results

### Pre-release audit defects (#306)

Each one is reproduced first with a failing test and fixed without breaking the public API.

- [x] **DEF-01**: `MultiUniqueChromosome` works in an engine, and `MultiCaseFitness` and `GroupAware`, which no engine uses, are deprecated in favour of `VectorFitness` and `LinearChromosome::group_ranges()` (reworded 2026-12-25, Phase 98 D-10)
- [x] **DEF-02**: `CmaObserver`, `PsoObserver` and `EdaObserver` are called by their engines
- [x] **DEF-03**: Roulette selection gives couples when the total fitness is not positive
- [x] **DEF-04**: `SmsEmoaGa` works with more than 2 objectives
- [x] **DEF-05**: `learning_rate` and `c` of `AosStrategy` take effect

### Multi-objective fitness as closures (#309)

- [ ] **MOF-01**: `Nsga2Ga` has a builder that takes the objective closures and works with the built-in chromosomes
- [ ] **MOF-02**: `IslandNsga2Ga` has the same builder

### Stopping criteria for IslandGa (#310)

- [ ] **STOP-01**: `IslandGa` honours the stagnation limit and reports `StagnationReached`, tested under minimisation and maximisation
- [ ] **STOP-02**: `IslandGa` honours the convergence threshold and reports `ConvergenceReached`, tested under minimisation and maximisation
- [ ] **STOP-03**: MIGRATION records the behaviour change for configurations that already set them

### Warm start (#311)

- [ ] **WARM-01**: `with_seeds` on `IslandGa`, `Nsga2Ga` and `IslandNsga2Ga`, with the same semantics as `Ga`
- [ ] **WARM-02**: Runs with an RNG seed and no `with_seeds` call are unchanged

### Fitness evaluation count (#312)

- [ ] **EVAL-01**: `Ga` and `IslandGa` report the cumulative number of fitness evaluations during and after a run, without breaking struct literals of `GenerationStats`
- [ ] **EVAL-02**: `Nsga2Ga` and `IslandNsga2Ga` report it too

### Release close-out

- [ ] **REL-01**: Docs, CHANGELOG and MIGRATION are audited against everything shipped in v3.2.0, and the CHANGELOG date is the real release date

## Future Requirements

- Wall-clock limit + cooperative stop for NSGA-III, MOEA/D, SPEA2, SMS-EMOA, IBEA — #301
- Per-run RNG context for DE, Scatter, Cellular, ALPS, CMA-ES, PSO, EDA and the other MO engines

## Out of Scope

| Feature | Reason |
|---------|--------|
| New return types for `run()` | Breaking change; `IslandGa` accessors and the `RunOutcome` of `run_with_callback` (RUN-06) cover the need |
| Removing `rng::set_seed` / global RNG | Breaking; kept as compatibility shim |
| New `TerminationCause` variants | Not needed — `TimeLimitReached` / `CallbackRequested` exist; adding variants breaks exhaustive matches |
| Re-doing #294/#295/#296 | Shipped in v3.1.0; issues closed |

## Traceability

| Requirement | Phase | Status |
|-------------|-------|--------|
| MSRV-01 | Phase 90 | Complete |
| MSRV-02 | Phase 90 | Complete |
| MSRV-03 | Phase 90 | Complete |
| CON-01 | Phase 91 | Complete |
| CON-02 | Phase 91 | Complete |
| CON-03 | Phase 91 | Complete |
| CON-04 | Phase 91 | Complete |
| RUN-01 | Phase 92 | Complete |
| RUN-02 | Phase 92 | Complete |
| RUN-03 | Phase 92 | Complete |
| RUN-04 | Phase 92 | Complete |
| RUN-05 | Phase 92 | Complete |
| RUN-06 | Phase 92 | Complete |
| RUN-07 | Phase 92 | Complete |
| RNG-01 | Phase 93 | Complete |
| RNG-02 | Phase 93 | Complete |
| RNG-05 | Phase 93 | Complete |
| RNG-06 | Phase 93 | Complete |
| RNG-03 | Phase 94 | Complete |
| RNG-04 | Phase 94 | Complete |
| OPC-01 | Phase 95 | Complete |
| OPC-02 | Phase 95 | Complete |
| OPC-03 | Phase 95 | Complete |
| GATE-03 | Phase 96 | Complete |
| GATE-04 | Phase 96 | Complete |
| TEST-01 | Phase 96.1 | Complete |
| REV-01 | Phase 97 | Complete |
| REV-02 | Phase 97 | Complete |
| REV-03 | Phase 97 | Complete |
| REV-04 | Phase 97 | Complete |
| REV-05 | Phase 97 | Complete |
| DEF-01 | Phase 98 | Complete |
| DEF-02 | Phase 98 | Complete |
| DEF-03 | Phase 98 | Complete |
| DEF-04 | Phase 98 | Complete |
| DEF-05 | Phase 98 | Complete |
| MOF-01 | Phase 99 | Pending |
| MOF-02 | Phase 99 | Pending |
| STOP-01 | Phase 100 | Pending |
| STOP-02 | Phase 100 | Pending |
| STOP-03 | Phase 100 | Pending |
| WARM-01 | Phase 101 | Pending |
| WARM-02 | Phase 101 | Pending |
| LOOP-01 | Phase 102 | Pending |
| EVAL-01 | Phase 103 | Pending |
| EVAL-02 | Phase 103 | Pending |
| GATE-01 | Phase 104 | Pending |
| GATE-02 | Phase 104 | Pending |
| REL-01 | Phase 104 | Pending |

**Coverage:**
- v1 requirements: 49 total (RUN 7, RNG 6, REV 5, DEF 5, CON 4, MSRV 3, GATE 4, OPC 3, STOP 3, MOF 2, WARM 2, EVAL 2, LOOP 1, REL 1, TEST 1)
- Mapped to phases: 49
- Unmapped: 0 ✓

Phase 93 owns the per-run RNG context and the compatibility shim (RNG-01, RNG-02, RNG-05, RNG-06); Phase 94 extends it to `IslandGa`, `Nsga2Ga` and island NSGA-II (RNG-03, RNG-04) and re-checks cross-run isolation on those engines. RNG-06's CHANGELOG/MIGRATION entry is written in Phase 93 and extended in Phase 94.

---
*Requirements defined: 2026-12-20*
*Last updated: 2026-12-25 (TEST-01 added for #313, Phase 96.1)*
