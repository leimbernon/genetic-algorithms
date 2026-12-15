# Feature Research

**Domain:** Rust evolutionary-computation library (`genetic_algorithms` v3.0.0 -> v3.1.0): f32 genes, pluggable memetic local search, local-search observability, permutation local search (HC + SA)
**Researched:** 2026-12-10
**Confidence:** MEDIUM overall (HIGH on existing-codebase coupling and on SA/argmin/ParadisEO facts that were fetched from source; MEDIUM/LOW on DEAP/Jenetics/ECJ/pymoo behaviour, which is mostly "they have no first-class hook", confirmed only partially)

Scope: ONLY the four v3.1.0 features (#293 f32, #294 user-defined LS, #295 LS stats, #296 permutation LS + TSP example). Existing memetic framework (`LocalSearch::HillClimbing`, `LocalSearchApplicationStrategy`, `LocalSearchMode`) is treated as given.

---

## How mature libraries do this (what "expected" means)

### Memetic / local-search hooks (#294)

| Library | How LS plugs in | Takeaway for us |
|---------|-----------------|-----------------|
| ParadisEO (C++) | `moLocalSearch` is itself an `eoMonOp`, so it drops into `eoEasyEA` as an ordinary operator. LS = neighborhood + `moEval` (full and *incremental*) + explorer + continuator + comparators + checkpoint/statistic monitors. `moSA` ctor with defaults: `initT=10, alpha=0.9, span=100, finalT=0.01` (fetched from source). Docs stress that neighbours are often only *partially* evaluated for large speedups. (HIGH) | The gold standard is "LS is a first-class operator with its own continuator and counters". Full neighbourhood/explorer decomposition is far too heavy for us (anti-feature), but "incremental evaluation is the reason LS is fast" is the main design lesson for #296. |
| OR-Tools | `LocalSearchOperator` is an iterator: `Start(assignment)` then `MakeNextNeighbor(delta, deltadelta)`; metaheuristic choice (greedy descent, GLS, SA, tabu) is a parameter; hard limits `time_limit`, `solution_limit`, `lns_time_limit` (fetched). (HIGH) | Wall-clock bounding of LS is table stakes in the production-grade tool -> validates the `deadline` in `LocalSearchContext`. The delta/"deltadelta" interface validates an optional delta-evaluation hook. |
| jMetal | Thin: `BasicLocalSearch` ("improves solutions locally"); legacy `MutationLocalSearch` took `improvementRounds` and exposed `getEvaluations()` (fetched/search). (MEDIUM) | Even the minimal design exposes an evaluation counter. Supports making `evaluations` a first-class stat (#295). |
| DEAP | No built-in memetic operator. Idiom is a hand-written loop: `toolbox.map(local_search, offspring)` between variation and evaluation; the standard logbook records `nevals`. Community `memeticga` applies VNS (swap -> insertion -> inversion) to a fraction of individuals per generation on permutation problems. (MEDIUM) | Our "apply to AllOffspring / BestN / Probabilistic" is already ahead of DEAP; the VNS ordering confirms `Mixed` should be a cascade (VND) for descent. |
| Jenetics, ECJ, pymoo | No first-class memetic hook; users inject LS via a custom `Alterer` (Jenetics), custom breeder/evaluator (ECJ), or a `Repair`/callback (pymoo). Not verified by fetch. (LOW) | Pluggable object-safe LS with a per-call context would be a genuine differentiator among general-purpose EC libraries. |

Memetic design questions every mature treatment lists (Krasnogor & Smith taxonomy; MEDIUM): *where* LS runs (offspring vs. whole population), *how often / which individuals* (our `LocalSearchApplicationStrategy`), *how intensely* (iteration budget), *Lamarckian vs Baldwinian write-back* (our `LocalSearchMode`). Literature note: pure Lamarckian hybrids lose diversity; a mostly-Baldwinian scheme with a small Lamarckian share is often recommended (arXiv 1112.4323, MEDIUM). Adaptive multi-LS selection ("meta-Lamarckian", Ong & Keane 2004) is research-grade, not table stakes.

### LS statistics (#295)

- ParadisEO: first-class eval counters and statistic monitors (`moCheckpoint`, counters, best-so-far stat). jMetal: `getEvaluations()`. DEAP: `nevals` in the logbook. Consensus metrics: *how many individuals touched, how many improved, evaluations spent, time spent, best gain*. The #295 struct already matches that consensus. (MEDIUM)
- Cost-benefit visibility ("does the memetic step pay for itself?") is what makes the application strategy tunable; nobody else gives it as an observer event with tracing/metrics integration -> differentiator.

### Permutation neighbourhoods and delta evaluation (#296)

- Standard neighbourhoods: swap (n(n-1)/2 moves), insertion/relocate (n(n-1)), 2-opt = segment reversal (~n(n-1)/2), Or-opt (move segment of length 1-3). 2-opt move cost is O(1) with TSP-specific delta; neighbour lists + don't-look bits are the standard speed-ups on top (Stuetzle course notes; HIGH for TSP, N/A for black-box fitness).
- Pivoting rule: first vs best improvement is problem-dependent; on random-instance 2-opt first-improvement had ~1.03x the cost of best-improvement at ~0.26x the CPU, while for Or-opt the picture reverses (Babin et al., in search results; MEDIUM). Don't-look bits only apply with first-improvement.
- Memetic LS on permutations in practice = VNS/VND cascade swap -> insertion -> inversion (memeticga, MEDIUM).
- ParadisEO's whole MO module is built around partial/incremental neighbour evaluation (HIGH). **Our fitness API is black-box `Fn(&[Gene]) -> f64`**, so every neighbour costs a full evaluation unless the user supplies a delta hook. This is the single biggest design lever in #296.

### Simulated-annealing defaults (#296)

| Source | Initial T | Cooling | Reheat / restart |
|--------|-----------|---------|------------------|
| ParadisEO `moSA` (source) | 10 (fixed, scale-unaware) | geometric alpha=0.9 every `span`=100 iterations, stop at T<0.01 | none in `moSA` |
| argmin `SimulatedAnnealing` (docs) | required, >0 (examples 100.0), no guidance | `SATempFunc` enum, default `TemperatureFast` (Boltzmann etc. available) | `with_reannealing_fixed(n)`, `_accepted(n)`, `_best(n)` reset T to initial; separate `stall_best/accepted` stopping |
| Literature (Johnson et al. 1989; Ben-Ameur 2004) | choose T0 so a target fraction chi0 of worsening moves is accepted (acceptance-ratio calibration) | geometric alpha typically 0.7-0.95 (0.8-0.99 cited) | VRP paper example: reheat when no improvement for 2000 iterations AND T < 1% of T0, reset to a fraction of T0 |
| moptipy (Weise) | derived from objective bounds: start = 1e-3 * range, end = 1e-7 * range | exponential over a known `n_steps` budget | n/a |

Conclusions for us (opinionated, MEDIUM): fixed T0 like ParadisEO's 10 is wrong for a library whose fitness has arbitrary scale; calibrate T0 from sampled uphill deltas; derive alpha from a known iteration budget so the schedule always completes; always return the best-seen solution; skip reheating inside a single LS call (budget is tiny, the GA supplies restarts).

### f32 in Rust numeric libraries (#293)

- argmin: single alias trait `ArgminFloat = 'static + Float + FloatConst + FromPrimitive + ToPrimitive + Debug + Display + Send + Into<KvValue>` with a blanket impl; algorithms are generic over it, so f32 and f64 both work (fetched from source; HIGH).
- Generic float crates in the GA space use per-type epsilon macros over `num_traits::Float` (radiate; MEDIUM).
- `rand` supports f32 and f64 uniform sampling symmetrically; no obstacle (MEDIUM).
- **This library is already half-way there.** Verified in-tree: `GaussianConvertible`, `NonUniformConvertible`, `PolynomialConvertible`, `SbxConvertible`, `ArithmeticConvertible` have `impl for f32`; crossover/differential dispatchers use `try_type!(f32)`; `ValueMutable` has `RangeChromosome<f32>`. **Missing**: `RealGene` is implemented only for `Range<f64>` and `MultiRangeGenotype<f64>` (`src/traits/real_gene.rs`), which gates DE, Scatter, CMA-ES, PSO, EDA; `HillClimbingConfig` hard-requires `Range<f64>`; GP's `GpNode::evaluate(&[f64]) -> f64` and `MathNode::Const(f64)` are f64-only (HIGH, read from code).

---

## Feature Landscape

Groups: **F32** (#293), **LS-API** (#294), **LS-STATS** (#295), **PERM-LS** (#296).

### Table Stakes (Users Expect These)

| # | Group | Feature | Why Expected | Complexity | Notes / dependency on existing code |
|---|-------|---------|--------------|------------|-------------------------------------|
| T1 | F32 | `RealGene` impl for `Range<f32>` and `MultiRangeGenotype<f32>` (widen to f64 in `real_value`, narrow in `with_real_value`, `bounds()` widened) | Unlocks DE/Scatter/CMA-ES/PSO/EDA for f32 with one small change; this is what "works with all engines" means | LOW | Keep `RealGene` signature (f64) unchanged -> additive. Prefer one macro/blanket over a private `RealScalar` helper rather than copy-pasting two impls. |
| T2 | F32 | Operator coverage audit: every real-valued operator x `f32` (SBX, BLX-a, Arithmetic, UNDX/SPX/PCX, Gaussian, Polynomial, Non-uniform, Cauchy, Levy, Uniform, Creep, SelfAdaptive, DE mutation/crossover) | Users hit the first `Err("requires Range<T> where T is f64, f32...")` and conclude f32 is unsupported. Error text already *claims* f32 works | MEDIUM | Convertible traits + `try_type!(f32)` cover part; Cauchy/Levy/Uniform/SelfAdaptive/Creep/UNDX-SPX-PCX need verification. Add a test matrix (operator x f64/f32) so coverage cannot silently regress. |
| T3 | F32 | Bounds-safe results: f32 genes never leave `[lo, hi]` after f64 arithmetic then narrowing | Out-of-range genes break constraint-sensitive problems | LOW | Clamp in f64 then cast (endpoints are exact f32 values so result stays in range); test at boundaries. |
| T4 | F32 | Real-valued engines run end-to-end on f32 (DE, Scatter, CMA-ES, PSO, EDA, plus Ga with real operators) with a convergence test each | Per-engine convergence tests are an existing project convention (Phase 82) | MEDIUM | Reuse existing convergence tests parameterised over gene type; tolerance looser (f32 ~1e-6 relative). |
| T5 | F32 | `GpGa` usable with f32 terminals/constants, with a runnable example | Literal origin of #293 ("Genetic programming doesn't allow it") | MEDIUM-HIGH | See anti-feature A1 and open question O1: `GpNode::evaluate(&[f64])` cannot change without a breaking release. Additive route = built-in f32 primitive set whose `Const(f32)` widens at the boundary. |
| T6 | LS-API | Object-safe `ChromosomeLocalSearch<U>` + `Ga::with_local_search_operator(Arc<dyn ...>)` | The core ask; DEAP/Jenetics/ECJ users all write this by hand | MEDIUM | `LocalSearchConfiguration` derives `Clone, PartialEq, serde` with `method: LocalSearch` (Copy enum) so the `Arc<dyn>` must live on `Ga`, not in that config. Fixes docs/code mismatch at `src/engines/ga/mod.rs:61`. |
| T7 | LS-API | Works with existing `LocalSearchApplicationStrategy` (AllOffspring/BestN/Probabilistic/EveryNGenerations) and `LocalSearchMode` (Lamarckian/Baldwinian) | Without it the new hook is a regression vs the enum path | MEDIUM | The LS block is inlined at `src/engines/ga/mod.rs` ~1636 and again ~2875 (two run paths). **Extract once into a helper** (e.g. `engines/ga/local_search.rs`) and call from both; otherwise #294/#295 are implemented twice. |
| T8 | LS-API | `LocalSearchContext` with **deterministic per-call RNG** derived from (run seed, generation, candidate index) | Reproducible seeded runs are an existing guarantee (seedable RNG); LS in rayon breaks it unless RNG is per-call | MEDIUM | Derive with a stable mixer (SplitMix-style) -> `SmallRng::seed_from_u64`. Deriving from the *candidate index* (not thread id) makes results identical for any thread count, a strictly stronger guarantee than the issue's "RAYON_NUM_THREADS=1". `Probabilistic` candidate selection currently uses `crate::rng::make_rng()` -> must also use a derived RNG or reproducibility is lost at the selection step. |
| T9 | LS-API | `ProblemSolving` (min/max) available to the operator (field on the context or an `is_better` helper) | Operators must respect maximization (explicit in #296 acceptance) | LOW | **Gap in the issue's proposed context**: it carries rng/generation/deadline but not `ProblemSolving`. Existing `HillClimbingConfig::improve` hard-codes `new_fitness < current_fitness` (minimisation only) and has no way to know otherwise -> a latent maximisation bug in the shipped operator. Add `problem_solving` to the context; fix or document the existing HC. |
| T10 | LS-API | Deadline honoured by the engine before each LS call, plus a `ctx.expired()` helper | OR-Tools-class tools bound LS time; slow operators must not overrun `max_duration_secs` | LOW-MEDIUM | `Instant::now()` must be `#[cfg(not(target_arch = "wasm32"))]`-gated (project WASM rule); on wasm `deadline` is always `None` and `expired()` returns false. |
| T11 | LS-API | Errors from the operator are surfaced, not swallowed | Current loop does `let _ = search_method.improve(...)` | LOW | Decide policy: propagate first `GaError`, or count failures in stats. Silent failure makes #295 stats lie. |
| T12 | LS-API | Existing `LocalSearch` enum keeps working (blanket adapter), `GaObserver` notification points unchanged | Hard project constraint: no breaking changes, observability must survive refactors | LOW | `LocalSearchOperator::improve<U>` is generic (not object-safe); adapter implements the new trait for `LocalSearch`. |
| T13 | LS-API | Baldwinian semantics preserved: operator-set fitness kept, original DNA restored | Matches existing behaviour and the issue | LOW | Today the original DNAs are cloned up-front (`original_dnas`) for every candidate; keep correct, optimise later. |
| T14 | LS-STATS | `LocalSearchStats {applied, improved, improvements, best_delta, evaluations, elapsed}` as `Option<_>` on `GenerationStats` (`None` when LS off) | Cost-benefit visibility is the whole point | LOW-MEDIUM | Precedent for additive fields: `cache_hits: Option<u64>` with `#[serde(default)]`. Do the same. |
| T15 | LS-STATS | `GaObserver::on_local_search(&LocalSearchStats)` with default no-op body | Project convention: new hooks default no-op, forward compatible | LOW | Zero overhead when `observer` is `None`; do not add allocations or `Instant::now()` when LS is off (acceptance criterion). |
| T16 | LS-STATS | Evaluation counting that covers custom operators | `evaluations` is meaningless if only built-ins are counted (#295 says custom calls count the same) | MEDIUM | Wrap `fitness_fn` passed to every operator in a per-call counter (plain `Cell`/local `usize` per call, summed after the parallel section; avoid a shared atomic in the hot path). Operators using their own delta cost cannot be seen by the wrapper -> see D3. |
| T17 | LS-STATS | `improved`/`best_delta` computed against pre-LS fitness, *before* the Baldwinian restore | Otherwise Baldwinian runs report zero improvement | LOW | Record `fitness_before` per candidate. Also fix semantics of `best_delta` sign (issue: "sign follows ProblemSolving"); pin it in a test and document (raw `after - before` is simplest). |
| T18 | LS-STATS | Tracing event + metrics (counters/gauges/histogram) behind existing `observer-tracing` / `observer-metrics` flags | Required by acceptance criteria; mirrors existing 11 per-generation metrics | LOW | Follow existing `TracingObserver`/`MetricsObserver` patterns; `elapsed` only measured when observer present or LS on, wasm-gated. |
| T19 | PERM-LS | `PermutationHillClimbing` with neighbourhoods Swap / Insertion / TwoOpt / Mixed and acceptance FirstImprovement / BestImprovement | Standard textbook set (issue) | MEDIUM | Moves applied **in place** on `dna_mut()` with revert (no per-neighbour Vec clone; CLAUDE.md performance rule). Terminate on a full pass with no improvement (true local optimum) in addition to `max_iterations` / `max_no_improve`. |
| T20 | PERM-LS | Randomised scan order for FirstImprovement | Fixed scan order biases moves toward low indices and makes the result order-dependent | LOW | Use ctx RNG; shuffled index pairs or random start offset. |
| T21 | PERM-LS | `SimulatedAnnealing` with geometric cooling, `exp(-delta/T)` acceptance (delta sign-adjusted for min/max), returns **best-so-far** | Issue spec; naive SA implementations return the last state, which can be worse than the start | MEDIUM | Track best solution/fitness; restore it at the end; never worse than the input individual. |
| T22 | PERM-LS | Validity guarantees: result is always a permutation of the same alphabet; final fitness set so engine does not re-evaluate; minimisation and maximisation both correct | Acceptance criteria | LOW | Property tests: random permutations x all neighbourhoods x both `ProblemSolving` modes. |
| T23 | PERM-LS | Move generation avoids degenerate moves (i==j; 2-opt on length-1 segment; insertion to the same slot) | Wasted evaluations and false "no-move" termination | LOW | Matters for tiny n (n<3 must be a no-op returning 0 improvements, not a panic). |
| T24 | PERM-LS | New `LocalSearch` variants + factory registration, one file per operator under `src/operations/local_search/`; TSP example; benchmark; docs | Acceptance criteria / project style | MEDIUM | `src/operations/local_search.rs` is a flat file today; adding a `local_search/` directory needs the `mod.rs` directory form (existing key decision: flat file breaks submodule resolution). Benchmarks use **divan** (criterion was removed in v3.0.0). |

### Differentiators (Competitive Advantage)

| # | Group | Feature | Value Proposition | Complexity | Notes |
|---|-------|---------|-------------------|------------|-------|
| D1 | PERM-LS | **Optional delta-evaluation hook** for permutation LS: a trait/closure such as `MoveDelta<T>` that returns the fitness change of a candidate move (`Swap(i,j)`, `Insert(i,j)`, `Reverse(i,j)`) in O(1)/O(k); `None` falls back to full evaluation | Black-box evaluation costs a full evaluation per neighbour (n=50: 1,225 swap / 2,450 insertion / 1,225 2-opt evaluations *per pass*); delta evaluation is why ParadisEO/OR-Tools LS is fast. This is what makes memetic TSP/QAP/timetabling genuinely usable | MEDIUM | Because an `Arc<dyn MoveDelta>` is not `Copy`, these operators should be **structs implementing `ChromosomeLocalSearch`** (builder `.with_delta(...)`), while the `Copy` enum variants cover the black-box case. Example: TSP with O(1) 2-opt delta. Ship the *hook*; do not ship TSP-specific code in the library. |
| D2 | LS-API | `ctx.problem_solving` + `ctx.is_better(a, b)` + `ctx.expired()` ergonomic helpers | Removes the most common operator bugs (wrong direction, forgotten deadline) | LOW | Cheap and prevents a repeat of the min-only HC bug. |
| D3 | LS-STATS | `ctx.count_evaluations(n)` (or equivalent) so operators using delta evaluation can report their *effective* evaluations | Makes `evaluations` honest when the wrapper cannot see inside | LOW-MEDIUM | Needs a mutable counter on the context; stats then = wrapper count + operator-reported count. Document that delta evals are reported by the operator. |
| D4 | PERM-LS | **Scale-free SA calibration**: `initial_temperature: Option<f64>`; `None` = sample M random neighbour deltas from the current solution, set `T0 = -mean(uphill delta) / ln(chi0)` (acceptance-ratio rule) | A fixed T0 (ParadisEO 10, argmin's user guess) is wrong for arbitrary fitness scales; calibration makes SA work out of the box for TSP lengths of 1e2 or 1e6 | MEDIUM | chi0 for a *memetic* call should be lower than for standalone SA (starting from a GA offspring, high T0 destroys the offspring); recommended default chi0 around 0.3-0.5, tune in the benchmark (MEDIUM/LOW confidence on the exact value). Explicit `Some(T0)` remains available. |
| D5 | PERM-LS | **Budget-derived cooling**: given `max_iterations` and a final-temperature ratio, compute `alpha = (Tf/T0)^(1/max_iterations)` unless `cooling_rate` is set explicitly | The schedule always finishes inside the iteration budget (moptipy-style); avoids the classic "T never gets cold" failure | LOW | Keep the issue's explicit `cooling_rate` (default e.g. 0.95-0.99 per literature range) as an override. |
| D6 | PERM-LS | `Mixed` defined properly: VND cascade (Swap -> Insertion -> TwoOpt, restart from first on improvement) for hill climbing; uniform random move type per proposal for SA | Matches the memeticga/VNS practice; "Mixed" is otherwise undefined | LOW | Document in rustdoc and the docs page. |
| D7 | PERM-LS | Or-opt neighbourhood (move segment length 1-3) | Classic TSP/routing neighbourhood, complements 2-opt | MEDIUM | Defer unless cheap after Insertion exists (Or-opt is Insertion of a segment). |
| D8 | PERM-LS | `BestImprovement { sample_size: Option<usize> }` for large neighbourhoods | Issue item; makes best-improvement tractable at n>=100 | LOW | Sample moves without replacement; `None` = full neighbourhood. |
| D9 | LS-API | Determinism that holds for **any** thread count (derived per-candidate seeds), not only `RAYON_NUM_THREADS=1` | ECJ-class reproducibility; stronger than the issue's acceptance criterion | MEDIUM | Falls out of T8 if seeds depend on candidate index only. Add a test that runs with and without `parallel` and compares. |
| D10 | LS-STATS | Cumulative/derived LS metrics (success rate = improved/applied, gain per evaluation) exposed as helper methods on `LocalSearchStats` | Directly answers "does LS pay for itself?" for tuning `BestN` vs `Probabilistic` | LOW | Pure methods, no extra state. |
| D11 | F32 | f32 GP example (symbolic regression on f32 data) and README/docs note on when f32 helps (memory, interop, SIMD) and when it hurts (precision, tolerance) | Turns #293 into visible value | LOW | Fitness stays f64 (out-of-scope per PROJECT.md). |
| D12 | F32 | Single generic implementation path (one private `RealScalar`-style helper) so future float types do not need per-operator impl lists | Prevents the current 6 separate `*Convertible` traits from growing a 7th f32 impl each time | MEDIUM | Do **not** refactor the `*Convertible` traits in v3.1.0 (public, breaking to remove); add alongside if used at all. |
| D13 | LS-API | Runnable example of a custom operator on a `UniqueChromosome` (acceptance criterion) combining deadline, Baldwinian mode and `LocalSearchStats` output | Proves the three features compose | LOW | Reuse the TSP/timetabling-style data struct captured in the operator. |

### Anti-Features (Commonly Requested, Often Problematic)

| # | Feature | Why Requested | Why Problematic | Alternative |
|---|---------|---------------|-----------------|-------------|
| A1 | Make `GpNode::evaluate` / `MathNode` generic over `F: Float` in place (or add an associated `Value` type to `GpNode`) | "Straightforward f32 support in all algorithms" | `GpNode::evaluate(&[f64]) -> f64` is public; changing it, or turning `MathNode` into `MathNode<F=f64>`, risks breaking downstream impls and literal inference (`MathNode::Const(1.0)`); violates the no-breaking-changes constraint | Additive route: separate f32 primitive set (e.g. `MathNode32`) or f32 terminals widened at the `evaluate` boundary; defer a fully generic value type to v4. Needs a design decision (O1). |
| A2 | f32 fitness (`ChromosomeT::fitness() -> f32`) / generic fitness type | "f32 support" read literally | Explicitly out of scope: breaking change to `ChromosomeT` | Genes only; fitness stays f64 (PROJECT.md decision). |
| A3 | Replace all `*Convertible` traits with `num_traits::Float` bounds across all operators | argmin-style purity | Large rewrite, public-trait churn, risk of subtle numerical regressions in 20+ operators for little user value | Targeted f32 impls + coverage matrix test (T2). |
| A4 | ParadisEO-style full LS framework (neighbour objects, explorers, continuators, comparators, checkpoints) | "Proper" local-search architecture | Large API surface, hard to keep object-safe and additive, duplicates `Strategy`/`HillClimbEngine`; most users want a one-method hook | Single `ChromosomeLocalSearch::improve` + context + optional move-delta hook (D1). |
| A5 | OR-Tools-style neighbour-iterator operator interface (`Start`/`MakeNextNeighbor`) | Allows engine-controlled search metaheuristics | Forces every user to write an iterator state machine; engine would own acceptance logic that #296 already provides | Keep "improve in place" semantic. |
| A6 | Reheating / re-annealing schedules inside the per-call SA | argmin and SA literature offer them | An LS call has a budget of hundreds to thousands of moves; reheating inside it fights the GA's own restarts and adds three more knobs | Provide only `max_iterations` + cooling; if needed, offer reheating on a future standalone SA `Strategy`. |
| A7 | Fixed global default `T0` (e.g. ParadisEO's 10) | Simple | Meaningless for arbitrary fitness scales; either frozen search or random walk | Calibrated T0 (D4) with explicit override. |
| A8 | Adaptive/meta-Lamarckian LS operator selection, per-individual LS budget adaptation | Research literature | Research-grade complexity; not requested; would need per-operator stats first | Ship stats (#295) first; revisit once users can measure. |
| A9 | Applying built-in permutation LS to `MultiUniqueChromosome` or other types by "just trying" | Reuse | Cross-group moves would corrupt independent permutations; different gene layout | Scope to `UniqueChromosome`; MultiUnique follow-up must restrict moves within a group. |
| A10 | Async/background local search or LS in other engines (Island, DE, Cellular...) in this milestone | Completeness | Out of the four issues; Island/others have separate loops and observers | Ga only; document extension points. |
| A11 | Per-move / per-neighbour observer callbacks | Fine-grained tracing | Project explicitly rejects per-gene hooks (hot-loop overhead) | Per-generation `on_local_search` aggregate only. |
| A12 | Stats collected unconditionally (timers/counters always on) | Simplicity | Acceptance criterion: no measurable overhead when LS disabled | Gate all counters/timers behind "LS configured" (and timing behind wasm cfg). |

---

## Feature Dependencies

```
[#293 f32 genes]  (independent track; can run in parallel with the LS track)
    T1 RealGene for Range<f32>/MultiRange<f32>
        └──requires (nothing new)──> existing RealGene trait
        └──enables──> T4 engines (DE/Scatter/CMA/PSO/EDA) on f32
    T2 operator audit ──enables──> T4 (Ga with f32 + real operators)
    T5 GP f32 ──requires──> design decision on GpNode path (O1)  [independent of T1]
    (optional) f32 HillClimbing ──requires──> T1 + rewriting HillClimbingConfig without the unsafe Range<f64> cast

[#294 user-defined LS]
    T6 trait + with_local_search_operator
        └──requires──> T7 extraction of the LS loop into one helper (two inlined copies today)
        └──requires──> T8 deterministic ctx RNG (touches src/rng.rs + Probabilistic selection)
        └──requires──> T9 ProblemSolving in ctx, T10 deadline plumbing (wasm gated)
    T12 enum adapter ──requires──> T6

[#295 LS stats]
    T14/T15/T16/T17 ──requires──> T7 (single call site where candidates, before/after fitness and counters live)
    T16 evaluation counting ──enhanced by──> D3 (operator-reported delta evals)
    T18 tracing/metrics ──requires──> T15

[#296 permutation LS]
    T19/T21 operators ──requires──> T6 (struct operators implement ChromosomeLocalSearch; RNG/ProblemSolving from ctx)
    D1 delta hook ──requires──> operators being structs (not Copy enum variants)
    D4 T0 calibration ──requires──> T8 ctx RNG
    TSP example ──requires──> T19, T21 (+ D1 for the fast version)
    benchmark ──requires──> T19, T21
    stats in example ──enhanced by──> #295

Cross-track:
    #296 ──requires──> #294 (the issue allows `make_rng()` "until that exists", but the milestone order puts #294 first; do not build #296 on make_rng())
    #295 ──requires──> #294's extracted call site; custom operators are counted identically to built-ins
```

### Dependency Notes

- **#296 requires #294:** ctx RNG determinism, `ProblemSolving`, deadline and `Arc`-capable (delta hook) operator structs all come from #294. Building #296 first on `make_rng()` forces a rewrite.
- **#295 requires the T7 extraction:** the LS block exists twice in `ga/mod.rs`; instrumenting both is a bug source. Extract first, instrument once.
- **#293 is independent:** schedule as a parallel/first phase; no shared files with the LS track except an optional f32 hill-climbing generalisation.
- **Existing LS defects to fix on the way (they will otherwise corrupt #294/#295/#296 results):**
  1. `HillClimbingConfig::improve` is minimisation-only (`new_fitness < current_fitness`) and f64-only via an `unsafe` pointer cast.
  2. Errors are discarded (`let _ = ...improve(...)`).
  3. `Probabilistic` candidate selection uses a non-derived RNG.
  4. Constraint penalties are added to offspring fitness *before* the LS block, but the `fitness_fn` handed to LS is the raw objective, so LS compares a raw score to a penalised baseline (and drops the penalty when it sets fitness). Decide and document: either LS operates on penalised fitness or the engine re-applies penalties afterwards.
- **GenerationStats additions** are additive but `GenerationStats` has public fields and is serde-serialised: new field must carry `#[serde(default)]` (precedent: `cache_hits`).

---

## MVP Definition

### Launch With (v3.1.0)

- [ ] T1 + T2 + T3 + T4: f32 genes through all real-valued engines and operators with a coverage matrix test (core of #293, cheap because half the plumbing exists)
- [ ] T5 (scoped): GP with f32 terminals via the additive route + example (the literal #293 complaint); keep the decision to go additive explicit
- [ ] T6-T13: `ChromosomeLocalSearch`, `LocalSearchContext` (rng, generation, deadline, **problem_solving**), `with_local_search_operator`, extraction of the LS helper, enum adapter, tests for Lamarckian/Baldwinian/determinism/deadline, doc fix, example on `UniqueChromosome`
- [ ] T14-T18: `LocalSearchStats`, `on_local_search`, counting wrapper, tracing/metrics
- [ ] T19-T24: `PermutationHillClimbing` (Swap/Insertion/TwoOpt/Mixed, First/Best) and `SimulatedAnnealing` (geometric cooling, best-so-far), validity/property tests, TSP example, divan benchmark, docs page
- [ ] D1 (delta hook) at least for the TSP example, D2, D4/D5 (calibrated T0 and budget-derived cooling), D6

### Add After Validation (v3.1.x)

- [ ] D7 Or-opt neighbourhood: once Insertion is proven and users ask
- [ ] D8 `BestImprovement` sample-size tuning, D10 derived stat helpers: low cost, can ride a patch
- [ ] f32 `HillClimbing` for `RangeChromosome<f32>` (needs removal of the `unsafe` downcast path): trigger = user request
- [ ] MultiUnique-aware permutation LS (moves within a group)

### Future Consideration (v4+)

- [ ] Generic value type for GP nodes (breaking trait change) and truly generic float fitness (A1, A2)
- [ ] Partial-Lamarckian mode (write back improved DNA with probability p) and adaptive/meta-Lamarckian LS selection (A8)
- [ ] LS in non-`Ga` engines (Island, Cellular, ALPS, DE)
- [ ] Standalone SA/tabu `Strategy` with reheating (A6)

---

## Feature Prioritization Matrix

| Feature | User Value | Implementation Cost | Priority |
|---------|------------|---------------------|----------|
| T1 RealGene for f32 | HIGH | LOW | P1 |
| T2/T3/T4 f32 operator + engine coverage | HIGH | MEDIUM | P1 |
| T5 GP f32 (additive route) | HIGH (issue origin) | MEDIUM-HIGH | P1 (needs design spike) |
| T6-T13 pluggable LS (trait, ctx, deadline, adapter, extraction) | HIGH | MEDIUM | P1 |
| T9 ProblemSolving in ctx (+ fix min-only HC) | HIGH | LOW | P1 |
| T14-T18 LS stats + observer + tracing/metrics | MEDIUM-HIGH | LOW-MEDIUM | P1 |
| T19-T24 permutation HC + SA + TSP example | HIGH | MEDIUM | P1 |
| D1 delta-evaluation hook | HIGH | MEDIUM | P1 (without it TSP/QAP memetic is impractical beyond n~30) |
| D4/D5 SA auto T0 and budget-derived cooling | MEDIUM-HIGH | MEDIUM | P2 (P1 if SA default quality matters for the benchmark acceptance test) |
| D3 operator-reported evaluations | MEDIUM | LOW-MEDIUM | P2 |
| D6 Mixed = VND / random | MEDIUM | LOW | P2 (decide semantics in P1, trivial) |
| D9 determinism at any thread count | MEDIUM | LOW (falls out of T8) | P2 |
| D7 Or-opt | MEDIUM | MEDIUM | P3 |
| D8/D10 sampling and derived stats | LOW-MEDIUM | LOW | P3 |
| D11 f32 GP example/docs | MEDIUM | LOW | P2 |
| D12 unified float helper | LOW | MEDIUM | P3 |

**Priority key:** P1 must have for v3.1.0; P2 should have; P3 nice to have.

---

## Competitor Feature Analysis

| Feature | ParadisEO / OR-Tools | DEAP / Jenetics / ECJ / pymoo | argmin / Rust numerics | Our Approach |
|---------|----------------------|-------------------------------|------------------------|--------------|
| Pluggable LS in EA loop | First-class (`moLocalSearch` as operator; OR-Tools operator + metaheuristic) | Hand-rolled (loop, custom Alterer/Breeder/callback) | n/a | Object-safe trait + context + existing application strategies and Lamarckian/Baldwinian modes |
| Eval counting for LS | Built-in counters/monitors | `nevals` logbook (DEAP); jMetal `getEvaluations()` | n/a | Wrapper counter + optional operator-reported delta evals |
| LS wall-clock bound | OR-Tools `time_limit`, `lns_time_limit` | Manual | n/a | `ctx.deadline` + engine check before each call |
| Deterministic parallel LS | Varies | ECJ per-thread RNG (MEDIUM) | n/a | Per-call RNG derived from (seed, generation, candidate index): identical for any thread count |
| Incremental/delta move evaluation | Core design (`moEval` partial eval; OR-Tools deltas) | None | n/a | Optional `MoveDelta` hook, black-box fallback |
| SA defaults | `moSA`: T0=10, alpha=0.9, span=100, Tf=0.01 | n/a | argmin: user T0 (examples 100), reannealing options | Calibrated T0 from acceptance ratio, budget-derived alpha, best-so-far return |
| f32 support | n/a | Python floats (f64) | `ArgminFloat` blanket trait over `Float` | Additive: `RealGene` impls + coverage matrix; fitness stays f64; GP via additive f32 primitive set |

---

## Open Questions (carry into roadmap/phase research)

- **O1 (blocks T5):** GP f32 route. Recommended: additive f32 primitive set + widening at the `GpNode::evaluate` boundary. Needs a short design spike: does the user need f32 *evaluation* (speed/memory) or only f32 *constants/terminals*? If the former, a parallel trait (e.g. `GpNode32`) plus engine generics is MEDIUM-HIGH, otherwise LOW.
- **O2:** Penalty interplay (dependency note 4): should LS see penalised or raw fitness? Needs an explicit decision before #294 tests are written.
- **O3:** `best_delta` sign convention and `improved` definition under Baldwinian mode (pin by test).
- **O4:** SA default chi0 and alpha for the memetic setting: pick from a benchmark during the #296 phase (current numbers are literature-range recommendations, MEDIUM/LOW).
- **O5:** Whether the operator context should also carry the *generation-start* baseline fitness or the candidate index (useful for custom operators and for stats).

## Sources

- argmin `ArgminFloat` source (float.rs, argmin 0.11): https://docs.rs/crate/argmin/latest/source/src/core/float.rs (HIGH)
- argmin `SimulatedAnnealing` docs: https://docs.rs/argmin/latest/argmin/solver/simulatedannealing/struct.SimulatedAnnealing.html (HIGH)
- ParadisEO `moSA.h` defaults: https://raw.githubusercontent.com/nojhan/paradiseo/master/mo/src/algo/moSA.h (HIGH)
- ParadisEO `moSimpleCoolingSchedule.h`: https://raw.githubusercontent.com/nojhan/paradiseo/master/mo/src/coolingSchedule/moSimpleCoolingSchedule.h (HIGH)
- ParadisEO overview / MO tutorials (partial evaluation emphasis): https://nojhan.github.io/paradiseo/ (MEDIUM)
- OR-Tools routing options (metaheuristics, time/solution limits): https://developers.google.com/optimization/routing/routing_options (HIGH)
- OR-Tools `LocalSearchOperator` (Start/MakeNextNeighbor): https://or-tools.github.io/docs/javadoc/com/google/ortools/constraintsolver/LocalSearchOperator.html (MEDIUM, from search snippet)
- jMetal operators doc and legacy `MutationLocalSearch`: https://jmetal.readthedocs.io/en/latest/operators.html , https://jmetal.sourceforge.net/javadoc/jmetal/operators/localSearch/MutationLocalSearch.html (MEDIUM)
- memeticga (DEAP-based VNS memetic GA for permutations): https://pypi.org/project/memeticga/ (MEDIUM)
- Memetic taxonomy and design issues: Krasnogor & Smith tutorial https://uwe-repository.worktribe.com/OutputFile/1046942 ; Ong & Keane meta-Lamarckian https://eprints.soton.ac.uk/22794 ; Lamarckian/Baldwinian guidance https://arxiv.org/pdf/1112.4323 (MEDIUM)
- SA initial temperature: Ben-Ameur, "Computing the initial temperature of simulated annealing" (2004) https://www.doi.org/10.1023/B:COAP.0000044187.23143.BD (title/abstract via search; MEDIUM); SA overview with cooling ranges https://Www.wikipedia.org/wiki/Simulated_annealing (MEDIUM); reheating example in VRP paper https://arxiv.org/pdf/2602.23685 (MEDIUM)
- moptipy temperature schedules (bounds-based exponential): https://thomasweise.github.io/moptipy/_modules/moptipy/algorithms/modules/temperature_schedule.html (HIGH)
- TSP local search (2-opt O(1) delta, neighbour lists, don't-look bits, first vs best improvement): Stuetzle course slides https://imada.sdu.dk/u/march/Teaching/AY2014-2015/DM841/Slides/dm841-lec12.pdf and related DM811/DM841 handouts; Babin et al. https://blogue.hec.ca/permanent/babin/pub/Babi05a.pdf (MEDIUM)
- Codebase (read directly, HIGH): `/Users/luis/PROYECTOS/genetic-algorithms/src/operations/local_search.rs`, `src/engines/ga/mod.rs` (LS blocks ~1636 and ~2875), `src/traits/real_gene.rs`, `src/traits/real_valued_mutation.rs`, `src/operations/crossover.rs` (`try_type!(f32)`), `src/operations/mutation/*.rs` (`*Convertible for f32`), `src/engines/gp/node.rs` and `primitives.rs`, `src/configuration.rs` (`LocalSearchConfiguration`), `src/stats.rs` (`GenerationStats`)
- GitHub issues #293-#296 (read via `gh issue view`)

Not verified by fetch (training-knowledge, treat as LOW): Jenetics/ECJ/pymoo having no first-class memetic hook; ECJ per-thread RNG reproducibility; exact recommended chi0 for SA inside a memetic loop.

---
*Feature research for: v3.1.0 f32 support & pluggable local search (Rust EC library)*
*Researched: 2026-12-10*
