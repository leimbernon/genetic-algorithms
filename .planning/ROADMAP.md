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
- 🚧 **v3.1.0 — f32 Support & Pluggable Local Search** — Phases 85-89 (in progress)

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

### 🚧 v3.1.0 — f32 Support & Pluggable Local Search (Phases 85-89) — IN PROGRESS

**Milestone Goal:** Make the library usable with f32 genes (including Genetic Programming) and make the memetic GA practical through user-defined and built-in permutation local search that is observable through `GenerationStats` and `GaObserver`. Additive-only minor release — no breaking changes.

**Phase numbering:** sequential (`phase_id_convention` default — `.planning/config.json` is absent), continuing from v3.0.0 which ended at Phase 84.

- [ ] **Phase 85: f32 for Real-Valued Operators & Engines** — `RealGene` for `Range<f32>` / `MultiRange<f32>`; operator × gene-type coverage; bounds-safe f32; f32 convergence + checkpoint round-trip; f64 golden tests unchanged (#293)
- [ ] **Phase 86: GP with f32 Terminals** — Additive `MathNode32`; native `&[f32]` evaluation; non-finite fitness sanitisation; runnable f32 symbolic-regression example (#293)
- [ ] **Phase 87: Pluggable Local Search Foundation** — Extract `memetic.rs`; object-safe `ChromosomeLocalSearch<U>` + `LocalSearchContext`; deterministic per-call RNG; legacy enum adapters; strict error propagation; `HillClimbing` fixes (#294)
- [ ] **Phase 88: Local Search Statistics & Observer** — `LocalSearchStats` on `GenerationStats`; `on_local_search` hook forwarded by Composite/Log/Tracing/Metrics observers (#295)
- [x] **Phase 89: Permutation Local Search & TSP Memetic Example** — `PermutationHillClimbing`, `SimulatedAnnealing`, delta-evaluation hook, build-time guard, TSP example, benchmark, docs (#296, #153) (completed 2026-12-14)

**Execution tracks:** the f32 track (85 → 86) and the local-search track (87 → 88 → 89) share no source files and may run in parallel. Inside the local-search track the chain is strict.

## v3.1.0 Milestone Notes

**Branch and versioning**
- Work lands on `milestone/v3.1.0` (create from `main` if absent). The **first commit on that branch bumps `Cargo.toml` `version` to `3.1.0`**, before any phase work is merged (CLAUDE.md rule; recorded in Phase 85 notes). `feat/<issue>` branches are cut from the milestone branch and PRs target it, never `main`.
- Additive-only minor release: new traits, builder methods, enum variants (with `Copy` payloads), `#[serde(default)]` fields, default no-op observer hooks. Run `cargo semver-checks` before milestone close (research recommendation).

**Standard phase gate (every phase)**
`cargo test`, `cargo test --features serde`, `cargo clippy`, zero rustdoc warnings (`cargo doc --no-deps`), `cargo check --target wasm32-unknown-unknown`, plus `cargo test --test golden_tests` and the CI feature matrix. New test files under `tests/<dir>/` must be declared in their harness (`test_operations.rs` / `test_engines.rs`). Avoid MSRV-1.82 APIs (`is_none_or`, `is_sorted`). MSRV stays 1.81.0; no new dependencies.

**Locked decisions** (settled before roadmap creation; plans must not reopen them)

| # | Decision | Req |
|---|----------|-----|
| 1 | Local search sees **penalised** fitness: the operator receives an uncached fitness function that already returns penalised fitness, and the engine does not penalise the result again (refined by Phase 87 D-01) | LS-07 |
| 2 | Legacy `HillClimbing` is **fixed** to honour `ProblemSolving::Maximization` and `LocalSearchConfiguration.hill_climbing`; CHANGELOG "fixed" entry; seeded results of existing memetic users change because the RNG source moves to `ctx.rng` | LS-09 |
| 3 | **Strict error propagation on ALL local-search paths** (custom operators and legacy enum): first error by candidate index stops the run with a `GaError`, the affected individual is restored first, and the fitness-function `.expect()` becomes `ConfigurationError`. Supersedes the research recommendation to silent-skip the legacy path; CHANGELOG "changed" entry | LS-08 |
| 4 | **Delta-evaluation hook ships in v3.1.0** (optional; operators fall back to full evaluation on `None`; implemented as structs, not enum variants) | PLS-04 |
| 5 | `LocalSearchContext` carries **`problem_solving`**, is `#[non_exhaustive]` with `new(..)`, and exposes `is_better` / `expired` helpers (deliberate deviation from the #294 text) | LS-02 |
| 6 | `best_delta`: **positive = improvement** for both minimisation and maximisation; initialised `0.0`; always finite; measured before any Baldwinian restore | LSS-02 |
| 7 | Configured-but-skipped generations report **`Some(zeroed)`** `LocalSearchStats`; `None` only when local search is off | LSS-01 |
| 8 | GP f32 is an **additive `MathNode32`** primitive set; the `GpNode` trait is unchanged; fitness stays f64; a generic GP value type is deferred to v4 | GPF-01 |

**Settle during phase planning** (not locked)
- TSP example name: `tsp_local_search` (STACK.md manifest entry, `required-features = ["logging"]`) vs `tsp_memetic` (ARCHITECTURE.md). Default to `tsp_local_search`; decide once in Phase 89 planning.
- Local-search test layout: `tests/operations/test_local_search.rs` vs the existing `tests/engines/local_search.rs`. Decide once in Phase 87 planning.
- Whether `on_local_search` fires only when `applied > 0` (research recommendation) — Phase 88 planning.
- `Probabilistic` application strategy keeps `make_rng()` so seeded golden tests do not shift (recommended) — Phase 87 planning.
- Phase 86 design spike: confirm the user needs f32 constants/terminals only, not f32-native evaluation for speed/memory (the latter needs a parallel trait and is out of scope per locked decision 8).

**GitHub issue sync:** #293 spans Phases 85 and 86 — close it only after Phase 86 is verified, not after Phase 85. #294 → Phase 87, #295 → Phase 88, #296 and #153 → Phase 89.

**Requirement coverage:** 31/31 mapped, each to exactly one phase.

| Category | Requirements | Phase |
|----------|--------------|-------|
| F32 | F32-01 … F32-05 (5) | 85 |
| GPF | GPF-01 … GPF-04 (4) | 86 |
| LS | LS-01 … LS-10 (10) | 87 |
| LSS | LSS-01 … LSS-05 (5) | 88 |
| PLS | PLS-01 … PLS-07 (7) | 89 |

## Phase Details

### Phase 85: f32 for Real-Valued Operators & Engines
**Goal**: Users can run every real-valued operator and every `RealGene` engine on `f32` genes with the same ergonomics as `f64`, while all existing `f64` behaviour stays byte-identical.
**Depends on**: Nothing (first phase)
**Requirements**: F32-01, F32-02, F32-03, F32-04, F32-05
**GitHub issue**: #293 (part 1 of 2 — do not close until Phase 86 is verified)
**Success Criteria** (what must be TRUE):
  1. User can build chromosomes from `Range<f32>` / `MultiRangeGenotype<f32>` and run DE, Scatter Search, CMA-ES, PSO and EDA on them; `RealGene` keeps its f64 API so existing f64 code compiles unchanged.
  2. Every real-valued mutation and crossover operator (including Cauchy, Lévy, Uniform, Creep, SelfAdaptiveGaussian, UNDX, SPX, PCX) runs on f32 chromosomes, proven by an operator × gene-type coverage test that fails if an operator is missing.
  3. After any operator or engine step, every f32 gene is within its bounds and finite (checked by bounds-safety tests across all operators and engines).
  4. A GA and each `RealGene` engine converge on an f32 benchmark problem within f32 tolerances, and an f32 chromosome round-trips through a `serde` checkpoint and resumes.
  5. All existing f64 golden tests pass byte-identical after the change.
**Phase gate**: standard gate (see Milestone Notes), with `cargo test --test golden_tests` after every operator change.
**Notes**:
  - **Milestone prerequisite:** the first commit on `milestone/v3.1.0` bumps `Cargo.toml` to `3.1.0`; no phase work merges before it exists.
  - Most plumbing already exists (`*Convertible` traits, `try_type!(f32)`); the real gaps are `RealGene` impls for `Range<f32>` / `MultiRangeGenotype<f32>` (macro) and the operator verification sweep.
  - Engine internals (CMA-ES covariance, PSO velocity, EDA, DE state) stay f64. Clamp in f64, then narrow to f32; reject non-finite values.
  - Add f32 impls beside the f64 code so golden-test RNG order is untouched.
  - Tests use f32 tolerances (`F32_TOL`, about 1e-4 relative), never f64 tolerances. Research flag (MEDIUM): CMA-ES/PSO/Scatter re-read state from f32-quantised genes, so tolerances need empirical tuning; an f64 shadow state is a follow-up only if needed.
  - Docs: `real_gene.rs` module doc and `docs/traits.md`.
**Plans**: 1/5 plans executed

Plans:
**Wave 1**
- [x] 85-01-PLAN.md — Tracer: pin f64 fingerprints first, then `RealGene` for `Range<f32>`/`MultiRangeGenotype<f32>` (macro) end-to-end through CMA-ES and `Ga`; RealGene f32 contract tests (wave 1)

**Wave 2** *(blocked on Wave 1 completion)*
- [ ] 85-02-PLAN.md — f32-only non-finite guard `narrow_keep_finite` at the 9 mutation narrowing sites + f32 bounds/NaN-parameter tests (wave 2)
- [ ] 85-04-PLAN.md — DE/Scatter/PSO/EDA (+ MultiRange, CMA precision floor) f32 convergence and out-of-box bounds tests; f32 serde checkpoint round-trip/resume/malformed-input (wave 2)

**Wave 3** *(blocked on Wave 2 completion)*
- [ ] 85-03-PLAN.md — Guard the 6 real-valued crossovers + compile-time-exhaustive operator × {f32, f64} coverage matrix (wave 3)

**Wave 4** *(blocked on Wave 3 completion)*
- [ ] 85-05-PLAN.md — RealGene rustdoc + `docs/traits.md` + engine docs + CHANGELOG; full phase gate incl. wasm32 (wave 4)

### Phase 86: GP with f32 Terminals
**Goal**: Users can build, evaluate and evolve Genetic Programming trees whose constants and variables are `f32`, without any change to the existing `GpNode` trait or to f64 GP code.
**Depends on**: Phase 85
**Requirements**: GPF-01, GPF-02, GPF-03, GPF-04
**GitHub issue**: #293 (part 2 of 2 — closes the issue once verified)
**Success Criteria** (what must be TRUE):
  1. User can build a GP program whose constants and variables are f32 using the additive `MathNode32` primitive set, and existing f64 GP code compiles and behaves unchanged.
  2. User can evaluate an f32 program tree natively on `&[f32]` inputs and get an f32 result.
  3. A GP run whose f32 evaluation overflows to inf/NaN completes with well-defined selection and sorting (non-finite fitness is sanitised).
  4. `cargo run --example gp_symbolic_regression_f32` fits a target function and reports the best program and its error.
**Phase gate**: standard gate (see Milestone Notes).
**Notes**:
  - Start with a short design spike confirming scope (locked decision 8): `MathNode32` has `Const(f32)`, a widening `evaluate` at the unchanged `GpNode::evaluate(&[f64]) -> f64` boundary, and an inherent f32 `eval_with_vars`. No per-node allocation in any default method.
  - Fitness stays f64. Sanitise non-finite fitness before selection/sorting so NaN cannot scramble comparisons.
  - Depends on Phase 85 for the shared f32 test conventions (`F32_TOL`) and the f32 section of the docs.
  - Verifying this phase closes #293.
**Plans**: 3/3 plans created

Plans:
**Wave 1**
- [ ] 86-01-PLAN.md — Tracer: MathNode32 primitive set, GpNode impl, eval_with_vars, sanitize_f32_fitness, f32 example end-to-end (wave 1)

**Wave 2** *(blocked on Wave 1 completion)*
- [ ] 86-02-PLAN.md — MathNode32 GpNode tests, eval_with_vars tests, GpGa<MathNode32> integration, ProtectedDiv threshold, serde round-trip (wave 2)

**Wave 3** *(blocked on Wave 2 completion)*
- [ ] 86-03-PLAN.md — docs/gp.md MathNode32 section, CHANGELOG entry, rustdoc verification (wave 3)

### Phase 87: Pluggable Local Search Foundation
**Goal**: Users can plug their own object-safe local-search operator into `Ga`, with deterministic per-call randomness, correct fitness and min/max semantics, strict error handling and working Lamarckian/Baldwinian modes — while existing `LocalSearch` enum users keep working.
**Depends on**: Nothing (first phase of the local-search track; independent of Phases 85-86)
**Requirements**: LS-01, LS-02, LS-03, LS-04, LS-05, LS-06, LS-07, LS-08, LS-09, LS-10
**GitHub issue**: #294
**Success Criteria** (what must be TRUE):
  1. User can implement `ChromosomeLocalSearch<U>` for their own type, register it with `Ga::with_local_search_operator(Arc<dyn ...>)`, and run it under every existing `LocalSearchApplicationStrategy`; existing `LocalSearch` enum configurations run unchanged through concrete adapters.
  2. The operator receives a `LocalSearchContext` with a per-call RNG, the generation, an optional deadline and `ProblemSolving` (plus `is_better` / `expired` helpers), and with a stochastic operator the local-search step produces identical results at 1 and 4 threads for the same seed, generation and input population, while two seeded whole runs are identical on 1 thread (whole-run multi-thread determinism is out of scope: crossover/mutation RNG depends on call order; documented).
  3. Lamarckian mode keeps the improved DNA; Baldwinian mode keeps the operator's fitness and restores the original DNA; with constraint functions configured, local search compares and stores penalised fitness.
  4. After `max_duration_secs` has passed no new local-search calls start (deadline is `None` on wasm32), and a local-search error from any path stops the run with a `GaError` after restoring the affected individual; a missing fitness function yields `ConfigurationError`, not a panic.
  5. The built-in `HillClimbing` improves solutions under `ProblemSolving::Maximization` and honours `LocalSearchConfiguration.hill_climbing`; the `local_search` module docs match the real type; a runnable example shows a custom operator on a `UniqueChromosome`.
**Phase gate**: standard gate (see Milestone Notes), with `cargo test --test golden_tests` confirming the extraction step changes no behaviour.
**Notes**:
  - **Extract first.** Move the duplicated memetic block (two run loops) verbatim into `src/engines/ga/memetic.rs` as a behaviour-preserving step, verified against existing local-search and golden tests, before any new behaviour lands.
  - Add a pure keyed RNG `rng::make_rng_stream(seed, generation, index)` (splitmix mixer on offspring index; never touches the global `COUNTER`). Test it as a pure function; put determinism tests in an isolated test binary (the global seed races other tests) and include a 4-thread test. Document that `SmallRng` output differs between wasm32 and native.
  - The operator `Arc<dyn ChromosomeLocalSearch<U>>` lives on the `Ga` struct, not in `GaConfiguration` (which is `Clone + PartialEq + serde`). `with_local_search_operator` must `get_or_insert_with(LocalSearchConfiguration::default)`; a user operator takes precedence over the enum.
  - Adapters are concrete (`LocalSearch` enum, `HillClimbingConfig`, `LegacyLocalSearch<T>` newtype) — never a blanket impl (coherence overlap). Add `_assert_object_safe` and `Send + Sync` compile tests. Keep the legacy `LocalSearchOperator` impl byte-for-byte for direct callers.
  - Deadline plumbing uses `try_from_secs_f64` / `checked_add`, gated with `#[cfg(not(target_arch = "wasm32"))]`; operators poll `ctx.expired()` and never write cfgs themselves.
  - Strict error policy and penalised local-search fitness are locked decisions 1-3; add CHANGELOG "fixed" (HillClimbing) and "changed" (error propagation) entries. Fix the module doc at `src/engines/ga/mod.rs:61`.
  - Suggested order inside the phase: extraction → RNG stream + trait/context/adapters/builder → behaviour fixes (HillClimbing, errors, penalties) → docs and example.
**Plans**: 7/7 plans executed

Plans:
**Wave 1**
- [x] 87-01-PLAN.md — Tracer: pin local-search behaviour before any `src/` edit, then move the duplicated memetic block verbatim into `memetic.rs` (wave 1)

**Wave 2** *(blocked on Wave 1 completion)*
- [x] 87-02-PLAN.md — Operator contract: `ChromosomeLocalSearch` trait, `LocalSearchContext`, `make_rng_stream` (wave 2)

**Wave 3** *(blocked on Wave 2 completion)*
- [x] 87-03-PLAN.md — `with_local_search_operator`, concrete adapters, one clone-and-merge step in `Ga`, determinism tests (wave 3)

**Wave 4** *(blocked on Wave 3 completion)*
- [x] 87-04-PLAN.md — `build()` checks, strict errors in both loops, revert of worse results, debug stale-fitness check, deadline, checkpoint resume (wave 4)

**Wave 5** *(blocked on Wave 4 completion)*
- [x] 87-05-PLAN.md — Direction-aware penalty helper at every site and penalised fitness for operators (wave 5)

**Wave 6** *(blocked on Wave 5 completion)*
- [x] 87-06-PLAN.md — `HillClimbing` honours Maximization and its configuration, `Range<f32>` support, baseline re-captured (wave 6)

**Wave 7** *(blocked on Wave 6 completion)*
- [x] 87-07-PLAN.md — N-Queens custom-operator example, docs, CHANGELOG, full phase gate (wave 7)

### Phase 88: Local Search Statistics & Observer
**Goal**: Users can see exactly what local search did each generation — through `GenerationStats` and through `GaObserver` — with no cost when local search is disabled and no break for existing observers or checkpoints.
**Depends on**: Phase 87
**Requirements**: LSS-01, LSS-02, LSS-03, LSS-04, LSS-05
**GitHub issue**: #295
**Success Criteria** (what must be TRUE):
  1. After a memetic run, `GenerationStats.local_search` is `Some(LocalSearchStats { applied, improved, improvements, best_delta, evaluations, elapsed })` for every generation where local search is configured (zeroed on skipped generations) and `None` when local search is off.
  2. `best_delta` is positive when local search improved the best result under both minimisation and maximisation, and is always finite, so stats serialise cleanly.
  3. A user's `GaObserver` receives `on_local_search` (default no-op, so existing observers still compile), and `CompositeObserver`, `LogObserver`, `TracingObserver` and `MetricsObserver` forward or emit it.
  4. `evaluations` includes fitness calls made by a custom operator through the fitness function it was given.
  5. With local search disabled there is no measurable overhead, a v3.0.0 checkpoint still loads, and `GenerationStats` has `Default` with the struct-literal change noted in MIGRATION/CHANGELOG.
**Phase gate**: standard gate (see Milestone Notes), plus `cargo test --features observer-tracing` / `observer-metrics` builds and `cargo semver-checks`.
**Notes**:
  - Builds on the single extracted memetic call site and per-candidate outcomes from Phase 87.
  - Use an indexed parallel collect followed by a sequential reduce: deterministic stats, no shared atomics in the hot path. Evaluation counting is a wrapper around the raw fitness function.
  - `GenerationStats` gains `Default` and `#[serde(default)] local_search`; update the 4 in-repo struct literals. Add a v3.0.0-checkpoint load test and CHANGELOG/MIGRATION notes (follows the `cache_hits` precedent).
  - Measure `best_delta` before a Baldwinian restore; pin its sign with tests under both directions and both Lamarckian/Baldwinian modes.
  - Update every observer fan-out (Composite, Log, Tracing, Metrics) — a missed forward is the classic silent bug. Benchmark with and without local search to confirm zero overhead.
**Plans**: 4/4 plans executed

Plans:
**Wave 1**
- [x] 88-01-PLAN.md — Tracer: LocalSearchStats struct + GenerationStats extension + Default derives + 4 struct literal updates (wave 1)

**Wave 2** *(blocked on Wave 1 completion)*
- [x] 88-02-PLAN.md — refine_offspring stats collection with evaluation counting wrapper + best_delta sign logic + local_search_step return type (wave 2)

**Wave 3** *(blocked on Wave 1 completion)*
- [x] 88-03-PLAN.md — GaObserver::on_local_search hook + CompositeObserver fan-out + Log/Tracing/MetricsObserver implementations (wave 3)

**Wave 4** *(blocked on Wave 2 + Wave 3 completion)*
- [x] 88-04-PLAN.md — Generation loop integration (both loops) + hook firing (applied > 0) + checkpoint compat + CHANGELOG/MIGRATION (wave 4)

### Phase 89: Permutation Local Search & TSP Memetic Example
**Goal**: Users can improve `UniqueChromosome` permutations with built-in hill climbing and simulated annealing inside a memetic GA, and see it beat a plain GA on a TSP example.
**Depends on**: Phase 87, Phase 88
**Requirements**: PLS-01, PLS-02, PLS-03, PLS-04, PLS-05, PLS-06, PLS-07
**GitHub issues**: #296, #153
**Success Criteria** (what must be TRUE):
  1. User can apply `PermutationHillClimbing` with `Swap`, `Insertion`, `TwoOpt` or `Mixed` neighbourhoods and `FirstImprovement` / `BestImprovement` acceptance (optional sample size), and it never worsens fitness.
  2. User can apply `SimulatedAnnealing` (geometric cooling, `exp(-delta/T)` acceptance, optional auto-calibrated initial temperature) and it returns the best solution seen, under both minimisation and maximisation.
  3. Every result is a valid permutation (same alphabet, no duplicates); both operators stop promptly once the deadline passes; an optional delta-evaluation hook is used when supplied and the operators fall back to full evaluation when it returns `None`.
  4. Using a permutation operator on a non-permutation chromosome is rejected at `build()` with a clear error.
  5. On a small TSP instance the memetic GA beats the plain GA at equal generations (10-iteration retry test), `cargo run --example tsp_local_search` runs it, a divan benchmark compares GA vs memetic GA, and `docs/` covers the permutation operators.
**Phase gate**: standard gate (see Milestone Notes), plus `cargo bench --bench local_search --no-run` compiles.
**Notes**:
  - New files under `src/operations/local_search/` (`neighbourhood`, `permutation_hill_climbing`, `simulated_annealing`); keep `local_search.rs` as the parent file (adding `mod.rs` causes E0761). New `LocalSearch` enum variants carry small `Copy` configs; the delta hook uses structs (locked decision 4).
  - Moves are reorder-only and in place with undo (`swap`, `rotate`, `reverse`), so validity holds by construction; handle n < 2 (swap) and n < 3 (2-opt). Guard misuse with `OperatorCompat::is_permutation_encoding()` at `Ga::build()`.
  - SA routes every acceptance test through the single tested `gain()` helper so maximisation is not inverted; returns best-so-far; T0 calibration is scale-free and cooling is budget-derived (chi0 ≈ 0.3-0.5 and alpha are literature-range guesses — tune against the benchmark). `Mixed` is a VND cascade for hill climbing and a random move type per step for SA.
  - Poll `ctx.expired()` inside loops and cap neighbourhood size. Retry-loop TSP test (up to 10 attempts) to avoid flakiness; wire all new test files into their harness.
  - Deliverables outside `src/`: `[[bench]] local_search` (`harness = false`, divan), `[[example]]` entry with `required-features = ["logging"]`, `docs/memetic.md` rewrite.
  - Verifying this phase closes #296 and #153.
**Plans**: 7/7 plans executed

Plans:
**Wave 1**
- [x] 89-01-PLAN.md — Tracer: neighbourhood helpers + `PermutationHillClimbing` (Swap/Insertion/TwoOpt/Mixed, First/BestImprovement) end-to-end in a memetic Ga; `requires_permutation`; property/determinism tests (wave 1)

**Wave 2** *(blocked on Wave 1 completion)*
- [x] 89-02-PLAN.md — `SimulatedAnnealing` (calibrated T0, budget-derived cooling, best-so-far) + guarantees tests (wave 2)
- [x] 89-03-PLAN.md — Context penalties flag + delta counter, `LocalSearchStats.delta_evaluations`, observers, Phase 88 defect fixes (strict `improved`, wasm-safe timing) (wave 2)

**Wave 3** *(blocked on Wave 2 completion)*
- [x] 89-04-PLAN.md — `MoveDelta` hook + `with_delta` on both operators, penalty bypass, final re-evaluation, counting (wave 3)
- [x] 89-05-PLAN.md — `LocalSearch` enum variants + `build()` permutation guard (`is_permutation_encoding`, opted-in custom operators) (wave 3)

**Wave 4** *(blocked on Wave 3 completion)*
- [x] 89-06-PLAN.md — TSP memetic-vs-plain test (10-retry), divan `local_search` bench, SA/HC parameter sweep for defaults (wave 4)

**Wave 5** *(blocked on Wave 4 completion)*
- [x] 89-07-PLAN.md — `tsp_local_search` example, `docs/memetic.md` rewrite, README/CHANGELOG, full phase gate (wave 5)

## Progress

**Execution Order:**
Phases execute in numeric order (85 → 86 → 87 → 88 → 89); the f32 track (85-86) and local-search track (87-89) may also run in parallel.

| Phase | Plans Complete | Status | Completed |
|-------|----------------|--------|-----------|
| 85. f32 for Real-Valued Operators & Engines | 1/5 | In Progress | - |
| 86. GP with f32 Terminals | 0/TBD | Not started | - |
| 87. Pluggable Local Search Foundation | 7/7 | Complete | 2026-12-11 |
| 88. Local Search Statistics & Observer | 4/4 | In Progress | - |
| 89. Permutation Local Search & TSP Memetic Example | 7/7 | In Progress|  |

*Progress for shipped milestones (Phases 1-84) is preserved in `.planning/milestones/v3.0.0-ROADMAP.md`.*
