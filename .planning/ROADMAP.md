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
