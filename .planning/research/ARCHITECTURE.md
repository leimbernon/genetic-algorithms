# Architecture Research — v3.1.0 (f32 Support & Pluggable Local Search)

**Domain:** Rust evolutionary-computation library (`genetic_algorithms`), subsequent milestone on an existing 42K-LOC crate
**Researched:** 2026-12-10
**Confidence:** HIGH for integration points (read from source), MEDIUM for compile-level claims (Rust coherence / coercions reasoned, not compiled — verify with a 10-line spike at the start of each phase)

Scope: ONLY what is needed for #293 (f32), #294 (pluggable LS), #295 (LS stats), #296 (permutation LS). Existing architecture is in `CLAUDE.md`.

---

## Key Findings (read these first)

1. **f32 is mostly already done.** GA-level crossover/mutation dispatch already tries `f64, f32, i32, i64` (`try_type!` macros in `src/operations/crossover.rs`, `*Convertible` traits with `f32` impls in `gaussian.rs`, `polynomial.rs`, `non_uniform.rs`, `sbx.rs`, `arithmetic.rs`, `blend_alpha.rs`; `ValueMutable for RangeChromosome<f32>` exists in `value.rs:88`). The real gaps are: (a) `RealGene` has impls for `f64` only (`src/traits/real_gene.rs:54,79`) which blocks **DE, Scatter, CMA-ES, PSO, EDA** for f32; (b) `GpNode::evaluate(&[f64]) -> f64` + `MathNode::Const(f64)` hard-wire GP to f64; (c) built-in `HillClimbing` LS downcasts to `Range<f64>` only (`local_search.rs:218`).
2. **The memetic step is copy-pasted in two run loops** (`run_with_callback` at `src/engines/ga/mod.rs:1635` and `run_lexicase_with_callback` at `:2874`). Extract it once into `src/engines/ga/memetic.rs` *before* adding context/stats, otherwise every change is made twice.
3. **The LS step runs BEFORE `gen_stats` exists** (LS at step 3a, `collect_generation_stats` at ~`:1913`). Stats must be produced as a local `Option<LocalSearchStats>` hoisted to loop scope and attached next to `gen_stats.true_fitness_calls = ...` (`:1933`) — same pattern as the surrogate/cache stats.
4. **`local_search.rs` does NOT need to be converted to a directory module.** The crate already uses the non-`mod.rs` layout (`crossover.rs` + `crossover/`, `mutation.rs` + `mutation/`). Keep `src/operations/local_search.rs` and add `src/operations/local_search/*.rs` siblings declared with `pub mod x;` inside it. Zero path changes, zero re-export churn. Do NOT also create `local_search/mod.rs` (E0761).
5. **Existing LS has latent bugs the new engine step must not inherit** (see Pitfalls-for-this-milestone): `ls_config.hill_climbing` is never read (engine uses `ls_config.method.improve` → `HillClimbingConfig::default()`); HillClimbing hard-codes `new < current` (wrong under `Maximization`); errors from `improve` are swallowed (`let _ =`); `fitness_fn` `.expect()` panics in batch-evaluator mode; uses `make_rng()` (global counter, order-dependent under rayon).

---

## Recommended Architecture

### Per-generation data flow after this milestone (changes marked `[NEW]` / `[MOD]`)

```
for i in start_gen..total_gens                          (mod.rs:1453; lexicase twin :~2640)
  1 selection → 2 crossover+mutation → batch/cache eval → repair → constraint penalty
  3a [MOD] memetic step                                  (was inline :1635-1735)
        let mut ls_stats: Option<LocalSearchStats> = None;           [NEW hoisted local]
        if let Some(cfg) = &self.configuration.local_search_configuration {
            ls_stats = Some( memetic::apply_local_search(            [NEW fn, memetic.rs]
                 &mut offspring_buf, &*ls_op, &ff, cfg, i, problem_solving,
                 ls_deadline, strict )? );
            self.notify(|o| o.on_local_search(i, ls_stats.as_ref().unwrap()));   [NEW hook]
        }
  3  merge → 3.5 elitism → 4 survivor → ... → best update
  collect gen_stats
        gen_stats.true_fitness_calls = ...;
        gen_stats.local_search = ls_stats;                               [NEW field assignment]
  extension → stats.push → on_generation_end (stats now carry local_search) → checkpoint → stopping
```

`ls_op: Arc<dyn ChromosomeLocalSearch<U>>` and `ls_deadline: Option<Instant>` are resolved **once before the loop** (next to `start_time`, `mod.rs:~1425`), not per generation.

### Component boundaries — NEW vs MODIFIED

| Component | File | NEW / MOD | Responsibility | Talks to |
|-----------|------|-----------|----------------|----------|
| `ChromosomeLocalSearch<U>` trait | `src/traits/operators.rs` (+ re-export in `src/traits.rs:67`, `src/prelude.rs:63`, `src/lib.rs:437`) | NEW | Object-safe LS extension point (`Send + Sync`, no generic methods) | `memetic.rs`, adapters, user code |
| `LocalSearchContext<'a>` | `src/operations/local_search/context.rs` | NEW | Per-call `rng`, `generation`, `deadline`, **`problem_solving`** (+ `deadline_passed()` helper); `#[non_exhaustive]` + `new(..)` | trait impls |
| Adapters | `src/operations/local_search/adapter.rs` | NEW | `impl ChromosomeLocalSearch<U> for LocalSearch`, `for HillClimbingConfig`, newtype `LegacyLocalSearch<T: LocalSearchOperator>` | enum, legacy trait |
| `neighbourhood.rs` | `src/operations/local_search/neighbourhood.rs` | NEW | Shared `Neighbourhood {Swap, Insertion, TwoOpt, Mixed}`; in-place apply + exact undo | PHC, SA |
| `PermutationHillClimbing` | `.../permutation_hill_climbing.rs` | NEW | `Config` struct + `ChromosomeLocalSearch` impl | context, neighbourhood |
| `SimulatedAnnealing` | `.../simulated_annealing.rs` | NEW | geometric cooling, tracks best-so-far, restores best | same |
| `LocalSearch` enum | `src/operations/local_search.rs` | MOD | + `PermutationHillClimbing(PermutationHillClimbingConfig)`, `SimulatedAnnealing(SimulatedAnnealingConfig)`; `pub mod` decls; fix `factory_with_config` (`_ => config`) and legacy `LocalSearchOperator` match (new variants → `Err(LocalSearchError("requires ChromosomeLocalSearch context"))`) | everything |
| `make_rng_stream` | `src/rng.rs` | NEW fn | Pure `(seed: Option<u64>, generation, index) -> SmallRng`; does NOT touch `COUNTER` | `memetic.rs` |
| Memetic step | `src/engines/ga/memetic.rs` (+ `mod memetic;` in `ga/mod.rs`) | NEW | candidate selection, parallel/sequential execution, Baldwin/Lamarck merge, stats reduction | `Ga` run loops |
| `Ga.local_search_operator` field | `src/engines/ga/mod.rs` struct (`:~300-419`) + `Default` (`:436-463`) | MOD | `Option<Arc<dyn ChromosomeLocalSearch<U>>>`; **not** in `GaConfiguration` (that struct is `Clone + PartialEq + Debug + serde`) | `with_local_search_operator` |
| `Ga::with_local_search_operator` | `src/engines/ga/mod.rs` next to `with_local_search` (`:1234`) | NEW method | stores Arc; `get_or_insert_with(LocalSearchConfiguration::default)` so strategy/mode apply | builder |
| Run loops | `mod.rs` `:1635-1735`, `:2874-…` | MOD | replace inline block with `memetic::apply_local_search`; hoist `ls_stats`; attach to `gen_stats` (`:1933`, lexicase twin ~`:3170`) | observer |
| `LocalSearchStats` | `src/stats.rs` | NEW type | `applied, improved, improvements, best_delta, evaluations, elapsed`; `Debug, Clone, Copy, Default, PartialEq` + serde | observer, GenerationStats |
| `GenerationStats.local_search` | `src/stats.rs` | MOD | `Option<LocalSearchStats>` + `#[cfg_attr(feature="serde", serde(default))]`; `None` in both ctors | all |
| Literal constructions of `GenerationStats` | `src/engines/permutate/engine.rs:118`, `src/engines/hill_climb/engine.rs:147`, `tests/observe/visualization/test_visualization.rs:16,35` | MOD | add `local_search: None` | — |
| `GaObserver::on_local_search` | `src/observe/observer/mod.rs` (after `on_extension_triggered`, `:148`) | NEW default-no-op hook | `fn on_local_search(&self, _generation: usize, _stats: &LocalSearchStats) {}` | engines |
| Observer impls | `composite.rs` (forward, near `:182`), `log.rs`, `tracing_observer.rs`, `metrics_observer.rs` (both feature-gated) | MOD | emit event / counters | — |
| `OperatorCompat::is_permutation_encoding()` | `src/traits/operator_compat.rs` | NEW default method (`false`; `true` on `UniqueChromosome`) | build-time guard for perm LS variants | `Ga::build()` |
| `RealGene for Range<f32>` / `MultiRangeGenotype<f32>` | `src/traits/real_gene.rs` | NEW impls | `as f64` / `as f32` conversion | DE, Scatter, CMA, PSO, EDA |
| `MathNode32` + `Node<MathNode32>::eval_with_vars(&[f32]) -> f32` | `src/engines/gp/primitives_f32.rs` (re-export `gp/mod.rs:34`) | NEW | f32 primitive set implementing existing `GpNode` | `GpGa<MathNode32>` |

---

## #293 — f32 integration

### RealGene: keep the f64 API, add f32 impls (recommended, non-breaking)

Do **not** make `RealGene` generic over a scalar (`RealGene<S>`): every engine bound `U::Gene: RealGene` (cma `engine.rs:337,349`, de `engine.rs:56,66`, pso `:99,177,188`, scatter `:87,96`, eda `:492,503`) would need a scalar parameter and associated-type defaults are unstable. All engines already do their math in `f64` (`real_value()`/`with_real_value(f64)`), so the conversion boundary *is* the gene:

```rust
// src/traits/real_gene.rs  (use a small macro to avoid 4x duplication)
macro_rules! impl_real_gene_range { ($t:ty) => {
    impl RealGene for Range<$t> {
        #[inline] fn real_value(&self) -> f64 { self.value as f64 }
        #[inline] fn with_real_value(&self, v: f64) -> Self { let mut g = self.clone(); g.value = v as $t; g }
        #[inline] fn bounds(&self) -> Option<(f64, f64)> { self.ranges.first().map(|&(lo, hi)| (lo as f64, hi as f64)) }
    }
}}
impl_real_gene_range!(f64); impl_real_gene_range!(f32);
// MultiRangeGenotype<f32>: same, bounds = Some((lo as f64, hi as f64))
```

- `value as f32` after the engine clamps in f64 can never leave `[lo, hi]` (bounds are themselves f32, rounding is monotonic) — no extra clamp needed.
- Do NOT add `i32`/`i64` impls: silently rounding DE/CMA state is a different feature.
- Update the module doc of `real_gene.rs` ("treating gene values as f64") and the `RealGene` doc table in `docs/traits.md`.
- **Engine precision risk (needs tests, not code):** engines that re-read state from genes each generation quantize to f32 — CMA mean recompute (`cma/engine.rs:694,804,871`), PSO positions (`pso/engine.rs:394`, velocities are f64 state but positions snap each step), Scatter. Near convergence `sigma < ~1e-7*|x|` the f32 mean cannot move. Add per-engine f32 convergence tests with a loose tolerance (1e-3) rather than reusing the f64 tolerances in `tests/engines/*/`.

### GA-level operators (audit + tests only)

Already f32-capable via `try_type!`/`*Convertible`. Work is: add `Range<f32>` and `MultiRange<f32>` regression tests per operator family (extend `tests/operations/test_mutation_*.rs`, `test_crossover_*.rs`; `test_mutation_differential.rs` already has an f32 population helper), and an end-to-end `Ga<Range<f32>>` run. Audit `MultiRangeChromosome<f32>` paths in `types/chromosomes/multi_range.rs` and initializers (`range_random_initialization::<f32>` must resolve — it is used as `::<f64>` in tests so it is generic). `niching/distance.rs` uses `T: Into<f64>` (satisfied by f32).

### GP f32 (`GpGa`)

`GpNode::evaluate(&self, args: &[f64]) -> f64` (`gp/node.rs:62`) is the hard-wire. Changing the trait is breaking; making `MathNode<T = f64>` generic risks inference regressions on `MathNode::Const(1.0)`. Recommended non-breaking design: **a new built-in node type**, nothing else in the engine changes (the GP engine is generic over `N: GpNode`; only docs mention `MathNode`):

```rust
// src/engines/gp/primitives_f32.rs
#[derive(Clone, Debug)]
pub enum MathNode32 { Add, Sub, Mul, ProtectedDiv, Const(f32), Var(usize) }
impl GpNode for MathNode32 {
    fn evaluate(&self, a: &[f64]) -> f64 {           // trait boundary stays f64; math is f32
        match self {
            Self::Add => (a[0] as f32 + a[1] as f32) as f64,
            ... 
            Self::ProtectedDiv => if (a[1] as f32).abs() < 1e-6 { 1.0 } else { (a[0] as f32 / a[1] as f32) as f64 },
            Self::Const(v) => *v as f64, Self::Var(_) => 0.0 }
    }
    fn sample_random_terminal(rng: &mut impl Rng) -> Self { Self::Const(rng.random_range(-1.0f32..=1.0)) }
    ...
}
impl Node<MathNode32> { pub fn eval_with_vars(&self, vars: &[f32]) -> f32 { ... } }
```
f32 → f64 → f32 round-trips are exact, so tree results are bit-identical to native f32 evaluation. Needs `Default` (`Const(0.0)`), `Display`, mirror of `MathNode` impls. Add `examples/gp_symbolic_regression_f32.rs` and a test in `tests/gp.rs`; fitness stays `f64` (`Fn(&Node<N>) -> f64`). Keep `eval_with_vars` named identically — it is an inherent method on a *different* concrete `Node<_>` instantiation, so no clash with `Node<MathNode>::eval_with_vars`.

---

## #294 — pluggable local search

### Trait, context, and the module layout

```rust
// src/traits/operators.rs (next to LocalSearchOperator)
pub trait ChromosomeLocalSearch<U: LinearChromosome>: Send + Sync {
    fn improve(&self, individual: &mut U,
               fitness_fn: &(dyn Fn(&[U::Gene]) -> f64 + Sync),
               ctx: &mut LocalSearchContext<'_>) -> Result<usize, GaError>;
}
```
Object-safe: no generic methods, `U` is a trait parameter. Keep `LocalSearchOperator` untouched (still used by direct callers and its tests).

`LocalSearchContext` deviates from the issue text in two additive ways (recommend both):
- **`problem_solving: ProblemSolving` field** — the issue requires all built-ins "respect `ProblemSolving`" but the context as specified has no way to know it; without it each operator would need constructor args duplicating engine config.
- **`#[non_exhaustive]` + `LocalSearchContext::new(rng, generation, deadline, problem_solving)`** and a `deadline_passed()` helper that internally gates `Instant::now()` with `#[cfg(not(target_arch = "wasm32"))]` so operators never write cfgs. `deadline: Option<Instant>` as a *type* is fine on wasm; only instantiation is gated (CLAUDE.md rule).

Module wiring (edit `src/operations/local_search.rs` header only):
```rust
pub mod adapter;  pub mod context;  pub mod neighbourhood;
pub mod permutation_hill_climbing;  pub mod simulated_annealing;
pub use context::LocalSearchContext;
pub use permutation_hill_climbing::{PermutationHillClimbingConfig, Acceptance};
pub use simulated_annealing::SimulatedAnnealingConfig;
```
plus extend the `pub use local_search::{...}` list in `src/operations.rs:35` (the file is `operations.rs`, there is no `operations/mod.rs`). Existing items (`LocalSearch`, `HillClimbingConfig`, `factory`, ...) stay in place so every old path compiles. `HillClimbingConfig` body may stay in `local_search.rs` (minimal diff) or move to `hill_climbing.rs` with a `pub use` — optional.

### Adapter from `LocalSearch` enum (and legacy trait) to the new trait

- **Do not write a blanket `impl<T: LocalSearchOperator> ChromosomeLocalSearch<U> for T`.** It makes any downstream type that implements both traits un-implementable and is a semver hazard. Instead:
  1. `impl<U: LinearChromosome + Send + Sync + 'static + Clone> ChromosomeLocalSearch<U> for LocalSearch` (match on variant → config's own impl),
  2. `impl ... for HillClimbingConfig` (new, context-aware: uses `ctx.rng`, `ctx.problem_solving`; replace the `unsafe` pointer cast by `(individual as &mut dyn Any).downcast_mut::<Range<f64>>()` / `Range<f32>` — safe because `U: 'static`; this also delivers f32 HillClimbing),
  3. `pub struct LegacyLocalSearch<T>(pub T)` newtype for any user type implementing the old `LocalSearchOperator`.
- The old `impl LocalSearchOperator for HillClimbingConfig` stays byte-for-byte (minimization-only semantics for direct callers).
- **Engine operator resolution (once per run):**
  ```rust
  let ls_op: Arc<dyn ChromosomeLocalSearch<U>> = self.local_search_operator.clone()
      .unwrap_or_else(|| match cfg.method {
          LocalSearch::HillClimbing => Arc::new(cfg.hill_climbing),   // honours the field that is ignored today
          other => Arc::new(other),
      });
  ```
  This is a (desirable) behavior change for users who set `hill_climbing` and saw no effect, and for `Maximization` users — ship with explicit tests and a CHANGELOG "fixed" entry.

### Parallel vs sequential execution (inside `memetic.rs`)

Keep the existing shape: select candidate indices (strategy `match` moves verbatim; `Probabilistic` keeps calling `crate::rng::make_rng()` sequentially so seeded golden tests don't shift), clone candidates into `selected: Vec<U>`, run, merge back. Share one per-candidate closure, duplicate only the iterator (CLAUDE.md D-06 gate):

```rust
let work = |(&idx, ind): (&usize, &mut U)| -> Outcome { run_one(idx, ind, ...) };   // body shared
#[cfg(all(not(target_arch = "wasm32"), feature = "parallel"))]
let outcomes: Vec<Outcome> = candidates.par_iter().zip(selected.par_iter_mut()).map(work).collect(); // indexed collect = ordered
#[cfg(any(target_arch = "wasm32", not(feature = "parallel")))]
let outcomes: Vec<Outcome> = candidates.iter().zip(selected.iter_mut()).map(work).collect();
```
- **Reduce sequentially over the ordered `Vec<Outcome>`** (no atomics/Mutex on the hot path; f64 sums are deterministic).
- **Merge:** Lamarckian → `offspring[idx] = improved` (move); Baldwinian → `offspring[idx].set_fitness(improved.fitness())` only. Working on clones removes the existing `original_dnas` save/restore entirely (same clone count as today's parallel path).
- Do not apply LS to `population` parents — only `offspring_buf`, before merge (unchanged).

`run_one` (per candidate):
1. If `deadline` is `Some(d)` and `Instant::now() >= d` (gated) → `Outcome::skipped()` (not counted in `applied`). `Instant::now()` is only called when a deadline exists.
2. `let before = ind.fitness();`
3. `let mut rng = rng::make_rng_stream(rng_seed, generation as u64, idx as u64);`
4. Wrap `ff` in a counting closure: `let n = AtomicUsize::new(0); let counted = |g: &[U::Gene]| { n.fetch_add(1, Relaxed); ff(g) };` (per-call atomic, no contention; evaluations the operator makes through its own incremental evaluator are "not countable" — document).
5. `let r = op.improve(ind, &counted, &mut LocalSearchContext::new(&mut rng, generation, deadline, ps));`
6. `after = ind.fitness()`; `gain = oriented(before, after, ps)` (positive = better, NaN-safe); `improved = gain > 0.0`.

**Errors:** propagate `Err` (first by index) when the operator came from `with_local_search_operator` (`strict = true`); for the legacy enum path keep today's silent-skip to honour "no breaking changes" (today `let _ =` swallows e.g. HillClimbing on a non-`Range<f64>` chromosome). Replace `.expect("Fitness function required...")` (`mod.rs:~1663`) with `GaError::ConfigurationError` (batch-evaluator mode has no `fitness_fn`).

### Deterministic per-call RNG from `crate::rng`

`make_rng()` derives from `SEED ⊕ COUNTER.fetch_add` — **call-order dependent**, so using it inside a rayon closure is not reproducible, and it also mutates the stream every other operator sees. Add a pure derivation instead:

```rust
// src/rng.rs
pub fn make_rng_stream(seed: Option<u64>, generation: u64, index: u64) -> SmallRng {
    match seed {
        Some(s) => SmallRng::seed_from_u64(splitmix64(s ^ splitmix64(generation) ^ splitmix64(index.wrapping_add(0x9E37_79B9_7F4A_7C15)))),
        None => SmallRng::from_os_rng(),
    }
}
```
- Pass `self.configuration.rng_seed` (the `Ga`'s own value) rather than reading the global `SEED` static: immune to two seeded `Ga`s in one process (tests) clobbering the global, and the checkpoint-resume path keeps working because `generation` is the absolute `i`.
- `index` = offspring index `idx` (not rank in `candidates`), so BestN/Probabilistic selection changes don't reshuffle streams of unselected individuals.
- It never touches `COUNTER`, so existing seeded golden tests (`tests/golden/*`) are unchanged when LS is off.
- Unseeded: `from_os_rng()` (matches `make_rng()`). The acceptance test "two seeded runs with `RAYON_NUM_THREADS=1` identical" additionally needs the rest of the GA deterministic, which already requires 1 thread today.

### Deadline

`let ls_deadline: Option<Instant> = max_duration_secs.map(|s| start_time + Duration::from_secs_f64(s))`, computed next to `start_time` (`:1425`) behind `#[cfg(not(target_arch = "wasm32"))]`; `None` on wasm. Operators poll `ctx.deadline_passed()` every ~64 iterations; the engine checks before starting each call.

---

## #295 — stats and observer

**Where collected:** only inside `memetic::apply_local_search` (reduction of `Vec<Outcome>`), returned by value.
- `applied` = outcomes not skipped; `improved` = `gain > 0`; `improvements` = Σ operator-returned counts; `best_delta` = max gain (≥ 0; **sign convention: positive means better for both Min and Max** — the issue text "sign follows ProblemSolving" is ambiguous; confirm during requirements); `evaluations` = Σ counted calls; `elapsed` = wall-clock of the whole step (`Instant` gated; `Duration::ZERO` on wasm).
- `Some(LocalSearchStats::default())` whenever LS is configured (even if `EveryNGenerations` skipped this generation) gives a gap-free time series; `None` only when `local_search_configuration.is_none()`. Fire `on_local_search` only when `applied > 0`.
- **Zero overhead when LS is off:** all of it sits inside `if let Some(cfg) = &…local_search_configuration`; the only unconditional cost is one `Option` local + one field assignment per generation.
- Timing is taken even without an observer (stats need it) — acceptable because LS is opt-in and dominated by fitness calls.

**Hook:** default-no-op `on_local_search(&self, generation: usize, stats: &LocalSearchStats)`; forward in `CompositeObserver`; `LogObserver` adds an `info!(target="ga_events", …)` line to keep its "reproduces all log output" contract; `TracingObserver` emits a `tracing::info!` inside the current generation span (copy the `gen_span` guard pattern of `on_extension_triggered`, `tracing_observer.rs:233`); `MetricsObserver` adds counters `ga.local_search.{applied,improved,improvements,evaluations}`, gauge `ga.local_search.best_delta`, histogram `ga.operator.local_search_ms` (same family as `ga.operator.survivor_ms`) and updates its header table ("11 per-generation metrics" is quoted in docs/PROJECT). All `Send + Sync`; no allocation.

**Semver note:** adding a `pub` field to `GenerationStats` breaks external struct-literal construction. Precedent exists (`cache_hits`, `true_fitness_calls` were added the same way); keep consistent, note it in CHANGELOG. `GenerationStats` is `Debug + Clone` only (no `PartialEq`), so no derive fallout. Checkpoints: the `serde(default)` attribute keeps old checkpoint files loading.

---

## #296 — permutation LS operators

- Variants carry their config: `LocalSearch::PermutationHillClimbing(PermutationHillClimbingConfig)` and `SimulatedAnnealing(SimulatedAnnealingConfig)`; configs are `Copy + Clone + Debug + PartialEq + serde`, so `LocalSearch` stays `Copy` and the existing unit variant `HillClimbing` keeps its serde representation (checkpoint-compatible). Exhaustive `match LocalSearch` exists only in `local_search.rs` (`improve`, `factory_with_config`) — fix both there.
- Implement the operators **generically over `U: LinearChromosome`** using reorder-only moves on `individual.dna_mut()` (`swap`, `rotate_left/right(1)` on a sub-slice for insertion, `reverse()` for 2-opt). Every move is a permutation of the existing genes, so validity ("no duplicates, same alphabet") holds by construction with zero allocation, and each move has an exact inverse for undo. This avoids needing a concrete `T` for `UniqueChromosome<T>` inside the non-generic enum adapter (no `Any` downcast over an open set of `T`).
- Guard misuse at `Ga::build()` (which already has `U: OperatorCompat`, `lifecycle.rs:16`): add defaulted `OperatorCompat::is_permutation_encoding() -> bool { false }`, `true` for `UniqueChromosome`, and return `GaError::ConfigurationError` if a permutation LS variant is configured on any other type. `MultiUniqueChromosome` must stay `false` (moves would cross group boundaries; `GroupAware` offers `group_ranges()` if group-restricted moves are wanted later). Custom `with_local_search_operator` ops are not checked.
- Operators call `individual.fitness()` as the baseline and `set_fitness(best)` at the end (engine does not re-evaluate); respect `ctx.problem_solving`; use `ctx.rng` only.
- SA must keep best-so-far (clone DNA only when a new best is found) and restore it at the end, so it is never worse than the input; `improvements` = number of new-best events. HC `BestImprovement` with optional `sample_size` must sample moves via `ctx.rng` (no full O(n²) scan for large n).
- Tests (`tests/operations/test_local_search.rs`, register in `tests/test_operations.rs`): permutation validity (all neighbourhoods, both `ProblemSolving`), monotonic for HC, SA ≤ input, deadline honoured, determinism with fixed `LocalSearchContext` rng, Lamarckian vs Baldwinian, `improved` count with a deterministic operator. TSP example (`examples/tsp_memetic.rs`, closes #153), bench `benches/memetic_permutation.rs` + `[[bench]] harness=false` in `Cargo.toml`, `docs/memetic.md` rewrite (its header still says "as of Phase 45"; it already mentions `src/operations/local_search/`).

---

## Patterns to Follow

1. **Extract-then-extend:** move the memetic block to `engines/ga/memetic.rs` (as was done for `adaptive.rs`, `aos.rs`, `batch.rs`, `cache.rs`) in a behavior-preserving commit, then layer context/stats on it.
2. **Pure derivation, not shared mutable state, for parallel RNG** (`make_rng_stream`).
3. **Indexed parallel collect + sequential reduce** for deterministic stats.
4. **Default-no-op observer hooks + `Option` fields + `serde(default)`** — the established additive-change recipe in this crate.
5. **Concrete adapters / newtype instead of blanket impls** for legacy-trait bridging.

## Anti-Patterns to Avoid

- **Putting the `Arc<dyn …>` operator in `GaConfiguration`** — breaks `Clone/PartialEq/Debug/serde` derives and checkpoint overwrite (`self.configuration = ckpt.configuration`, `mod.rs:1325`, would silently drop it).
- **Calling `crate::rng::make_rng()` inside the parallel closure** — non-reproducible and perturbs other operators' streams.
- **Reading stats from the operator's return value alone** — compute `improved`/`best_delta` from engine-observed fitness before/after so Baldwinian and custom operators are counted uniformly.
- **Re-evaluating after LS** — contract is "operator sets fitness"; the engine must not call `calculate_fitness()` on candidates.
- **Editing both run-loop copies independently** — extract first.
- **Adding `local_search/mod.rs` next to `local_search.rs`** (E0761).

## Known pitfalls specific to this integration

| Pitfall | Where | Mitigation |
|---------|-------|-----------|
| Constraint penalty vs LS baseline: LS runs after penalties (`mod.rs:~1596-1632`) so `individual.fitness()` is penalized but `fitness_fn(dna)` is raw → spurious "improvement" and penalty dropped | memetic step ordering | Document; optionally skip/warn when `constraint_fns.is_some()`; or run LS before penalty block (changes existing order — decide in phase planning) |
| Fitness cache wraps `fitness_fn` (Mutex) → LS evals contend/ hit cache; `evaluations` counts calls not true evals | `build()` `wrap_with_cache` | Document in `LocalSearchStats` rustdoc |
| `Island`/other engines never run the memetic step | only `Ga` loops contain it | State in docs; out of scope |
| f32 precision floor in CMA/PSO/Scatter | engines re-read state from genes | f32-specific tolerances; optional follow-up: keep f64 shadow state |
| Global `SEED` static shared across concurrently running tests | `rng.rs` | New LS tests should pass `with_rng_seed` and avoid relying on the global; keep determinism tests `#[serial]`-style if the repo already does |
| Hill-climb "retry loop" for stochastic tests | tests | Reuse the 10-iteration retry convention from issues |

## Performance considerations

| Concern | Small (pop ≤ 100) | Large (pop ≥ 10K, expensive fitness) |
|---------|-------------------|-------------------------------------|
| LS candidate clones | negligible | `BestN`/`Probabilistic` keep clones small; for `AllOffspring` iterate `offspring_buf.par_iter_mut()` directly (skip clone) in Lamarckian mode |
| Stats | one `Vec<Outcome>` per generation | same, O(candidates) |
| Perm moves | in-place O(k) swap/rotate/reverse, no alloc | SA best-copy only on new best |
| `Instant::now()` per call | only when deadline set | same |

---

## Suggested Build Order (dependency-driven)

Prereq (CLAUDE.md): first commit on the milestone branch bumps `Cargo.toml` to `3.1.0`.

| # | Phase | Issues | Depends on | Notes |
|---|-------|--------|-----------|-------|
| 1 | **f32 for real-valued engines** — `RealGene` impls, GA-operator f32 audit/tests, per-engine f32 convergence tests, docs | #293 | none | Smallest, highest external value (reporter is waiting); independent of LS; can run in parallel with phase 3. |
| 2 | **GP f32** — `MathNode32`, example, tests, docs | #293 | none (independent of 1) | Pure addition. |
| 3 | **LS foundation (behavior-preserving refactor first)** — extract `memetic.rs`; `rng::make_rng_stream`; `ChromosomeLocalSearch` + `LocalSearchContext` + adapters + `Ga::with_local_search_operator`; deadline; honour `hill_climbing` config + ProblemSolving; safe downcast HillClimbing incl. `Range<f32>`; fix docs line `mod.rs:61` | #294 | none (HC-f32 bit after phase 1 conceptually, not technically) | Land the pure extraction commit first and confirm `tests/engines/local_search.rs` + golden tests unchanged. `memetic::apply_local_search` should already return an `Outcome`-reduction struct internally. |
| 4 | **LS stats + observer** — `LocalSearchStats`, `GenerationStats.local_search`, literal fixes, `on_local_search`, composite/log/tracing/metrics | #295 | 3 (needs the single memetic step and context-free outcome reduction) | Touch both run loops only through `memetic.rs` + the two attach points. Run `cargo test --features observer-tracing,observer-metrics,serde`. |
| 5 | **Permutation LS operators** — neighbourhoods, PHC, SA, enum variants, `OperatorCompat` guard, TSP example, bench, docs/memetic.md | #296, #153 | 3 (context, RNG, adapter); 4 for stats-based assertions in tests | Needs most tests; research-light. |

Every phase must pass: `cargo test`, `cargo test --features serde`, `cargo clippy`, `cargo doc --no-deps` (zero warnings), and `cargo check --target wasm32-unknown-unknown` (new `Instant` use is gated; new rayon use uses the combined gate).

**Research flags for phases:** Phase 1 — MEDIUM risk: numeric behavior of CMA-ES/PSO with f32 quantization (empirical tolerance tuning). Phase 3 — decide error-propagation policy and constraint-penalty ordering (see pitfalls). Phases 2, 4, 5 — standard patterns in this codebase, no further research needed.

## Open questions for requirements

1. `best_delta` sign: confirm "positive = improvement for both Min and Max".
2. `local_search: Some(zeroed)` vs `None` on generations where `EveryNGenerations` skipped LS.
3. Strict error propagation only for custom operators (recommended) vs for all.
4. Accept the behavior fix that `LocalSearchConfiguration.hill_climbing` and `ProblemSolving::Maximization` are now honoured by the built-in HillClimbing in the engine.
5. Add `problem_solving` to `LocalSearchContext` (recommended, deviates from #294 text).

## Sources

- Source reading (HIGH): `src/operations/local_search.rs`, `src/engines/ga/mod.rs` (struct `:300-419`, memetic blocks `:1635`, `:2874`, stats `:1913-1933`, observer notify `:998`, seed `:1292`), `src/rng.rs`, `src/stats.rs`, `src/traits/{real_gene,operators,operator_compat}.rs`, `src/observe/observer/*`, `src/operations/{crossover,mutation}.rs`, `src/engines/gp/{node,primitives}.rs`, `src/engines/{cma,de,pso,scatter,eda}/engine.rs`
- GitHub issues #293, #294, #295, #296 (`gh issue view`)
- `.planning/PROJECT.md`, `CLAUDE.md` (constraints: additive-only, wasm gating, observability preservation)
