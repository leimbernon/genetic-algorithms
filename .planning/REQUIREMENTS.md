# Requirements: genetic_algorithms v3.1.0 — f32 Support & Pluggable Local Search

**Defined:** 2026-12-10
**Core Value:** Users can solve complex optimization problems with composable, performant genetic algorithms — without fighting the library
**Source issues:** #293, #294, #295, #296, #153
**Research:** `.planning/research/SUMMARY.md`

## v1 Requirements

### F32 — f32 genes for real-valued operators and engines (#293)

- [ ] **F32-01**: User can use `Range<f32>` and `MultiRangeGenotype<f32>` genes with every engine that requires `RealGene` (DE, Scatter Search, CMA-ES, PSO, EDA); `RealGene` keeps its f64 API (non-breaking)
- [ ] **F32-02**: User can apply every real-valued mutation and crossover operator (incl. Cauchy, Lévy, Uniform, Creep, SelfAdaptiveGaussian, UNDX/SPX/PCX) to f32 chromosomes, verified by an operator × gene-type coverage test
- [ ] **F32-03**: f32 gene values produced by any operator or engine stay within their bounds and are finite (clamp in f64, then narrow)
- [ ] **F32-04**: User can run a GA and each RealGene engine on an f32 problem and observe convergence (f32 tolerances); f32 chromosomes round-trip through checkpoints with `serde`
- [ ] **F32-05**: Existing f64 behaviour is unchanged — golden tests pass byte-identical

### GPF — GP with f32 terminals (#293)

- [ ] **GPF-01**: User can build GP programs whose constants and variables are f32 via an additive primitive set (`MathNode32`) without changing the `GpNode` trait
- [ ] **GPF-02**: User can evaluate an f32 program tree natively on `&[f32]` inputs
- [ ] **GPF-03**: Non-finite fitness from f32 overflow is sanitised so selection/sorting stays well-defined
- [ ] **GPF-04**: User can run a runnable f32 symbolic-regression example

### LS — Pluggable local search foundation (#294)

- [ ] **LS-01**: User can implement an object-safe `ChromosomeLocalSearch<U>` trait and register it with `Ga::with_local_search_operator(Arc<dyn ...>)`; it works with the existing `LocalSearchApplicationStrategy` values
- [ ] **LS-02**: Operator receives a `LocalSearchContext` (`#[non_exhaustive]`, `new()`) carrying a deterministic per-call RNG, generation, optional deadline, and `ProblemSolving`, with `is_better`/`expired` helpers
- [ ] **LS-03**: With a stochastic custom operator, the local-search step produces identical results regardless of thread count for the same seed, generation and input population (per-call RNG derived from seed, generation and candidate index), and two seeded whole runs are identical on one thread. Whole runs on several threads are not covered: crossover and mutation draw from a call-order-dependent RNG
- [ ] **LS-04**: Lamarckian mode keeps the improved DNA; Baldwinian mode keeps the operator's fitness and restores the original DNA
- [x] **LS-05**: Engine does not start new local search calls once the `max_duration_secs` deadline has passed (deadline is `None` on wasm32)
- [ ] **LS-06**: The existing `LocalSearch` enum keeps working unchanged in the API via concrete adapters (no blanket impl)
- [x] **LS-07**: Local search compares and stores penalised fitness when constraint functions are configured (the fitness function handed to the operator already returns penalised fitness; the engine does not penalise the result again)
- [x] **LS-08**: Local search errors from any path (custom or built-in) stop the run with a `GaError`; the affected individual is restored before returning; the fitness-function `.expect()` becomes a `ConfigurationError`
- [ ] **LS-09**: Built-in `HillClimbing` honours `ProblemSolving::Maximization` and `LocalSearchConfiguration.hill_climbing` (fix, recorded in CHANGELOG)
- [ ] **LS-10**: Module docs for the `local_search` field match the real type; a runnable example shows a custom operator on a `UniqueChromosome`

### LSS — Local search statistics & observability (#295)

- [ ] **LSS-01**: User can read `GenerationStats.local_search: Option<LocalSearchStats>` (`applied`, `improved`, `improvements`, `best_delta`, `evaluations`, `elapsed`) — `None` when local search is off, `Some(zeroed)` on configured-but-skipped generations
- [ ] **LSS-02**: `best_delta` is positive for improvement under both minimisation and maximisation and is always finite (serialisable)
- [ ] **LSS-03**: User's `GaObserver` receives `on_local_search` (default no-op, so existing observers compile); `CompositeObserver`, `LogObserver`, `TracingObserver` and `MetricsObserver` forward/emit it
- [ ] **LSS-04**: Evaluation counts include calls made by custom operators through the provided fitness function
- [ ] **LSS-05**: No measurable overhead when local search is disabled; v3.0.0 checkpoints still load (`serde(default)`); `GenerationStats` gets `Default` and the struct-literal change is noted in MIGRATION/CHANGELOG

### PLS — Permutation local search for UniqueChromosome (#296, #153)

- [x] **PLS-01**: User can apply `PermutationHillClimbing` with `Swap`, `Insertion`, `TwoOpt` or `Mixed` neighbourhoods and `FirstImprovement` / `BestImprovement` (optional sample size) acceptance
- [x] **PLS-02**: User can apply `SimulatedAnnealing` (geometric cooling, `exp(-delta/T)` acceptance, optional auto-calibrated initial temperature) that returns the best solution seen
- [x] **PLS-03**: Results are always valid permutations (same alphabet, no duplicates); hill climbing never worsens fitness; both respect minimisation and maximisation and poll the deadline inside their loops
- [x] **PLS-04**: User can supply an optional delta-evaluation hook for moves; operators fall back to full evaluation when it returns `None`
- [x] **PLS-05**: Using a permutation operator on a non-permutation chromosome is rejected at `build()`
- [x] **PLS-06**: On a small TSP instance the memetic GA beats the plain GA at equal generations (10-iteration retry test); a divan benchmark compares GA vs memetic GA
- [x] **PLS-07**: User can run a TSP memetic example and read `docs/` coverage of the permutation operators

## Future Requirements

- GPU-accelerated fitness via optional `gpu` feature / wgpu (#276, #277, #278)
- Or-opt neighbourhood; MultiUnique-aware permutation local search
- Local search in Island/DE/Cellular engines
- f32-native GP evaluation trait / generic GP value type (v4)
- Browser-working deadlines on wasm (`web-time`)

## Out of Scope

| Feature | Reason |
|---------|--------|
| Generic (f32) fitness type | Breaking change to `ChromosomeT`; only in a major version |
| rand 0.10 / metrics 0.25 upgrades | rand/metrics types are public API — bump is breaking |
| New dependencies (`num-traits`, `web-time`) | Existing `*Convertible` pattern and cfg-gating cover the need |
| Reheating / standalone SA engine | Memetic setting needs only in-call SA; standalone SA is a different engine |
| Adaptive / meta-Lamarckian LS selection | Differentiator beyond v3.1.0 scope |

## Traceability

| Requirement | Phase | Status |
|-------------|-------|--------|
| F32-01 | Phase 85 | Pending |
| F32-02 | Phase 85 | Pending |
| F32-03 | Phase 85 | Pending |
| F32-04 | Phase 85 | Pending |
| F32-05 | Phase 85 | Pending |
| GPF-01 | Phase 86 | Pending |
| GPF-02 | Phase 86 | Pending |
| GPF-03 | Phase 86 | Pending |
| GPF-04 | Phase 86 | Pending |
| LS-01 | Phase 87 | Pending |
| LS-02 | Phase 87 | Pending |
| LS-03 | Phase 87 | Pending |
| LS-04 | Phase 87 | Pending |
| LS-05 | Phase 87 | Complete |
| LS-06 | Phase 87 | Pending |
| LS-07 | Phase 87 | Complete |
| LS-08 | Phase 87 | Complete |
| LS-09 | Phase 87 | Pending |
| LS-10 | Phase 87 | Pending |
| LSS-01 | Phase 88 | Pending |
| LSS-02 | Phase 88 | Pending |
| LSS-03 | Phase 88 | Pending |
| LSS-04 | Phase 88 | Pending |
| LSS-05 | Phase 88 | Pending |
| PLS-01 | Phase 89 | Complete |
| PLS-02 | Phase 89 | Complete |
| PLS-03 | Phase 89 | Complete |
| PLS-04 | Phase 89 | Complete |
| PLS-05 | Phase 89 | Complete |
| PLS-06 | Phase 89 | Complete |
| PLS-07 | Phase 89 | Complete |

**Coverage:**
- v1 requirements: 31 total
- Mapped to phases: 31 (Phase 85: 5, Phase 86: 4, Phase 87: 10, Phase 88: 5, Phase 89: 7)
- Unmapped: 0 ✓

---
*Requirements defined: 2026-12-10*
*Last updated: 2026-12-10 after roadmap creation (traceability filled)*
