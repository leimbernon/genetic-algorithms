# genetic_algorithms

## What This Is

A modular, concurrent Genetic Algorithms library for Rust. Provides composable operators (selection, crossover, mutation, survivor), multi-threaded execution via `rayon`, Island Model GA, NSGA-II multi-objective optimization, NSGA-III, MOEA/D, SPEA2, SMS-EMOA, IBEA, adaptive GA mode, elitism/stopping criteria, population diversity tracking, a full `GaObserver<U>` trait system, constraint handling, Hall of Fame, warm start, Adaptive Operator Selection (AOS), memetic algorithm framework, and standard benchmark suites (ZDT, DTLZ). Also provides four alternative metaheuristic engines: Differential Evolution (5 strategies + JADE/L-SHADE), Scatter Search, Cellular GA (2D toroidal grid, 4 neighborhoods), and ALPS (age-layered populations). Published on crates.io as `genetic_algorithms` with ten runnable examples.

## Core Value

Users can solve complex optimization problems with composable, performant genetic algorithms — without fighting the library.

## Current Milestone: v3.2.0 Run Control, Reproducibility & Constraint Fixes

**Goal:** Let `IslandGa` and `Nsga2Ga` run under a hard wall-clock budget and an external cancel signal, make seeded runs reproducible with any thread count, fix constraint handling after generation 0, and raise the MSRV. Minor release — additive only.

**Target features:**
- Wall-clock limit, `ControlFlow` stop callback and generations/termination accessors for `IslandGa`, `Nsga2Ga` and island NSGA-II (#300)
- Per-run RNG context in `Ga`, `IslandGa` and `Nsga2Ga`: same seed → same result for any `with_threads`, no cross-run interference; `rng::set_seed` kept as shim (#300)
- FeasibilityRules applied to offspring in both run loops, direction-aware `worst_feasible`, Adaptive penalty actually adapts (#297)
- MSRV 1.81 → 1.95 with a CI job pinned to the MSRV (#299)
- Pre-release fixes: operator compatibility checks in the island and NSGA-II engines (#308), green CI gates (#303, #304), per-run RNG review findings (#305), one `Ga` run loop (#307), audit defects (#306)
- Additions for the island and NSGA-II engines: objective closures (#309), stagnation and convergence stopping for `IslandGa` (#310), `with_seeds` (#311), and a real fitness evaluation count, also for `Ga` (#312)

## Last Milestone: v3.1.0 — Shipped 2026-12-15

**Delivered:** f32 genes across real-valued operators/engines and GpGa f32 terminals (#293); object-safe `ChromosomeLocalSearch<U>` + `LocalSearchContext` + `with_local_search_operator` (#294); `LocalSearchStats` + `on_local_search` hook (#295); `PermutationHillClimbing` / `SimulatedAnnealing` for `UniqueChromosome` + TSP memetic example (#296, #153).

## Previous Milestone: v3.0.0 — Shipped 2026-06-23


**Delivered:** Architecture audit (ChromosomeT split, LinearChromosome supertrait, Reporter removal), 3 new genotype types (Unique, MultiRange, MultiUnique), Strategy trait + HillClimbEngine + PermutateEngine, Lexicase selection, Multi-parent crossover (UNDX/SPX/PCX), Self-adaptive mutation, Variable-length chromosomes, Tree chromosome + GP engine, 3 new engines (CMA-ES, PSO, EDA), Restart strategies (IPOP/BIPOP), Batch fitness, Surrogate-assisted evaluation, Fitness cache, Build performance optimization (criterion→divan, parallel feature, ga.rs split), Prelude module, Per-engine convergence tests, 42K+ LOC Rust.

## Previous Milestone: v2.4.0 — Observer Integration, New Operators, Advanced Multi-Objective & Framework Extensions (Shipped 2026-05-18)

**Shipped:** GaObserver hooks wired into all 4 alt-metaheuristic engines; 7 new operators (Clearing selection, Deterministic Crowding, Edge Recombination, DE crossover/mutation, Cauchy/Lévy Flight/Uniform mutation); NSGA-III, MOEA/D, SPEA2, SMS-EMOA, IBEA multi-objective engines; multi-objective quality indicators (Hypervolume, GD, IGD, Spread); constraint handling, Hall of Fame, warm start, AOS, memetic algorithm framework; standard benchmark suites (ZDT, DTLZ, single-objective); full documentation refactor; WASM (wasm32-unknown-unknown) support.

## Previous Milestone: v2.3.0 — Alternative Metaheuristics & Population Models (Shipped 2026-04-27)

Restructured src/ non-breakingly and shipped 4 independent optimization engines: DE (5 strategies + JADE/L-SHADE), Scatter Search, Cellular GA (4 neighborhoods, sync/async), ALPS (3 age schemes, cross-layer mating). 58 files, 3,361 LOC added. Observer hooks not yet wired into the 4 new engines (deferred to next milestone).

## Previous Milestone: v2.2.1 — Performance Optimizations (Shipped 2026-04-23)

Eliminated unnecessary heap allocations, reduced algorithmic complexity, and improved concurrency across the GA engine. All 24 requirements closed. No public API changes.

## Requirements

### Validated

<!-- Shipped and confirmed valuable. -->

- ✓ Core GA engine with configurable operators — v1.0
- ✓ Binary and Range<T> genotypes — v1.0
- ✓ Selection: Random, RouletteWheel, SUS, Tournament, Rank, Boltzmann, Truncation — v2.0
- ✓ Crossover: Cycle, MultiPoint, Uniform, SinglePoint, Order, SBX, BlendAlpha, PMX, Arithmetic — v2.0
- ✓ Mutation: Swap, Inversion, Scramble, Value, BitFlip, Creep, Gaussian, Polynomial, NonUniform, Insertion — v2.0
- ✓ Survivor: Fitness, Age, μ+λ, μ,λ — v2.0
- ✓ Island Model GA with migration topologies — v2.0
- ✓ NSGA-II multi-objective optimization — v2.0
- ✓ Island + NSGA-II hybrid — v2.0
- ✓ Fitness sharing / niching — v2.0
- ✓ Elitism support — v2.0
- ✓ Compound stopping criteria (stagnation, convergence, time limit) — v2.0
- ✓ Structured error handling (GaError) — v2.0
- ✓ Serde support (feature flag) — v2.0
- ✓ Checkpoint save/load — v2.0
- ✓ Seedable RNG — v2.0
- ✓ Adaptive GA (dynamic crossover/mutation probabilities) — v2.0
- ✓ Per-generation statistics (GenerationStats) — v2.0
- ✓ Rayon-based parallelism — v2.0
- ✓ Population diversity metric (`GenerationStats.diversity`) wired into extension trigger and dynamic mutation — v2.1.0
- ✓ `List<T>` gene and `ListChromosome<T>` for finite symbolic alphabets, compatible with all operators — v2.1.0
- ✓ `Reporter<U>` trait with `on_start`, `on_generation_complete`, `on_new_best`, `on_finish` hooks; zero overhead when unset — v2.1.0
- ✓ `visualization` feature flag: `plot_fitness`, `plot_diversity`, `plot_histogram` (PNG/SVG via plotters) — v2.1.0
- ✓ Six runnable examples: `rastrigin`, `feature_selection`, `niching`, `nsga2_zdt1`, `island_model`, `job_scheduling` — v2.1.0
- ✓ README `## Examples` table documenting all 10 examples with `cargo run` commands — v2.1.0
- ✓ `GaObserver<U>` trait with 12 lifecycle/operator/event hooks, zero overhead via `Option<Arc<dyn GaObserver>>` — v2.2.0
- ✓ `LogObserver` reproducing all pre-v2.2.0 `log!()` output; all hardcoded log calls removed from `ga.rs` — v2.2.0
- ✓ `TracingObserver` behind `observer-tracing` feature flag — structured `tracing` spans per generation — v2.2.0
- ✓ `IslandGaObserver<U>` and `Nsga2Observer<U>` sub-traits wired into Island GA and NSGA-II run loops — v2.2.0
- ✓ `CompositeObserver<U>` fan-out + `AllObserver` blanket impl — v2.2.0
- ✓ `MetricsObserver` behind `observer-metrics` feature flag — 11 per-generation metrics via `metrics` facade — v2.2.0
- ✓ Zero-allocation crossover and mutation: parent clones deferred/eliminated; PMX and OX upgraded to O(n) position maps — v2.2.1
- ✓ Rank/Boltzmann selection upgraded to O(log n) binary search; fitness values collected once per generation — v2.2.1
- ✓ Fitness sharing O(n) on-the-fly (eliminates O(n²) distance matrix); elite reinsertion and mass genesis use `select_nth_unstable_by()` — v2.2.1
- ✓ RNG atomics relaxed to Acquire/Relaxed; extension regrow parallelized with rayon — v2.2.1
- ✓ `Range` gene uses `Arc<[(T,T)]>` shared slice; `Copy`-specialized `value()`; `MassDeduplication` uses incremental `DefaultHasher` — v2.2.1
- ✓ `GenerationStats` moved (not cloned); truncation and island migration use O(n) partitioning; `Arc` migrant sharing — v2.2.1
- ✓ Non-breaking `src/` restructure into `engines/`, `types/`, `observe/` groups via `#[path]` re-exports in lib.rs — v2.3.0
- ✓ Differential Evolution engine: `DeGene` trait, 5 mutation strategies, binomial/exponential crossover, JADE/L-SHADE adaptive variants; 11 tests, benchmark — v2.3.0
- ✓ Scatter Search engine: diversification, reference set, combination, optional local search; 7 tests, benchmark — v2.3.0
- ✓ Cellular GA engine: 2D toroidal grid, 4 neighborhood types (VonNeumann/Moore/CompactR2/Linear), sync/async update; 10 tests, benchmark — v2.3.0
- ✓ ALPS engine: age-layered population, 3 age schemes (Linear/Fibonacci/Polynomial), cross-layer mating, periodic injection; 11 tests, benchmark — v2.3.0
- ✓ GaObserver hooks wired into DeEngine, ScatterEngine, CellularEngine, AlpsEngine — v2.4.0
- ✓ Clearing selection operator (#196); Deterministic Crowding survivor (#197) — v2.4.0
- ✓ Edge Recombination crossover (#198); DE crossover/mutation for standard GA (#199) — v2.4.0
- ✓ Cauchy mutation (#200), Lévy Flight mutation (#201), Uniform mutation (#202) — v2.4.0
- ✓ NSGA-III (#203), MOEA/D (#204), SPEA2 (#205), SMS-EMOA/IBEA (#206), quality indicators (#207) — v2.4.0
- ✓ Constraint handling, Hall of Fame, warm start, AOS, memetic algorithm framework (#212–#219) — v2.4.0
- ✓ ZDT, DTLZ, single-objective benchmark suites — v2.4.0
- ✓ WASM (wasm32-unknown-unknown) support — v2.4.0
- ✓ `MultiCaseFitness: ChromosomeT` opt-in trait: `case_fitness() -> &[f64]`, `set_case_fitness(Vec<f64>)` — v3.0.0 Phase 50
- ✓ `LexicaseSelection`: shuffles test cases per event, filters case-by-case to elites, syncs scalar fitness to mean — v3.0.0 Phase 50
- ✓ `EpsilonLexicaseSelection`: fixed or dynamic MAD epsilon per case; `SelectionConfiguration::epsilon` with `0.0` = dynamic MAD sentinel — v3.0.0 Phase 50
- ✓ Architecture audit: ChromosomeT split into minimal core + LinearChromosome supertrait — v3.0.0 Phase 47
- ✓ API simplification: StoppingCriteria flattening, ChromosomeLength enum, builder cleanup — v3.0.0 Phase 47
- ✓ Remove deprecated `Reporter<U>` trait — v3.0.0 Phase 47
- ✓ Unified `Strategy` trait abstracting GA, HillClimb, and Permutate — v3.0.0 Phase 49
- ✓ HillClimb strategy: Stochastic and SteepestAscent variants — v3.0.0 Phase 49
- ✓ Permutate strategy: exhaustive enumeration with safety gate — v3.0.0 Phase 49
- ✓ `UniqueChromosome<T>` for permutation problems — v3.0.0 Phase 48
- ✓ `MultiRangeChromosome<T>`: per-gene independent ranges — v3.0.0 Phase 48
- ✓ `MultiUniqueChromosome<T>`: multiple independent permutation groups — v3.0.0 Phase 48
- ✓ Multi-parent crossover: UNDX, SPX, PCX with RealValued marker trait — v3.0.0 Phase 51
- ✓ Self-adaptive mutation: SelfAdaptiveGaussian with log-normal sigma update — v3.0.0 Phase 51
- ✓ Tree Chromosome for Genetic Programming (GpGa engine) — v3.0.0 Phase 53
- ✓ Variable-length chromosomes: Insertion/Deletion mutation, VariableLength crossover — v3.0.0 Phase 52
- ✓ CMA-ES engine with IPOP/BIPOP restart strategies — v3.0.0 Phase 56/59
- ✓ PSO engine with configurable topology — v3.0.0 Phase 57
- ✓ EDA/UMDA engine (Bernoulli + Gaussian) — v3.0.0 Phase 58
- ✓ Batch fitness evaluation + fitness cache — v3.0.0 Phase 60
- ✓ Surrogate-assisted evaluation — v3.0.0 Phase 62
- ✓ Prelude module for ergonomic imports — v3.0.0 Phase 81
- ✓ Per-engine convergence integration tests — v3.0.0 Phase 82
- ✓ f32 genes across real-valued operators and engines; GpGa with f32 terminals — v3.1.0 Phases 85–86 (#293)
- ✓ `ChromosomeLocalSearch<U>` + `LocalSearchContext` + `Ga::with_local_search_operator` — v3.1.0 Phase 87 (#294)
- ✓ `LocalSearchStats` on `GenerationStats` + `on_local_search` observer hook — v3.1.0 Phase 88 (#295)
- ✓ `PermutationHillClimbing` and `SimulatedAnnealing` local search for `UniqueChromosome` (optional `MoveDelta` hook, build-time permutation guard) + TSP memetic example — v3.1.0 Phase 89 (#296, #153)
- ✓ Per-run RNG context for `Ga`: seeded result independent of `with_threads`, no cross-run interference, `rng::set_seed`/`make_rng` kept as shim, re-pinned goldens documented in CHANGELOG/MIGRATION — v3.2.0 Phase 93 (#300, RNG-01/02/05/06)
- ✓ Per-run RNG context for `IslandGa`, `Nsga2Ga` and `IslandNsga2Ga`: seeded result independent of thread count, distinct island and migration streams, no cross-run interference — v3.2.0 Phase 94 (#300, RNG-03/04)
- ✓ `IslandGa`, `Nsga2Ga` and `IslandNsga2Ga` reject operators that are invalid for the chromosome, through `LinearChromosome::check_operators` — v3.2.0 Phase 95 (#308, OPC-01..03)
- ✓ Clippy clean with `--no-default-features` and run in CI (`clippy_no_default`); `test_suite_s` is report-only in `build-perf-gate` — v3.2.0 Phase 96 (#304, GATE-03/04)
- ✓ The flaky Baldwinian penalty test has a known cause and is fixed — v3.2.0 Phase 96.1 (#313, TEST-01)
- ✓ Per-run RNG review findings closed: migration draws and the zdt1 front points are pinned; the limit for closures that start rayon work is documented, not fixed — v3.2.0 Phase 97 (#305, REV-01..05)
- ✓ Audit defects fixed: `Ga` runs `MultiUniqueChromosome` from a template, the CMA/PSO/EDA observers are called, roulette and SUS accept any fitness, `SmsEmoaGa` works with 3 or more objectives, `learning_rate` and `c` of AOS take effect, two unused traits deprecated — v3.2.0 Phase 98 (#306, DEF-01..05)

### Active

<!-- Current scope. Building toward these. -->

- [ ] `IslandGa`, `Nsga2Ga` and island NSGA-II honour `max_duration_secs` per generation — #300
- [ ] `run_with_callback` with `ControlFlow<()>` stop on `IslandGa`, `Nsga2Ga` and island NSGA-II — #300
- [ ] `generations_evolved()` / `termination_cause()` accessors on those engines (reusing `TerminationCause`) — #300
- [ ] FeasibilityRules on offspring in both run loops, direction-aware `worst_feasible`, Adaptive penalty updates during the run — #297
- [x] MSRV raised to 1.95, CI job on the MSRV, CHANGELOG/README updated — #299
- [ ] `build-perf-gate` green with its cause confirmed — #303
- [ ] Standard and lexicase run loops share one inner loop — #307
- [x] `IslandGa`, `Nsga2Ga` and `IslandNsga2Ga` reject incompatible operators at `build()` — #308
- [ ] Objective closures on `Nsga2Ga` and `IslandNsga2Ga` — #309
- [ ] `IslandGa` honours the stagnation limit and the convergence threshold — #310
- [ ] `with_seeds` on `IslandGa`, `Nsga2Ga` and `IslandNsga2Ga` — #311
- [ ] Cumulative number of fitness evaluations for `Ga`, `IslandGa` and the NSGA-II engines — #312

### Future

<!-- Validated direction, not yet scheduled. -->

- GPU-accelerated fitness via optional `gpu` feature / wgpu (#276–#278) — moved out of v3.1.0
- Wall-clock limit and cooperative stop for NSGA-III, MOEA/D, SPEA2, SMS-EMOA, IBEA (#301) — kept out of v3.2.0 to match #300's scope
- Per-run RNG context for the remaining engines (DE, CMA-ES, PSO, EDA, other MO engines) — v3.2.0 covers Ga/Island/NSGA-II only

### Out of Scope

<!-- Explicit boundaries. Includes reasoning to prevent re-adding. -->

- GUI/interactive visualization — library generates static PNG/SVG charts; interactive dashboards are users' concern
- Specific telemetry backends (Prometheus, Jaeger) — facade pattern lets users pick
- Per-gene hooks in observer — too granular, unacceptable overhead in hot loops
- Generic fitness type (f32 fitness) — breaking change to `ChromosomeT`; only for a future major version
- DE-vs-GA head-to-head benchmark — deferred from v2.4.0; not a user-facing feature

## Context

- Library is published on crates.io; v3.0.0 is a major bump with breaking changes
- v3.0.0 shipped: ~42,000 LOC Rust, 29 runnable examples, 15 engines (GA, NSGA-II/III, MOEA/D, SPEA2, SMS-EMOA, IBEA, Island, DE, Scatter, Cellular, ALPS, CMA-ES, PSO, EDA, GP), full observer system, framework extensions, WASM support
- `Reporter<U>` removed in v3.0.0; `GaObserver<U>` is the canonical lifecycle hook system
- `ChromosomeT` split into minimal core + `LinearChromosome` supertrait; `TreeChromosome` for GP
- `RealGene` trait (renamed from `DeGene`) shared across DE, Scatter, CMA-ES, PSO engines
- Feature flags: `serde`, `observer-tracing`, `observer-metrics`, `visualization`, `benchmarks`, `logging`, `parallel`
- Feature flags: `serde`, `observer-tracing`, `observer-metrics`, `visualization`, `benchmarks`
- GitHub milestones #4 (Alternative strategies) and #11 (Advanced Representations) define v3.0.0 scope
- Architecture simplification is a first-class goal — v3.0.0 is the only opportunity for breaking ergonomic fixes

## Constraints

- **No breaking changes**: v3.2.0 is a minor release — additive APIs only (new traits, builder methods, enum variants, default observer hooks)
- **Zero overhead**: `Option::None` branch when no observer — no allocations, no measurements
- **Feature flags**: `observer-tracing` and `observer-metrics` off by default
- **Rust edition**: 2021, MSRV 1.95 from v3.2.0 (was 1.81.0) — the bump is called out clearly in CHANGELOG/README
- **Thread safety**: All observers and chromosomes must be `Send + Sync` (used across rayon threads)
- **WASM compatibility**: All new features must compile for `wasm32-unknown-unknown`; gate `Instant::now()` and `par_iter()` with `#[cfg]`

## Key Decisions

| Decision | Rationale | Outcome |
|----------|-----------|---------|
| Permutation local search ships with an optional `MoveDelta` hook, always followed by one full re-evaluation; SA default `target_acceptance` 0.3 | Delta hooks make TSP-scale local search affordable; final full eval keeps a wrong hook from corrupting fitness; 0.3 won a 5-seed sweep | ✓ Phase 89 (default may need a larger sweep) |
| v3.2.0: per-run RNG owned by the engine, shared by Ga/IslandGa/Nsga2Ga; `rng::set_seed` stays as shim | Global SEED/COUNTER makes seeded runs depend on rayon scheduling and on other runs in the process | ✓ Phase 93 for `Ga` (thread-local stream context keyed by stage/generation/index, stable survivor sorts, AOS in couple order); ✓ Phase 94 for Island/NSGA-II |
| v3.2.0: run outcome exposed via `generations_evolved()` / `termination_cause()` accessors, not new return types | Keeps `run()` signatures unchanged (no breaking change) | — Pending |
| fitness_std_dev as diversity metric | Simple, allocation-free, one pass over fitness values | ✓ Good — wired cleanly into extension and dynamic mutation |
| Stats computed once per generation, then passed to subsystems | Eliminates duplicate computation; diversity is authoritative | ✓ Good — removed compute_cardinality call from ga.rs |
| `Reporter<U>` as `Option<Box<dyn Reporter<U> + Send>>` | Simpler than Arc for single-owner; Box is fine for non-shared | ✓ Good — zero overhead confirmed via if-let guard |
| plotters 0.3.7 for visualization | Widely used, pure Rust, no C deps, good PNG/SVG support | ✓ Good — compiles cleanly behind feature flag |
| RangeChromosome<i32> for job_scheduling permutation | `list_random_initialization(..., Some(false))` achieves unique IDs | ⚠ Revisit — ListChromosome would be more semantic |
| Facade pattern (log, tracing, metrics crates) | Users choose their own backends; library stays agnostic | ✓ Good — confirmed working in v2.2.0 |
| Observer via `Option<Arc<dyn GaObserver<U>>>` | Zero cost when unused, shared across rayon threads | ✓ Good — zero overhead confirmed, `Send+Sync` enforced at compile time |
| Default no-op methods on GaObserver hooks | Forward-compatible: new events don't break existing observers | ✓ Good — all observers implement only what they need |
| `AllObserver<U>` blanket impl | Any type implementing all three observer traits gets AllObserver automatically | ✓ Good — TracingObserver composability gap closed via empty impls |
| Extension block before on_generation_end | Extension is part of the generation, not a post-generation side effect | ✓ Good — restores pre-v2.2.0 hook ordering semantics |
| Combined elapsed for operator timing (EXT-01 deferred) | Single timing block covers crossover+mutation+fitness; per-operator separation is v2.3+ | — Pending (EXT-01) |
| `#[path]` re-exports in lib.rs for directory restructure | Zero downstream breakage without semver bump; all existing `use genetic_algorithms::...` paths preserved | ✓ Good — no breakage confirmed |
| `mod.rs` directory form for restructured modules | Flat `.rs` file breaks submodule resolution when subdirs exist; directory mod is correct Rust idiom | ✓ Good — deviation from original plan was necessary and correct |
| `DeGene` trait extending `GeneT` | DE requires f64 arithmetic; generic `GeneT` doesn't provide it; trait extension keeps engine generic without polluting core | ✓ Good — clean extension point |
| `ValueMutable` bound for CellularEngine | In-place mutation operators require it; consistent with ga.rs pattern | ✓ Good — same pattern as existing engine |
| 20% cross-layer mating probability in ALPS | Balances exploration vs exploitation without full inter-layer panmixia | ✓ Good — keeps layers meaningful |
| `injection_interval = 0` disables ALPS injection | Clean opt-out with zero overhead; no special-case enum needed | ✓ Good — consistent with 0-means-disabled pattern |
| Observer not wired in new engines (v2.3.0 deferral) | Implementations were fast-tracked via direct commits; observer integration requires additional plan+execute cycle | ⚠ Revisit — v2.4.0 should wire observer into all 4 new engines |
| `Arc<[(T,T)]>` for Range gene ranges | Constructed once, read-many — Arc eliminates per-gene heap allocation; serde rc feature enables deserialization | ✓ Good — zero-copy sharing across crossover/mutation |
| `Copy` bound on Range gene impls | All concrete Range users (f64, i32) satisfy Copy; enables value-return without clone in hot accessor | ✓ Good — backward compatible (Copy implies Clone) |
| On-the-fly niching (apply_fitness_sharing_with_dna) | Old O(n²) matrix left intact (no breaking change); new function replaces it in ga.rs loop only | ✓ Good — safe incremental opt, old API preserved |
| `Acquire`/`Relaxed` RNG atomics | Acquire on SEED.load pairs with Release on set_seed — correct visibility; COUNTER only needs monotonic uniqueness | ✓ Good — minimal ordering, correct under Rust memory model |
| `Arc<Vec<U>>` for island migrant sharing | Neighbors auto-deref through Arc; single allocation shared across topology — no per-neighbor clone | ✓ Good — measurable reduction for high-connectivity topologies |

## Context

- Library is published on crates.io; backward compatibility matters
- v3.0.0 shipped: 42K+ LOC Rust, 15 engines, 29 examples, WASM support, full observer system
- All v3.0.0 requirements satisfied; milestone archived to `.planning/milestones/v3.0.0-*`
- Feature flags: `serde`, `observer-tracing`, `observer-metrics`, `visualization`, `benchmarks`, `logging`, `parallel`

## Evolution

This document evolves at phase transitions and milestone boundaries.

**After each phase transition** (via `/gsd-transition`):
1. Requirements invalidated? → Move to Out of Scope with reason
2. Requirements validated? → Move to Validated with phase reference
3. New requirements emerged? → Add to Active
4. Decisions to log? → Add to Key Decisions
5. "What This Is" still accurate? → Update if drifted

**After each milestone** (via `/gsd-complete-milestone`):
1. Full review of all sections
2. Core Value check — still the right priority?
3. Audit Out of Scope — reasons still valid?
4. Update Context with current state

---
*Last updated: 2026-12-25 after Phase 98*
