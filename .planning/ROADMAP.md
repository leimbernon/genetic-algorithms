# Roadmap: genetic_algorithms

## Milestones

- ✅ **v2.1 — Improve Usability (partial)** — Phases 1-5 (shipped 2026-03-20)
- ✅ **v2.2 — Improve Usability (completion)** — Phases 6-9 (shipped 2026-03-21)
- ✅ **v2.1.0 — New Examples** — Phases 10-12 (shipped 2026-03-22)
- ✅ **v2.2.0 — Observability & Traceability** — Phases 13-18 (shipped 2026-03-28)
- ✅ **v2.2.1 — Performance Optimizations** — Phases 19-24 (shipped 2026-04-23)
- ✅ **v2.3.0 — Alternative Metaheuristics & Population Models** — Phases 25-29 (shipped 2026-04-27)
- ✅ **v2.4.0 — Observer Integration & New Operators + Advanced Multi-Objective** — Phases 30-46 (shipped 2026-05-18)
- ✅ **v3.0.0 — Advanced Representations, Alternative Strategies & Architecture Simplification** — Phases 47-84 (shipped 2026-06-23)
- ✅ **v3.1.0 — f32 Support & Pluggable Local Search** — Phases 85-89 (shipped 2026-12-15)
- 🚧 **v3.2.0 — Run Control, Reproducibility & Constraint Fixes** — Phases 90-104 (in progress)

## Phases

<details>
<summary>✅ v2.1 — Improve Usability, partial (Phases 1-5) — SHIPPED 2026-03-20</summary>

Phases 1-5 predate GSD tracking. Issues closed: #165, #166, #167, #168, #169.

- [x] Extension strategies (MassExtinction, MassGenesis, MassDegeneration, MassDeduplication)
- [x] Dynamic mutation probability based on population cardinality
- [x] Clone crossover strategy
- [x] Rejuvenate crossover operator
- [x] LRU fitness cache

</details>

<details>
<summary>✅ v2.2 — Improve Usability, completion (Phases 6-9) — SHIPPED 2026-03-21</summary>

- [x] **Phase 6: Diversity Estimation** — `GenerationStats.diversity` wired into extension trigger and dynamic mutation (completed 2026-03-20)
- [x] **Phase 7: List Genotype** — `List<T>` gene and `ListChromosome<T>` for finite symbolic alphabets (completed 2026-03-21)
- [x] **Phase 8: Reporter Trait** — `Reporter<U>` with 4 lifecycle hooks, `SimpleReporter`, `DurationReporter` (completed 2026-03-21)
- [x] **Phase 9: Visualization** — `visualization` feature flag, `plot_fitness`, `plot_diversity`, `plot_histogram` (completed 2026-03-21)

</details>

<details>
<summary>✅ v2.1.0 — New Examples (Phases 10-12) — SHIPPED 2026-03-22</summary>

- [x] **Phase 10: Single-population Examples** — `rastrigin`, `feature_selection`, `niching` (completed 2026-03-22)
- [x] **Phase 11: Advanced Mode Examples** — `nsga2_zdt1`, `island_model`, `job_scheduling` (completed 2026-03-22)
- [x] **Phase 12: Documentation** — README `## Examples` table with all 10 examples and `cargo run` commands (completed 2026-03-22)

Full archive: `.planning/milestones/v2.1.0-ROADMAP.md`

</details>

<details>
<summary>✅ v2.2.0 — Observability & Traceability (Phases 13-18) — SHIPPED 2026-03-28</summary>

- [x] **Phase 13: GaObserver Base Trait** — Core trait + `Ga<U>` integration; foundation all other phases depend on (completed 2026-03-25)
- [x] **Phase 14: LogObserver + Log Migration** — Backward-compatible log migration; validates Phase 13 end-to-end (completed 2026-03-25)
- [x] **Phase 15: TracingObserver** — Structured tracing spans behind `observer-tracing` feature flag (completed 2026-03-26)
- [x] **Phase 16: Sub-Traits** — `IslandGaObserver` and `Nsga2Observer` for engine-specific events (completed 2026-03-27)
- [x] **Phase 17: CompositeObserver + MetricsObserver** — Fan-out composition and metrics facade behind `observer-metrics` flag (completed 2026-03-27)
- [x] **Phase 18: Observer API Polish** — Close audit gaps: TracingObserver AllObserver compatibility, ga.rs hook ordering and timing accuracy, lib.rs public API re-exports (completed 2026-03-28)

Full archive: `.planning/milestones/v2.2.0-ROADMAP.md` *(in v2.2.1 archive)*

</details>

<details>
<summary>✅ v2.2.1 — Performance Optimizations (Phases 19-24) — SHIPPED 2026-04-23</summary>

- [x] **Phase 19: Clone Elimination** — Defer parent clones until needed; build crossover children directly; use in-place mutation for numeric and index operators (completed 2026-03-30)
- [x] **Phase 20: Crossover Algorithm Optimization** — Replace O(n²) linear scans in PMX with O(n) HashMap position map (completed 2026-03-30)
- [x] **Phase 21: Selection Algorithm Optimization + Allocation Reduction** — Binary search for Rank and Boltzmann selection; collect fitness values once per generation; on-the-fly niching eliminates O(n²) distance matrix (completed 2026-03-31)
- [x] **Phase 22: Survivor & Extension Optimization** — O(n) elite reinsertion and mass genesis best-scan; relaxed RNG atomic ordering; parallel extension regrow (completed 2026-03-31)
- [x] **Phase 23: Memory Layout** — Shared `Arc<[(T,T)]>` range slice for Range genes; Copy-type value returns; dead field removal; incremental deduplication hash (completed 2026-04-04)
- [x] **Phase 24: Minor Improvements** — Move stats instead of clone; O(n) truncation and best-scan deduplication; O(n) island migration sort elimination; Arc migrant sharing (completed 2026-04-05)

Full archive: `.planning/milestones/v2.2.1-ROADMAP.md`

</details>

<details>
<summary>✅ v2.3.0 — Alternative Metaheuristics & Population Models (Phases 25-29) — SHIPPED 2026-04-27</summary>

- [x] **Phase 25: Directory Restructure** — Non-breaking reorganization of src/ into engines/, types/, observe/ (completed 2026-04-26)
- [x] **Phase 26: Differential Evolution Engine** — 5 mutation strategies, binomial/exponential crossover, JADE and L-SHADE adaptive variants (completed 2026-04-26)
- [x] **Phase 27: Scatter Search Engine** — Diversification, reference set management, combination, optional local search (completed 2026-04-26)
- [x] **Phase 28: Cellular GA Engine** — 2D toroidal grid, 4 neighborhood types, synchronous/asynchronous update modes (completed 2026-04-27)
- [x] **Phase 29: ALPS Engine** — Age-layered population, 3 age schemes, cross-layer mating, periodic injection (completed 2026-04-27)

Full archive: `.planning/milestones/v2.3.0-ROADMAP.md`

</details>

<details>
<summary>✅ v2.4.0 — Observer Integration, New Operators, Advanced Multi-Objective & Framework Extensions (Phases 30-46) — SHIPPED 2026-05-18</summary>

- [x] **Phase 30: Observer Wiring & DE Benchmark** — Wire GaObserver into all 4 new engines and add DE-vs-GA convergence benchmark (completed 2026-05-02)
- [x] **Phase 31: Selection & Survivor Diversity Operators** — Clearing selection and Deterministic Crowding survivor strategy (completed 2026-05-04)
- [x] **Phase 32: Crossover & Differential Mutation** — Edge Recombination crossover and DE-style differential mutation for standard GA (completed 2026-05-06)
- [x] **Phase 33: Scalar Mutation Operators** — Cauchy, Levy Flight, and Uniform mutation operators (completed 2026-05-07)
- [x] **Phase 34: WASM support** — Fix time-based panics for wasm32-unknown-unknown targets (completed 2026-05-07)
- [x] **Phase 35: NSGA-III** — Reference-point based NSGA-III for many-objective optimization (completed 2026-05-09)
- [x] **Phase 36: MOEA/D** — Weight-vector decomposition with Tchebycheff or PBI scalarisation (completed 2026-05-10)
- [x] **Phase 37: SPEA2** — Archive-based strength Pareto selection (completed 2026-05-10)
- [x] **Phase 38: SMS-EMOA and IBEA** — Hypervolume-based and indicator-based MOEAs (completed 2026-05-11)
- [x] **Phase 39: Quality indicators** — Hypervolume, GD, IGD, Spread (completed 2026-05-11)
- [x] **Phase 40: Constraint Handling** — Penalty functions, Deb's feasibility rules, RepairOperator (#212, #213, #214) (completed 2026-05-11)
- [x] **Phase 41: Hall of Fame / Solution Archive** — Bounded archive with deduplication and min-distance diversity (#217)
- [x] **Phase 42: Warm Starting & Population Seeding** — Initial population, seeded population, checkpoint resumption (#216) (completed 2026-05-13)
- [x] **Phase 43: Adaptive Operator Selection (AOS)** — Operator portfolio with Probability Matching, Adaptive Pursuit, MAB (#218)
- [x] **Phase 44: Standard Benchmark Functions Suite** — Unimodal, multimodal, ZDT, DTLZ behind `benchmarks` feature flag (#219) (completed 2026-05-14)
- [x] **Phase 45: Memetic Algorithm Framework** — LocalSearchOperator with Lamarckian/Baldwinian modes (#215)
- [x] **Phase 46: Documentation Refactor** — Comprehensive rustdoc, docs/ guides, README expansion (completed 2026-05-15)

Full archive: `.planning/milestones/v3.0.0-ROADMAP.md` *(Phases 30-46 phase details live in the v3.0.0 archive snapshot)*

</details>

<details>
<summary>✅ v3.0.0 — Advanced Representations, Alternative Strategies & Architecture Simplification (Phases 47-84) — SHIPPED 2026-06-23</summary>

**Milestone Goal:** Use the major semver break to simplify library architecture, introduce three new genotype types, add two alternative strategy engines, implement advanced chromosome representations (lexicase selection, multi-parent crossover, self-adaptive mutation, variable-length chromosomes, tree chromosome for GP), add three new engines (CMA-ES, PSO, EDA), and polish performance, error handling, documentation, and ergonomics.

- [x] **Phase 47: Architecture Audit & ChromosomeT Split** — Reduce `ChromosomeT` to a minimal core; introduce `LinearChromosome` supertrait; remove `Reporter<U>`; apply 6 API simplifications; validate all 10 examples compile and run in CI
- [x] **Phase 48: New Genotype Types** — `UniqueChromosome<T>`, `MultiRangeChromosome<T>`, `MultiUniqueChromosome<T>`
- [x] **Phase 49: Unified Strategy Trait + Alternative Strategy Engines** — `Strategy<U>` trait; `HillClimbEngine`; `PermutateEngine`
- [x] **Phase 50: Lexicase Selection** — `LexicaseSelection`; epsilon-lexicase variant
- [x] **Phase 51: Multi-Parent Crossover + Self-Adaptive Mutation** — UNDX, SPX, PCX; `SelfAdaptiveGaussian`
- [x] **Phase 52: Variable-Length Chromosomes** — `ChromosomeLength::Variable`; Insertion/Deletion mutation
- [x] **Phase 53: Tree Chromosome + GpGa Engine** — `TreeChromosome`; `GpGa<U>` engine
- [x] **Phase 54: N-ary Selection / Per-Operator Mutation Params**
- [x] **Phase 55: RFC Multi-Valued Fitness (VectorFitness)**
- [x] **Phase 56: CMA-ES Engine** — `CmaEngine<U>` with IPOP/BIPOP restart
- [x] **Phase 57: PSO Engine** — `PsoEngine<U>` with configurable topology
- [x] **Phase 58: EDA / UMDA Engine** — `EdaEngine<U>` with Bernoulli/Gaussian
- [x] **Phase 59: Restart Strategies — IPOP / BIPOP**
- [x] **Phase 60: Batch Fitness / Fitness Cache Extension**
- [x] **Phase 61: Performance — Clone Reduction & Parallel Survivor**
- [x] **Phase 62: Surrogate-Assisted Evaluation**
- [x] **Phase 63: Visualization — Pareto Front Plotting & Example Images**
- [x] **Phase 64: Test & Doc Quality**
- [x] **Phase 65: v3.0.0 Migration Guide & Release Notes**
- [x] **Phase 66: Build-perf foundations** — Baseline harness, feature-matrix CI, golden tests
- [x] **Phase 67: Build-perf M1 (config quick wins)** — Profile tuning, nextest, mold/lld, sccache
- [x] **Phase 68: Build-perf M2 (dep hygiene)** — Remove env_logger auto-install, `logging` feature
- [x] **Phase 69: Build-perf M3 (major refactors)** — criterion→divan, `parallel` feature, ga.rs split
- [x] **Phase 70: Replace Operator Downcasting (#247)**
- [x] **Phase 71: Per-Operator Mutation Params (#249)**
- [x] **Phase 72: Audit Ignored Doctests (#265)**
- [x] **Phase 73: Move Inline Test Modules (#266)**
- [x] **Phase 74: Add Missing Benchmarks (#267)**
- [x] **Phase 75: Reduce Clones / Reusable Offspring Buffers (#258)**
- [x] **Phase 76: Parallelize Survivor & Non-Dominated Sorting (#259)**
- [x] **Phase 77: Extend Fitness Cache to More Engines (#260)**
- [x] **Phase 78: Replace User-Input Panics with GaError (#279)**
- [x] **Phase 79: Add Runnable Examples (#281)**
- [x] **Phase 80: Document CmaEngine, PsoEngine, EdaEngine (#282)**
- [x] **Phase 81: Add Prelude Module (#283)**
- [x] **Phase 82: Per-Engine Convergence Integration Tests (#284)**
- [x] **Phase 83: Wire Lexicase Selection into GA Run**
- [x] **Phase 84: Fix v3.0.0 Tech Debt**

Full archive: `.planning/milestones/v3.0.0-ROADMAP.md`

</details>

<details>
<summary>✅ v3.1.0 — f32 Support & Pluggable Local Search (Phases 85-89) — SHIPPED 2026-12-15</summary>

- [x] **Phase 85: f32 for Real-Valued Operators & Engines (#293)**
- [x] **Phase 86: GP with f32 Terminals (#293)**
- [x] **Phase 87: Pluggable Local Search Foundation (#294)**
- [x] **Phase 88: Local Search Statistics & Observer (#295)**
- [x] **Phase 89: Permutation Local Search & TSP Memetic Example (#296, #153)**

Full archive: `.planning/milestones/v3.1.0-ROADMAP.md`

</details>

### 🚧 v3.2.0 — Run Control, Reproducibility & Constraint Fixes (Phases 90-104) — IN PROGRESS

**Milestone Goal:** Let `IslandGa`, `Nsga2Ga` and island NSGA-II run under a hard wall-clock budget and an external cancel signal, make seeded runs reproducible with any thread count and free of cross-run interference, fix constraint handling after generation 0, and raise the MSRV to 1.95. Before release, get every CI gate green and close the defects and review findings recorded by the pre-release audit (Phases 95-98), extend the island and NSGA-II engines (Phases 99-101), merge the `Ga` run loops, count fitness evaluations and close out the release (Phases 102-104; all added 2026-12-24). Additive-only minor release — `run()` signatures unchanged.

**Phase numbering:** sequential (`phase_id_convention` default — `.planning/config.json` is absent), continuing from v3.1.0 which ended at Phase 89.

- [x] **Phase 90: MSRV Raise to 1.95** — `rust-version = "1.95"`; CI job pinned to 1.95; new stable warnings fixed; README/CHANGELOG call out the change (#299) (completed 2026-12-24)
- [x] **Phase 91: Constraint Handling After Generation 0** — `FeasibilityRules` applied to offspring every generation in both run loops; direction-aware `worst_feasible`; Adaptive penalty actually adapts (#297) (completed 2026-12-22)
- [x] **Phase 92: Wall-Clock Limit & Cooperative Stop for Island and NSGA-II** — `max_duration_secs`, `run_with_callback` (`ControlFlow`), `generations_evolved()` / `termination_cause()` on `IslandGa`, `Nsga2Ga`, island NSGA-II; observer points preserved (#300, part 1 of 3) (completed 2026-12-22)
- [x] **Phase 93: Per-Run RNG Context for Ga** — Engine-owned RNG keyed by generation/individual; same seed → same result at any `with_threads`; no cross-run interference; `rng::set_seed` kept as shim; fingerprints re-pinned (#300, part 2 of 3) (completed 2026-12-24)
- [x] **Phase 94: Per-Run RNG for Island and NSGA-II Engines** — Per-island and migration streams; `Nsga2Ga` and island NSGA-II on the per-run context; thread-count independent seeded runs (#300, part 3 of 3) (completed 2026-12-24)
- [x] **Phase 95: Operator Compatibility Checks for Island and NSGA-II** — `IslandGa`, `Nsga2Ga` and `IslandNsga2Ga` reject operators that are invalid for the chromosome at `build()` (#308) (completed 2026-12-24)
- [x] **Phase 96: Clippy Gate Without Default Features** — clippy clean with `--no-default-features` and enforced by CI (#304); `test_suite_s` report-only in `build-perf-gate` (completed 2026-12-24)
- [x] **Phase 96.1: Fix the Flaky Baldwinian Penalty Test** (INSERTED) — the test that failed in 1-2 % of runs passes every time, with its cause known (#313) (completed 2026-12-25)
- [x] **Phase 97: Close the Per-Run RNG Review Findings** — the five open Phase 94 findings fixed, or documented with the reason (#305) (completed 2026-12-25)
- [x] **Phase 98: Pre-Release Audit Defects** — the six defects recorded by the v3.2.0 audit reproduced and fixed without breaking the API (#306) (completed 2026-12-25)
- [ ] **Phase 99: Multi-Objective Fitness as Closures** — objective closures on `Nsga2Ga` and `IslandNsga2Ga`, with the built-in chromosomes (#309)
- [ ] **Phase 100: Stagnation and Convergence Stopping for IslandGa** — `IslandGa` honours the stagnation limit and the convergence threshold (#310)
- [ ] **Phase 101: Warm Start for Island and NSGA-II Engines** — `with_seeds` on `IslandGa`, `Nsga2Ga` and `IslandNsga2Ga` (#311)
- [ ] **Phase 102: One Run Loop for Standard and Lexicase** — `run_with_callback` and `run_lexicase_with_callback` share one inner loop; seeded results and public API unchanged (#307)
- [ ] **Phase 103: Real Fitness Evaluation Count** — cumulative number of fitness evaluations for `Ga`, `IslandGa` and the NSGA-II engines (#312)
- [ ] **Phase 104: Build-Perf Baseline and Release Close-Out** — cause of the `build-perf-gate` differences confirmed and the gate green with all the code in; docs audit repeated (#303)

**Execution tracks and file sharing**

- **Phase 90 goes first and alone.** Compiler/clippy fixes for the new toolchain can touch many `src/` files, and every later phase builds on 1.95. Merge it before the other phases branch.
- **After 90, Phases 91 and 92 may run in parallel.** 91 edits `src/engines/ga/mod.rs` and `src/constraints.rs`; 92 edits `src/engines/island/` and `src/engines/nsga2/`. They share no source files.
- **Phase 93 follows Phase 91** because both edit the two Ga run loops in `src/engines/ga/mod.rs` (standard and lexicase). 93 shares no files with Phase 92, so 92 and 93 may run in parallel.
- **Phase 94 follows both 92 and 93.** It needs 93's RNG context, and it edits the same island / NSGA-II run loops as Phase 92 (`island/mod.rs`, `island/nsga2.rs`, `nsga2/mod.rs`).
- **Phases 95-104 follow 94, in order** (user decision, 2026-12-24): bugs and CI (95-98), new API (99-101 and 103), refactor (102), close-out (104). 97 comes before 102 so the migration draws are pinned before the engine refactor. 102 comes before 103 because `Ga` evaluates fitness inside both run loops, so the counter is written once. 98 comes before 102, so its fixes in the `Ga` run loops are written twice. 104 goes last so the baseline is measured with all the code in. 96.1 was inserted on 2026-12-25 for #313, before 97 so the later phases run on a unit test job that does not fail by chance.
- Strict chains: 90 → 91 → 93 → 94, 90 → 92 → 94 and 94 → 95 → … → 104. Numeric order (90 → 104) is always valid.

| Phase | Primary files |
|-------|---------------|
| 90 | `Cargo.toml`, `.github/workflows/` (new MSRV job), `README.md`, `CHANGELOG.md`, lint fixes across `src/` |
| 91 | `src/engines/ga/mod.rs` (constraint helpers, both run loops), `src/constraints.rs`, `tests/test_constraints.rs` |
| 92 | `src/engines/island/mod.rs`, `src/engines/island/nsga2.rs`, `src/engines/nsga2/mod.rs` (+ its configuration), observer wiring |
| 93 | `src/rng.rs`, `src/engines/ga/{mod,generation,lifecycle}.rs`, `src/operations/selection/*`, `tests/test_f64_fingerprint.rs`, `tests/golden/` |
| 94 | `src/engines/island/{mod,migration,nsga2}.rs`, `src/engines/nsga2/mod.rs` |
| 95 | `src/engines/island/{mod,nsga2}.rs`, `src/engines/nsga2/mod.rs`, `src/validators/generic_validator.rs` |
| 96 | `.github/workflows/{rust-clippy,build-perf-gate}.yml`, `src/lib.rs` (`log_*!` macros), lint fixes in `src/` |
| 96.1 | `tests/test_constraints.rs` |
| 97 | `src/rng.rs`, `src/engines/island/{mod,nsga2}.rs`, `tests/test_rng_isolation.rs`, `tests/golden/`, `docs/configuration.md` |
| 98 | `src/types/chromosomes/multi_unique.rs`, `src/engines/{cma,pso,eda,sms_emoa}/`, `src/observe/observer/`, `src/operations/selection/`, `src/aos.rs`, `src/engines/ga/mod.rs`, `src/traits/{multi_case_fitness,group_aware}.rs` |
| 99 | `src/engines/nsga2/mod.rs`, `src/engines/island/nsga2.rs` |
| 100 | `src/engines/island/mod.rs`, `src/engines/run_control.rs` |
| 101 | `src/engines/island/{mod,nsga2}.rs`, `src/engines/nsga2/mod.rs` |
| 102 | `src/engines/ga/mod.rs` |
| 103 | `src/engines/ga/`, `src/engines/island/`, `src/engines/nsga2/mod.rs`, `src/engines/multi_objective/run_outcome.rs`, `src/stats.rs` |
| 104 | `.planning/baselines/`, `bench/build_perf.sh`, `.github/workflows/build-perf-gate.yml`, `docs/`, `CHANGELOG.md`, `MIGRATION.md`, `README.md` |

## v3.2.0 Milestone Notes

**Branch and versioning**
- Work lands on `milestone/v3.2.0`; `feat/<issue>` / `fix/<issue>` branches are cut from it and PRs target it, never `main` (CLAUDE.md).
- The `Cargo.toml` `version = "3.2.0"` bump already exists (commit `88ac296`), so the "bump first" rule is satisfied; no phase work depends on it.
- Additive-only minor release: new `Option` fields with `None` default, builder methods, accessors, no new `TerminationCause` variants, no new `run()` return types. Run `cargo semver-checks` before milestone close.

**Standard phase gate (every phase)**
`cargo test`, `cargo test --features serde`, `cargo clippy`, zero rustdoc warnings (`cargo doc --no-deps`), `cargo check --target wasm32-unknown-unknown`, plus `cargo test --test golden_tests` and the CI feature matrix. New test files under `tests/<dir>/` must be declared in their harness (`test_operations.rs` / `test_engines.rs`). Time checks stay gated with `#[cfg(not(target_arch = "wasm32"))]`; rayon call sites use the combined `wasm32 + parallel` gate. The "avoid MSRV-1.82 APIs" rule from v3.1.0 is lifted once Phase 90 merges. No new dependencies.

**Release close-out** (user decision, 2026-12-21)
- One PR for the whole milestone: #302, opened 2026-12-24 after Phase 94, where Phase 90's two CI checks were confirmed. Phases 95-104 were added after it was opened (user decision, 2026-12-24): do not merge #302 or publish the release until they are done.
- The CHANGELOG `[3.2.0]` date (2026-12-24) was set before Phases 95-104 were added. Set it to the real release date before merging, and update the PR description with the new phases.
- Every phase updates CHANGELOG `[3.2.0]`, MIGRATION "Upgrading from v3.1 to v3.2.0" and the affected `docs/` pages with its user-visible changes.
- Before the PR: audit all docs against the shipped changes and version 3.2.0, and check the release date in the CHANGELOG. Repeat this audit in Phase 104 (REL-01).

**Locked decisions** (settled before roadmap creation; plans must not reopen them)

| # | Decision | Req |
|---|----------|-----|
| 1 | Run outcome is exposed through `generations_evolved()` / `termination_cause()` accessors; `run()` signatures stay unchanged (superseded for the NSGA-II engines by Phase 92 D-05: outcome returned in `RunOutcome`) | RUN-06 |
| 2 | Reuse existing `TerminationCause` variants; no new variants (they would break exhaustive matches) | RUN-06 |
| 3 | `rng::set_seed` / `rng::make_rng` stay as a compatibility shim; unseeded behaviour is unchanged | RNG-06 |
| 4 | Per-run RNG is owned by the engine, shared by `Ga` / `IslandGa` / `Nsga2Ga`, and builds on `rng::make_rng_stream(seed, generation, index)` | RNG-01, RNG-03, RNG-04 |
| 5 | Wall-clock limit for `Nsga2Ga` and island NSGA-II is a new `Option` config field plus builder, default `None` (superseded by Phase 92 D-01: reuses `GaConfiguration::max_duration_secs` on `ga_config` plus a builder) | RUN-02, RUN-03 |
| 6 | Scope fence: run control for NSGA-III / MOEA/D / SPEA2 / SMS-EMOA / IBEA (#301) and per-run RNG for DE, Scatter, Cellular, ALPS, CMA-ES, PSO, EDA and the other MO engines stay out of v3.2.0 | — |

**Settle during phase planning** (not locked)
- How the per-run context reaches the roughly 92 `make_rng()` call sites (selection, crossover, mutation, initializers, engines) without changing the operator trait signatures — Phase 93 research.
- Stream-domain separation between the new per-individual streams and the v3.1.0 local-search streams, which already use `make_rng_stream(seed, generation, index)` — Phase 93 planning.
- What the `run_with_callback` closure receives for `Nsga2Ga` and island NSGA-II (population / front / stats) — Phase 92 planning. Settled: the generation index and the current first front.
- Whether `on_run_end` (or an equivalent run-end notification) fires today for the island / NSGA-II sub-trait observers — Phase 92 planning. Settled: no run-end hook with a cause existed; Phase 92 D-07 added one per sub-trait (`on_island_run_terminated`, `on_nsga2_run_terminated`).

**GitHub issue sync:** #299 → Phase 90, #297 → Phase 91. #300 spans Phases 92, 93 and 94 — close it only after Phase 94 is verified, not after Phase 92 or 93. #308 → Phase 95, #304 → Phase 96, #313 → Phase 96.1, #305 → Phase 97, #306 → Phase 98, #309 → Phase 99, #310 → Phase 100, #311 → Phase 101, #307 → Phase 102, #312 → Phase 103, #303 → Phase 104. #301 (run control for the other MO engines) stays open.

**Requirement coverage:** 49/49 mapped, each to exactly one phase.

| Category | Requirements | Phase |
|----------|--------------|-------|
| MSRV | MSRV-01 … MSRV-03 (3) | 90 |
| CON | CON-01 … CON-04 (4) | 91 |
| RUN | RUN-01 … RUN-07 (7) | 92 |
| RNG | RNG-01, RNG-02, RNG-05, RNG-06 (4) | 93 |
| RNG | RNG-03, RNG-04 (2) | 94 |
| OPC | OPC-01 … OPC-03 (3) | 95 |
| GATE | GATE-03, GATE-04 (2) | 96 |
| TEST | TEST-01 (1) | 96.1 |
| REV | REV-01 … REV-05 (5) | 97 |
| DEF | DEF-01 … DEF-05 (5) | 98 |
| MOF | MOF-01, MOF-02 (2) | 99 |
| STOP | STOP-01 … STOP-03 (3) | 100 |
| WARM | WARM-01, WARM-02 (2) | 101 |
| LOOP | LOOP-01 (1) | 102 |
| EVAL | EVAL-01, EVAL-02 (2) | 103 |
| GATE, REL | GATE-01, GATE-02, REL-01 (3) | 104 |

## Phase Details

### Phase 90: MSRV Raise to 1.95

**Goal**: Users on Rust 1.95 or newer can build and test the crate against an honestly declared minimum version that CI enforces, on a clean lint baseline.
**Depends on**: Nothing (first phase)
**Requirements**: MSRV-01, MSRV-02, MSRV-03
**GitHub issue**: #299
**Success Criteria** (what must be TRUE):
  1. `Cargo.toml` declares `rust-version = "1.95"`, and `cargo build` and `cargo test` succeed on a pinned 1.95 toolchain with default features, `--features serde` and the other combinations in the CI feature matrix; `cargo check --target wasm32-unknown-unknown` also passes.
  2. A CI workflow runs `cargo check` and `cargo test` on toolchain 1.95 and is green on the milestone branch, so a future MSRV regression fails CI.
  3. `cargo clippy` and `cargo doc --no-deps` on current stable report no warnings from newer compiler or clippy lints.
  4. README (the requirements line) and CHANGELOG state the change from 1.81 to 1.95 as a clearly called-out entry.

**Phase gate**: standard gate (see Milestone Notes).
**Notes**:
  - Land and merge first: lint fixes can touch many files across `src/`, so the other phases should branch after it.
  - Stale references to update: `Cargo.toml` (`rust-version = "1.81.0"`), `README.md` (the "Rust `>= 1.81.0`" line), any MSRV mention in `docs/`, and the PROJECT.md constraint line (already says 1.95).
  - The MSRV job is a separate workflow job pinned to 1.95 (not `stable`); confirm the dependency tree still resolves on it. No new dependencies.
  - Closing this phase closes #299.

**Plans**: 3/3 plans executed

Plans:
**Wave 1**
- [x] 90-01-PLAN.md — Tracer: `rust-version = "1.95"` + new `.github/workflows/msrv.yml` (`dtolnay/rust-toolchain@1.95`, D-03 command set, toolchain guard), proven on a local 1.95 toolchain across the CI feature matrix (wave 1)

**Wave 2** *(blocked on Wave 1 completion)*
- [x] 90-02-PLAN.md — Clean stable lint baseline: clippy fixes, serde_stacker → dev-dependencies, rust-clippy.yml on `dtolnay/rust-toolchain@stable` + checkout v4, full phase gate on stable and 1.95 (wave 2)
- [x] 90-03-PLAN.md — Announce: CHANGELOG `## [3.2.0] - Unreleased` MSRV block, README MSRV line + policy + Prerequisites, stale 1.81 references in CONTRIBUTING/docs (wave 2)

### Phase 91: Constraint Handling After Generation 0

**Goal**: Constrained problems stay constrained for the whole run: feasible individuals outrank infeasible ones in every generation under both minimisation and maximisation, and the Adaptive penalty strategy adapts during the run.
**Depends on**: Phase 90
**Requirements**: CON-01, CON-02, CON-03, CON-04
**GitHub issue**: #297
**Success Criteria** (what must be TRUE):
  1. With `ConstraintHandling::FeasibilityRules`, offspring are processed in every generation, not only generation 0: in any generation a feasible individual's fitness ranks better than every infeasible individual's, and a run on a problem with a feasible region ends with a feasible best — in both the standard and the lexicase run loop.
  2. Under minimisation and maximisation alike, no infeasible individual is assigned a fitness better than any feasible individual's (`worst_feasible` is taken in the problem's direction); a maximisation test that fails on the current behaviour now passes.
  3. With `PenaltyStrategy::Adaptive`, the penalty coefficient is updated every `window_size` generations during the run, so the penalised fitness of a persistently violating individual changes across window boundaries as feasibility of the best individual changes.
  4. The constraint tests cover criteria 1-3 under both minimisation and maximisation and pass.

**Phase gate**: standard gate (see Milestone Notes).
**Notes**:
  - Today `process_constraints_population` is only called with generation `0` (two call sites in `src/engines/ga/mod.rs`, one per run loop). Wire it into each generation after offspring fitness is computed and before survivor selection, in both loops.
  - Guard against double adjustment: parents carried into the next generation already hold adjusted fitness. Apply the rules to offspring only, or restore raw fitness first, so penalties and violation offsets never compound.
  - `apply_feasibility_rules` computes `worst_feasible` as the maximum feasible fitness, which is only the worst under minimisation. Make it direction-aware (CON-02).
  - `apply_penalty_to_chromosomes` finds the "best individual" for the Adaptive window with a max-fitness fold that ignores `ProblemSolving`; verify it under minimisation as part of CON-03.
  - Check the interplay with elitism, niching and the v3.1.0 local-search penalty helper (`constraints::penalize`).
  - Edits the same file as Phase 93 — merge before Phase 93 starts. CHANGELOG "fixed" entry; seeded constrained runs change results.
  - Closing this phase closes #297.

**Plans**: 3/3 plans executed

Plans:
**Wave 1**
- [x] 91-01-PLAN.md — Tracer: feasibility rules over the whole population in every generation, in both run loops and both directions, through a new private `constraint_handling.rs`; best-so-far, stop check, niching, extension and resume follow the rules (wave 1)

**Wave 2** *(blocked on Wave 1 completion)*
- [x] 91-02-PLAN.md — Adaptive penalty adapts during the run: unanimous window, infeasible best raises and feasible best lowers, everyone re-priced; rustdoc corrected; unconstrained runs proven bit-identical (wave 2)

**Wave 3** *(blocked on Wave 2 completion)*
- [x] 91-03-PLAN.md — `docs/constraints.md` corrected, CHANGELOG and MIGRATION entries for #297, standard phase gate (wave 3)

### Phase 92: Wall-Clock Limit & Cooperative Stop for Island and NSGA-II

**Goal**: Users can bound `IslandGa`, `Nsga2Ga` and island NSGA-II by a wall-clock budget or an external cancel signal, and read back how many generations ran and why the run stopped, without any `run()` signature changing.
**Depends on**: Phase 90
**Requirements**: RUN-01, RUN-02, RUN-03, RUN-04, RUN-05, RUN-06, RUN-07
**GitHub issue**: #300 (part 1 of 3 — do not close until Phase 94 is verified)
**Success Criteria** (what must be TRUE):
  1. With a 1 s wall-clock limit — `GaConfiguration::max_duration_secs` of the first island configuration for `IslandGa`, and the same field on `ga_config`, set through the new `with_max_duration_secs` builder (default `None`, unchanged behaviour), for `Nsga2Ga` and island NSGA-II (D-01) — each engine returns within about one generation of the limit instead of running to the generation limit; the check compiles away on `wasm32-unknown-unknown`.
  2. On each of the three engines, `run_with_callback` with a callback returning `ControlFlow::Break(())` stops the run before the next generation (a generation-counting test sees no further generations), and a callback that always continues behaves exactly like `run()`.
  3. After `run()` or `run_with_callback`, `IslandGa`'s `generations_evolved()` returns the number of generations actually executed and `termination_cause()` returns the real cause; `Nsga2Ga` and island NSGA-II return the same two values, with the front, in the `RunOutcome` of `run_with_callback` (D-05). The causes are `TimeLimitReached`, `CallbackRequested`, `FitnessTargetReached` or `GenerationLimitReached`.
  4. Existing observer notification points still fire (existing observer tests pass unchanged), and the run-end notification, the new `on_island_run_terminated` / `on_nsga2_run_terminated` hook, receives the real termination cause rather than a fixed value.

**Phase gate**: standard gate (see Milestone Notes), plus a test with a short time limit on each engine that asserts a bounded overshoot.
**Notes**:
  - Mirror `Ga::run_with_callback` (`src/engines/ga/mod.rs:1333`) and its `ControlFlow<()>` semantics; `run()` delegates to it. Reuse `TerminationCause` as-is — no new variants (locked decisions 1-2).
  - Check the limit and the callback once per generation, at a generation boundary. Gate `Instant::now()` / `.elapsed()` with `#[cfg(not(target_arch = "wasm32"))]`; the type annotation may stay un-gated.
  - The `Nsga2Ga` limit is the existing `ga_config` field `max_duration_secs`, with a `with_max_duration_secs` builder on each NSGA-II engine and no `Nsga2Configuration` change (D-01). Island NSGA-II shares the same field.
  - Observer note: no `on_run_end` call site was found in `src/engines/island/` or `src/engines/nsga2/`. Planning confirmed that no run-end hook with a cause existed for the sub-traits; D-07 added one per sub-trait (`on_island_run_terminated`, `on_nsga2_run_terminated`) without removing or bypassing any existing hook (CLAUDE.md observability rule). `IslandNsga2Ga` has no observer.
  - Shares `island/mod.rs`, `island/nsga2.rs` and `nsga2/mod.rs` with Phase 94, so it lands first. May run in parallel with Phases 91 and 93.

**Plans**: 3/3 plans executed

Plans:
**Wave 1**
- [x] 92-01-PLAN.md — Tracer: `IslandGa` honours the first island config's `max_duration_secs` through a new crate-private `run_control.rs`; `run_with_callback`, `generations_evolved()` / `termination_cause()`, `IslandGaObserver::on_island_run_terminated` with composite and log forwarding; c886516 determinism pins for all three engines (wave 1)

**Wave 2** *(blocked on Wave 1 completion)*
- [x] 92-02-PLAN.md — `Nsga2Ga` and `IslandNsga2Ga`: `with_max_duration_secs` on `ga_config`, `run_with_callback` returning `multi_objective::RunOutcome`, `Nsga2Observer::on_nsga2_run_terminated`; always-continue runs proven bit-identical (wave 2)

**Wave 3** *(blocked on Wave 2 completion)*
- [x] 92-03-PLAN.md — CHANGELOG, engine/observer/API/config guides and README; RUN-0x and roadmap wording aligned with D-01 / D-05; standard phase gate (wave 3)

### Phase 93: Per-Run RNG Context for Ga

**Goal**: Users get the same seeded `Ga` result at any `with_threads` count, and seeded runs in one process no longer influence each other.
**Depends on**: Phase 91
**Requirements**: RNG-01, RNG-02, RNG-05, RNG-06
**GitHub issue**: #300 (part 2 of 3 — do not close until Phase 94 is verified)
**Success Criteria** (what must be TRUE):
  1. A `Ga` run seeded with `with_rng_seed(s)` gives the same best fitness and the same best DNA with `with_threads(1)` and `with_threads(4)`; selection, crossover, mutation and survivor stages draw from streams keyed by generation and individual, not from the global counter.
  2. Two seeded `Ga` runs executed at the same time on different OS threads of one process each give exactly the result they give when run alone.
  3. `rng::set_seed` and `rng::make_rng` still compile and work for direct callers, and unseeded runs behave as before (entropy-seeded, no new overhead).
  4. The numeric change in seeded output is deliberate and documented: the f64 `to_bits` fingerprints and the seeded golden outputs are re-pinned in a dedicated change, and CHANGELOG and MIGRATION describe it.

**Phase gate**: standard gate (see Milestone Notes). Determinism tests run in an isolated test binary (the legacy global seed races other tests) and include a 1-vs-4-thread case and a concurrent-runs case.
**Notes**:
  - **Highest-risk phase of the milestone.** `make_rng()` has about 92 call sites (selection, crossover, mutation, initializers, engines) and the operator trait signatures cannot change (additive-only). The context must reach operators without signature changes — a scoped stream context that `make_rng()` consults and that is entered once per parallel work item, keyed by item index, is the likely shape. Decide in Phase 93 research.
  - Selection operators run `into_par_iter` internally and call `make_rng()` per item; key those streams by couple index, not by call order, or the result will change with thread count. The `Ga` crossover/mutation `par_iter` loops (two run loops plus `generation.rs`, `lifecycle.rs`) need the same treatment.
  - Build on `rng::make_rng_stream(seed, generation, index)`. Keep per-individual streams separated from the v3.1.0 local-search streams, which already use the same function.
  - Re-pin `tests/test_f64_fingerprint.rs` (enforced on macos-aarch64) and the seeded cases in `tests/golden/` deliberately and once, in their own commit, with the CHANGELOG/MIGRATION entry (RNG-06). `SmallRng` output still differs between wasm32 and native; document it.
  - Edits the Ga run loops, so it follows Phase 91. May run in parallel with Phase 92. Phase 94 reuses this phase's context.

**Plans**: 6/6 plans executed

Plans:
**Wave 1**
- [x] 93-01-PLAN.md — Tracer: crate-private stream context in `src/rng.rs` (guards, fork, item streams, `RunStreams`, legacy body moved verbatim); run barrier plus Init, InitBatch, InitScore, Selection and Offspring stages in the standard loop; forks in the couple, initial population, tournament and fitness loops; new `tests/test_rng_determinism.rs` with pool 1/4/8 tests (wave 1)

**Wave 2** *(blocked on Wave 1 completion)*
- [x] 93-02-PLAN.md — Surrogate, Batch, Repair, LsPick, LocalSearch, Extension and Regrowth stages, memetic and regrowth forks, and the whole lexicase loop; every drawing step of both loops thread-count independent (wave 2)

**Wave 3** *(blocked on Wave 2 completion)*
- [x] 93-03-PLAN.md — Stable survivor sorts (D-07) with a OneMax cross-build pin, AOS operator choice and rewards in couple order (D-08), ERX tie-break by smallest id (D-10) (wave 3)
- [x] 93-04-PLAN.md — New serialized `tests/test_rng_isolation.rs`: concurrent, foreign-job and nested runs, no leak after a run or a panic, unseeded runs, second-run keys, legacy formula; `make_rng_stream` pinned at 0820f71; unseeded overhead against 0820f71 (wave 3)

**Wave 4** *(blocked on Wave 3 completion)*
- [x] 93-05-PLAN.md — One re-pin commit with CHANGELOG and MIGRATION (rastrigin golden on the default pool, local search baseline, `PIN_ISLAND_GA`, `Ga` case in the f64 fingerprints); memetic examples on the default pool with the memetic docs and reference table (wave 4)

**Wave 5** *(blocked on Wave 4 completion)*
- [x] 93-06-PLAN.md — `with_threads` rustdoc and reproducibility docs (README, configuration, traits, AOS, architecture); phase gate on stable and 1.95 with no skipped test and an unchanged public API (wave 5)

### Phase 94: Per-Run RNG for Island and NSGA-II Engines

**Goal**: Users get the same seeded result from `IslandGa`, `Nsga2Ga` and island NSGA-II at any thread count, with distinct deterministic streams per island and for migration.
**Depends on**: Phase 92, Phase 93
**Requirements**: RNG-03, RNG-04
**GitHub issue**: #300 (part 3 of 3 — closes the issue once verified)
**Success Criteria** (what must be TRUE):
  1. A seeded `IslandGa` run returns the same best result with `with_threads(1)` and `with_threads(4)`; each island and the migration step draw from distinct deterministic streams, so islands with identical configuration still evolve differently and migrant choice is reproducible.
  2. A seeded `Nsga2Ga` run returns the same Pareto front (same objective vectors) at 1 and 4 threads.
  3. A seeded island NSGA-II run returns the same Pareto front at 1 and 4 threads.
  4. Concurrent seeded runs of these three engines on different OS threads of one process each reproduce their stand-alone result, and unseeded runs are unchanged.

**Phase gate**: standard gate (see Milestone Notes), with determinism tests in the isolated test binary from Phase 93.
**Notes**:
  - Call sites to move onto the per-run context: `src/engines/island/mod.rs` (two), `src/engines/island/nsga2.rs` (two), `src/engines/nsga2/mod.rs` (one) and `src/engines/island/migration.rs`, plus every operator reached from them.
  - Islands run in parallel, so key island streams by island index and migration streams by migration round plus island pair, never by completion order.
  - Extend the CHANGELOG / MIGRATION entry from Phase 93 to name these engines; re-pin any seeded golden outputs they affect.
  - Follows Phase 92 (same run loops) and Phase 93 (the RNG context). Verifying this phase closes #300.

**Plans**: 4/4 plans executed

Plans:
**Wave 1**
- [x] 94-02-PLAN.md — Move the 2 flaky tests off the global counter (D-09)

**Wave 2** *(blocked on Wave 1 completion)*
- [x] 94-01-PLAN.md — `IslandGa` on per-run streams, including migration

**Wave 3** *(blocked on Wave 2 completion)*
- [x] 94-03-PLAN.md — `Nsga2Ga` and `IslandNsga2Ga` on per-run streams, isolation tests, src rustdoc

**Wave 4** *(blocked on Wave 3 completion)*
- [x] 94-04-PLAN.md — One re-pin commit, docs, phase gate

### Phase 95: Operator Compatibility Checks for Island and NSGA-II

**Goal**: Users of `IslandGa`, `Nsga2Ga` and `IslandNsga2Ga` get an error at `build()` when an operator is invalid for the chromosome, instead of a run with corrupt individuals.
**Depends on**: Phase 94
**Requirements**: OPC-01, OPC-02, OPC-03
**GitHub issue**: #308
**Success Criteria** (what must be TRUE):
  1. `IslandGa`, `Nsga2Ga` and `IslandNsga2Ga` reject incompatible crossover and mutation at `build()`, as `Ga` does.
  2. One test per engine with a permutation chromosome fails before the change and passes after it.
  3. Valid configurations build and run as before: existing tests and seeded pins pass unchanged.
  4. The behaviour change is recorded in CHANGELOG and MIGRATION.

**Phase gate**: standard gate (see Milestone Notes).
**Notes**:
  - Reproduce first: #308 was found by reading the code. `Ga::build()` calls `operator_compat_check` (`src/validators/generic_validator.rs`); reuse it, do not write a second check.
  - Verifying this phase closes #308.

**Plans**: 2/2 plans executed

Plans:
**Wave 1**
- [x] 95-01-PLAN.md — `check_operators` on `LinearChromosome` and the operator check in `validate()` of the three engines, tests first (OPC-01, OPC-02)

**Wave 2** *(blocked on Wave 1 completion)*
- [x] 95-02-PLAN.md — rustdoc, CHANGELOG, MIGRATION, docs pages and the phase gate (OPC-03)

### Phase 96: Clippy Gate Without Default Features

**Goal**: A lint finding in the build without default features fails CI, and the time of the test suite no longer does.
**Depends on**: Phase 95
**Requirements**: GATE-03, GATE-04
**GitHub issue**: #304
**Success Criteria** (what must be TRUE):
  1. `cargo clippy --all-targets --no-default-features -- -D warnings` passes.
  2. A CI job runs that command and is green on PR #302.
  3. `build-perf-gate` still prints baseline, current value and difference for `test_suite_s`, but never fails because of it; the other metrics still fail the job.

**Phase gate**: standard gate (see Milestone Notes).
**Notes**:
  - Decisions D-01, D-08 and D-09 are in `96-CONTEXT.md`, taken from the discussion of the former Phase 95 (#303 and #304 together).
  - Verifying this phase closes #304.

**Plans**: 2/2 plans executed

Plans:
**Wave 1**
- [x] 96-01-PLAN.md — Tracer: disabled log macros that use their arguments, two lint fixes and the CI job `clippy_no_default`; then `test_suite_s` report-only in `build-perf-gate` (GATE-03, GATE-04)

**Wave 2** *(blocked on Wave 1 completion)*
- [x] 96-02-PLAN.md — CHANGELOG, contributor docs and the phase gate (GATE-03, GATE-04)

### Phase 96.1: Fix the Flaky Baldwinian Penalty Test (INSERTED)

**Goal**: The unit test job of PR #302 no longer fails by chance: the cause of the flaky Baldwinian test is known and fixed where it is.
**Depends on**: Phase 96
**Requirements**: TEST-01
**GitHub issue**: #313
**Success Criteria** (what must be TRUE):
  1. The cause of the failures of `adaptive_prices_the_refined_objective_on_the_own_violation` is known, and fixed in the library if the engine is at fault.
  2. The test passes in at least 1000 runs in a row, without a wider tolerance, `#[ignore]` or retries.
  3. A test that hits the failing case in every run covers it.
  4. The fix is merged into `milestone/v3.2.0`.

**Phase gate**: standard gate (see Milestone Notes).
**Notes**:
  - Already diagnosed and fixed with `/gsd-debug`: commit `3c66655`, merged in `c107c1b`. The test was at fault, not the engine: it took the stored best of the initial population (a copy with age 0) for offspring. Only `tests/test_constraints.rs` changes. Record: `.planning/debug/resolved/313-flaky-baldwinian-adaptive.md` (local, not versioned).
  - Verifying this phase closes #313.

**Plans**: none (fixed through `/gsd-debug`; see `96.1-VERIFICATION.md`)

### Phase 97: Close the Per-Run RNG Review Findings

**Goal**: The reproducibility guarantee of seeded runs holds as documented, its remaining limits are written down, and a change in the migration draws fails a test.
**Depends on**: Phase 96.1
**Requirements**: REV-01, REV-02, REV-03, REV-04, REV-05
**GitHub issue**: #305
**Success Criteria** (what must be TRUE):
  1. WR-01: a queued rayon job that runs on a worker while user code waits no longer consumes the waiting item's stream, or the limit is stated in `docs/configuration.md` ("Limits of the guarantee") with the reason for not fixing it.
  2. WR-02 (remainder): a pinned test fails when the migration draws change; the zdt1 golden checks more than the front size.
  3. WR-03: the island loop bodies are shared across the `parallel` cfg gates in `src/engines/island/mod.rs` and `src/engines/island/nsga2.rs`; only the iterator expression is duplicated.
  4. IN-01: the seed-holder thread in `tests/test_rng_isolation.rs` stops when an assertion fails. IN-02: the `rng` module docs name `IslandGa::initialize()` as an exception to the 3.1 behaviour.
  5. Existing seeded pins pass unchanged, or any re-pin is deliberate and documented in CHANGELOG and MIGRATION.

**Phase gate**: standard gate (see Milestone Notes).
**Notes**:
  - Findings are described in `94-REVIEW.md` and `94-REVIEW-DISPOSITION.md`.
  - Pin the migration draws (WR-02) before sharing the loop bodies (WR-03), so the refactor is checked by the pin.
  - Verifying this phase closes #305.

**Plans**: 2/2 plans executed

Plans:
**Wave 1**
- [x] 97-01-PLAN.md — Tracer: migration pins over all islands and a noisy IslandNsga2Ga pin; then the zdt1 golden over the front points, and the shared closure in the initial evaluation of IslandNsga2Ga (REV-02, REV-03)

**Wave 2** *(blocked on Wave 1 completion)*
- [x] 97-02-PLAN.md — The limit of seeded runs in the docs, final state of the Phase 94 findings and the phase gate (REV-01, REV-04, REV-05)

### Phase 98: Pre-Release Audit Defects

**Goal**: Features the crate already exposes do what their documentation says, instead of having no effect.
**Depends on**: Phase 97
**Requirements**: DEF-01, DEF-02, DEF-03, DEF-04, DEF-05
**GitHub issue**: #306
**Success Criteria** (what must be TRUE):
  1. Each defect in #306 has been reproduced, with a test that failed before its fix; any that no longer reproduces is recorded as already solved, with a test that proves it.
  2. `MultiUniqueChromosome` runs in an engine, and `MultiCaseFitness` and `GroupAware` are deprecated and point to `VectorFitness` and `LinearChromosome::group_ranges()` (reworded 2026-12-25, D-10).
  3. `CmaObserver`, `PsoObserver` and `EdaObserver` are notified during runs of their engines.
  4. Roulette selection returns couples when the total fitness is not positive; `SmsEmoaGa` works with more than 2 objectives; `learning_rate` and `c` of `AosStrategy` change the result.
  5. The public API is not broken (`cargo semver-checks`), and the user-visible changes are in CHANGELOG, MIGRATION and `docs/`.

**Phase gate**: standard gate (see Milestone Notes).
**Notes**:
  - Reproduce first. The roulette defect may already be solved by the selection direction fix in 3.2.0.
  - The largest of Phases 95-104, with mostly independent defects: plan them as separate plans. If wiring `MultiCaseFitness` / `GroupAware` proves to be a feature and not a fix, raise it with the user before building it.
  - Seeded results may change only where a defect affected them, and each such change is documented.
  - The standard and lexicase run loops are still separate here (merged in Phase 102): a fix in the `Ga` run loop goes into both, with a pin for each path.
  - Verifying this phase closes #306.

**Plans**: 8/8 plans executed

Plans:
**Wave 1**
- [x] 98-01-PLAN.md — Tracer: `Ga` runs `MultiUniqueChromosome` with a template, from the random start and with `MultiGroupPmx`; Swap and Inversion stay inside a group (DEF-01, starts with a decision about the builder name)
- [x] 98-03-PLAN.md — `CmaObserver`, `PsoObserver` and `EdaObserver` called by their engines (DEF-02)
- [x] 98-04-PLAN.md — Roulette and stochastic universal sampling with zero or negative fitness (DEF-03)
- [x] 98-05-PLAN.md — Exact hypervolume for 2 or more objectives and `SmsEmoaGa` with 3 (DEF-04)
- [x] 98-06-PLAN.md — `learning_rate` and `c` of `AosStrategy` scale the step (DEF-05)

**Wave 2** *(blocked on 98-01)*
- [x] 98-02-PLAN.md — The template at every creation site of both run loops, `MultiGroupOx` and `Rejuvenate`, `Insertion` rejected (DEF-01)

**Wave 3** *(blocked on 98-01 and 98-02)*
- [x] 98-08-PLAN.md — Guides for `MultiUniqueChromosome` in `Ga`: runnable example, operators, limits (DEF-01)

**Wave 4** *(blocked on Waves 1 to 3)*
- [x] 98-07-PLAN.md — Deprecate `MultiCaseFitness` and `GroupAware`, CHANGELOG, MIGRATION, phase gate and public API check (DEF-01 to DEF-05)

### Phase 99: Multi-Objective Fitness as Closures

**Goal**: Users give `Nsga2Ga` and `IslandNsga2Ga` their objectives as closures that capture data, without writing a chromosome type or using global state.
**Depends on**: Phase 98
**Requirements**: MOF-01, MOF-02
**GitHub issue**: #309
**Success Criteria** (what must be TRUE):
  1. A builder on `Nsga2Ga` and on `IslandNsga2Ga` takes the objective closures and works with the built-in chromosomes.
  2. A test (or example) runs each engine with closures that capture problem data, with no custom chromosome type and no global state.
  3. Runs that do not use the builder are unchanged, and the public API is only extended (`cargo semver-checks`).

**Phase gate**: standard gate (see Milestone Notes).
**Notes**:
  - Verifying this phase closes #309.

**Plans**: 0 plans

Plans:
- [ ] TBD (run /gsd-plan-phase 99 to break down)

### Phase 100: Stagnation and Convergence Stopping for IslandGa

**Goal**: `IslandGa` stops on the stagnation limit and the convergence threshold the user configured, and says so.
**Depends on**: Phase 99
**Requirements**: STOP-01, STOP-02, STOP-03
**GitHub issue**: #310
**Success Criteria** (what must be TRUE):
  1. `IslandGa` honours the stagnation limit and reports `TerminationCause::StagnationReached`.
  2. `IslandGa` honours the convergence threshold and reports `TerminationCause::ConvergenceReached`.
  3. Both are tested under minimisation and maximisation.
  4. MIGRATION records the behaviour change for configurations that already set them.

**Phase gate**: standard gate (see Milestone Notes).
**Notes**:
  - Both `TerminationCause` variants already exist, so locked decision 2 (no new variants) holds.
  - Settle in planning which island configuration supplies the values (Phase 92 D-01 uses the first one for the time limit) and whether the criteria apply per island or to the whole run.
  - Verifying this phase closes #310.

**Plans**: 0 plans

Plans:
- [ ] TBD (run /gsd-plan-phase 100 to break down)

### Phase 101: Warm Start for Island and NSGA-II Engines

**Goal**: Users can start `IslandGa`, `Nsga2Ga` and `IslandNsga2Ga` from known solutions, as they can with `Ga`.
**Depends on**: Phase 100
**Requirements**: WARM-01, WARM-02
**GitHub issue**: #311
**Success Criteria** (what must be TRUE):
  1. `with_seeds` exists on the three engines with the same semantics as `Ga::with_seeds`, and a test per engine shows the seeds in the initial population.
  2. Runs with an RNG seed and no `with_seeds` call are unchanged: existing pins pass without re-pinning.

**Phase gate**: standard gate (see Milestone Notes).
**Notes**:
  - Settle in planning how seeds are distributed over the islands.
  - Verifying this phase closes #311.

**Plans**: 0 plans

Plans:
- [ ] TBD (run /gsd-plan-phase 101 to break down)

### Phase 102: One Run Loop for Standard and Lexicase

**Goal**: A fix to the `Ga` run loop is written once and applies to standard and lexicase selection alike.
**Depends on**: Phase 101
**Requirements**: LOOP-01
**GitHub issue**: #307
**Success Criteria** (what must be TRUE):
  1. `run_with_callback` and `run_lexicase_with_callback` in `src/engines/ga/mod.rs` delegate to one parameterized inner loop, and the consolidation TODO is gone.
  2. The public API is unchanged (`cargo semver-checks`).
  3. Seeded results of both paths are unchanged: the existing pins pass without re-pinning.

**Phase gate**: standard gate (see Milestone Notes).
**Notes**:
  - Behaviour-preserving refactor: no fixes in this phase. Defects found on the way go to a new issue.
  - Check that both paths have enough pins before refactoring; add the missing ones first.
  - All `GaObserver` notification points are kept, in the same order (CLAUDE.md, Observability).
  - Goes before Phase 103: `Ga` evaluates fitness inside both run loops, so the counter is then written once.
  - Verifying this phase closes #307.

**Plans**: 0 plans

Plans:
- [ ] TBD (run /gsd-plan-phase 102 to break down)

### Phase 103: Real Fitness Evaluation Count

**Goal**: Users read how many fitness evaluations really ran, instead of estimating it from generations and population size.
**Depends on**: Phase 102
**Requirements**: EVAL-01, EVAL-02
**GitHub issue**: #312
**Success Criteria** (what must be TRUE):
  1. The cumulative number of evaluations is readable during and after a run for `Ga`, `IslandGa`, `Nsga2Ga` and `IslandNsga2Ga`.
  2. Tests compare it with a counting fitness function, including runs of `Ga` with the fitness cache, a surrogate and local search.
  3. The public API is only extended: existing struct literals of `GenerationStats` still compile (`cargo semver-checks`).

**Phase gate**: standard gate (see Milestone Notes).
**Notes**:
  - `GenerationStats` has public fields, so a new field would break struct literals. `RunOutcome` has private fields and can grow. Settle the route in planning.
  - Memetic runs already count local search evaluations (`src/engines/ga/memetic.rs`); include them in the total.
  - Verifying this phase closes #312.

**Plans**: 0 plans

Plans:
- [ ] TBD (run /gsd-plan-phase 103 to break down)

### Phase 104: Build-Perf Baseline and Release Close-Out

**Goal**: The milestone is ready to release: `build-perf-gate` is green for a known reason, measured with all v3.2.0 code in, and the documentation matches what ships.
**Depends on**: Phase 103
**Requirements**: GATE-01, GATE-02, REL-01
**GitHub issue**: #303
**Success Criteria** (what must be TRUE):
  1. The cause of both `build-perf-gate` differences (`test_suite_s` 305.2 s → 375.3 s, `dep_count` 71 → 80) is confirmed by measurement and recorded, separating time spent in new tests from any slowdown of existing ones.
  2. `build-perf-gate` is green on PR #302, by fixing the regression or by a baseline captured on the CI runner with the reason recorded.
  3. All docs, CHANGELOG `[3.2.0]` and MIGRATION are audited against the shipped changes of Phases 90-103, the CHANGELOG date is the real release date, and the description of PR #302 covers the new phases.

**Phase gate**: standard gate (see Milestone Notes).
**Notes**:
  - Decisions D-02 to D-07 are in `104-CONTEXT.md`, taken from the discussion of the former Phase 95.
  - Already known: `dep_count` rises because `serde_stacker` became a dev-dependency in Phase 90 and `cargo tree` counts dev-dependencies; the default runtime dependency count is unchanged.
  - Commit `30148bf` already raised the baseline to `dep_count` 80 and `test_suite_s` 395. The 395 is the CI measurement (375 s) plus about 5%, not a captured value, and the cause of the slower suite was not measured. Criterion 1 is still open.
  - `test_suite_s` is report-only from Phase 96 on (D-01). Until then it may turn `build-perf-gate` red.
  - Runs last so the baseline covers all the code. Verifying this phase closes #303.

**Plans**: 0 plans

Plans:
- [ ] TBD (run /gsd-plan-phase 104 to break down)

## Progress

**Execution Order:**
Phases execute in numeric order (90 → 91 → 92 → 93 → 94 → 95 → 96 → 96.1 → 97 → … → 104). After Phase 90, Phases 91 and 92 may run in parallel, and Phase 93 may run in parallel with Phase 92 once Phase 91 is done; Phase 94 follows both 92 and 93. Phases 95-104 run one after another.

| Phase | Plans Complete | Status | Completed |
|-------|----------------|--------|-----------|
| 90. MSRV Raise to 1.95 | 3/3 | Complete | 2026-12-24 |
| 91. Constraint Handling After Generation 0 | 3/3 | Complete | 2026-12-22 |
| 92. Wall-Clock Limit & Cooperative Stop for Island and NSGA-II | 3/3 | Complete | 2026-12-22 |
| 93. Per-Run RNG Context for Ga | 6/6 | Complete | 2026-12-24 |
| 94. Per-Run RNG for Island and NSGA-II Engines | 4/4 | Complete | 2026-12-24 |
| 95. Operator Compatibility Checks for Island and NSGA-II | 2/2 | Complete | 2026-12-24 |
| 96. Clippy Gate Without Default Features | 2/2 | Complete | 2026-12-24 |
| 96.1. Fix the Flaky Baldwinian Penalty Test (INSERTED) | 0/0 | Complete | 2026-12-25 |
| 97. Close the Per-Run RNG Review Findings | 2/2 | Complete | 2026-12-25 |
| 98. Pre-Release Audit Defects | 8/8 | Complete | 2026-12-25 |
| 99. Multi-Objective Fitness as Closures | 0/0 | Not started | - |
| 100. Stagnation and Convergence Stopping for IslandGa | 0/0 | Not started | - |
| 101. Warm Start for Island and NSGA-II Engines | 0/0 | Not started | - |
| 102. One Run Loop for Standard and Lexicase | 0/0 | Not started | - |
| 103. Real Fitness Evaluation Count | 0/0 | Not started | - |
| 104. Build-Perf Baseline and Release Close-Out | 0/0 | Not started | - |

*Progress for shipped milestones is preserved in `.planning/milestones/` (v3.1.0: `v3.1.0-ROADMAP.md`; Phases 1-84: `v3.0.0-ROADMAP.md`).*
