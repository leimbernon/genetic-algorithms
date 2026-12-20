# Phase 87: Pluggable Local Search Foundation - Research

**Researched:** 2026-12-11
**Domain:** Rust GA engine internals (memetic local-search step in `Ga<U>`), object-safe operator extension point, keyed deterministic RNG, constraint-penalty semantics
**Confidence:** HIGH for repo facts (every cited line was read this session); MEDIUM for design recommendations (marked in the Assumptions Log)

<user_constraints>
## User Constraints (from CONTEXT.md)

### Locked Decisions

The locked decisions in `.planning/ROADMAP.md` §"v3.1.0 Milestone Notes" (1, 2, 3, 5) and the Phase 87 notes still apply. The decisions below add to them; D-01 refines locked decision 1.

#### Fitness under constraints
- **D-01:** The fitness function handed to the operator returns **penalised** fitness: the engine wraps the raw, uncached fitness function and adds the constraint penalty on every call. This replaces the wording of locked decision 1 ("operator receives the uncached raw fitness function; engine re-applies penalties to the result"), which would compare raw candidates with an already penalised baseline. The result the operator stores is already penalised, so the engine must not penalise it a second time. Without constraint functions, the operator gets the plain uncached function. — **Reversibility:** costly — it is the published semantics of the `fitness_fn` argument; custom operators will be written against it.
- **D-02:** Fix the penalty sign for `ProblemSolving::Maximization`. Penalties are always added today, so violations raise the score of a maximised problem. Use one shared, direction-aware penalty helper for the initial population, the offspring blocks and the local-search wrapper. CHANGELOG "fixed" entry. — **Reversibility:** costly — results change for existing users who combine Maximization with a penalty strategy.
- **D-03:** Local search follows the penalty strategy only. `ConstraintHandling::FeasibilityRules` does not influence local search in this phase; state this in the docs. Fixing the rules themselves is deferred.

#### Custom operator contract
- **D-04:** If an operator returns `Ok` with a fitness worse than before the call, the engine **reverts** the individual to its snapshot (DNA and fitness). Local search never worsens an offspring. "Worse" follows `ProblemSolving`, measured on penalised fitness and before any Baldwinian restore. Operators may accept worse moves internally but should return their best. — **Reversibility:** costly — part of the documented trait contract; Phase 88 stats and Phase 89 operators build on it.
- **D-05:** Stale fitness is caught by a **debug-only check**: in debug builds the engine re-evaluates each result once with the same fitness function the operator received and fails a `debug_assert!` on mismatch. Release builds do not re-evaluate. Document that a non-deterministic fitness function will trip it. The check runs before a Baldwinian restore, because afterwards DNA and fitness differ on purpose.

#### HillClimbing type support
- **D-06:** On the engine path, `HillClimbing` supports `Range<f64>` **and `Range<f32>`** chromosomes, using a safe downcast instead of the current `unsafe` pointer cast. Compute and clamp in f64, then narrow (Phase 85 convention). `MultiRange` is not included. The legacy `LocalSearchOperator` impl stays byte-for-byte for direct callers (roadmap note).
- **D-07:** Misconfiguration is rejected at **`build()`** with a `ConfigurationError`: `HillClimbing` on an unsupported chromosome type (name the type in the message), and local search configured without a fitness function (batch-evaluator mode). Custom operators are not type-checked. Keep a run-time error as the fallback instead of the `.expect()`. Phase 89 adds a similar guard for permutation operators, so the check should be easy to extend. — **Reversibility:** costly — configurations that used to build and silently do nothing will now fail.

#### Custom operator example
- **D-08:** The runnable example solves **N-Queens** on a `UniqueChromosome` (permutation of columns) with a hand-written min-conflicts swap operator. Known optimum: 0 conflicts. It must not overlap with Phase 89's TSP example.
- **D-09:** The example runs a **plain GA and a memetic GA** with the same seed and generation count and prints both best results side by side.

### Claude's Discretion
- Test layout: follow #294 — operator and contract tests in `tests/operations/test_local_search.rs` (declared in `tests/test_operations.rs`), existing engine tests stay in `tests/engines/local_search.rs`, seeded determinism tests in their own test binary.
- `Probabilistic` strategy keeps `make_rng()` so seeded golden tests do not shift (roadmap recommendation).
- How non-finite results are treated under D-04 (recommended: treat them as worse and revert).
- Comparison tolerance for the D-05 check, and the example's board size, file name and population settings.

### Deferred Ideas (OUT OF SCOPE)
- Apply `FeasibilityRules` to offspring every generation. Today `process_constraints_population` runs only for the initial population, so the rules barely affect a run. Tracked in GitHub #297, together with the Adaptive penalty never adapting (same cause).
- `HillClimbing` on `MultiRange` chromosomes.

Also still binding from ROADMAP "v3.1.0 Milestone Notes" (locked 1, 2, 3, 5 as refined above): legacy `HillClimbing` honours `Maximization` and `LocalSearchConfiguration.hill_climbing` (CHANGELOG "fixed"); strict error propagation on ALL local-search paths with the affected individual restored first and the fitness-fn `.expect()` becoming `ConfigurationError` (CHANGELOG "changed"); `LocalSearchContext` carries `problem_solving`, is `#[non_exhaustive]` with `new(..)`, exposes `is_better` / `expired`.
</user_constraints>

<phase_requirements>
## Phase Requirements

| ID | Description | Research Support |
|----|-------------|------------------|
| LS-01 | Object-safe `ChromosomeLocalSearch<U>` + `Ga::with_local_search_operator(Arc<dyn ...>)`, works with existing application strategies | Trait/field/builder design in "Architecture Patterns" §1, §2; strategy block stays verbatim in `memetic.rs` |
| LS-02 | `LocalSearchContext` (`#[non_exhaustive]`, `new()`), per-call RNG, generation, deadline, `ProblemSolving`, `is_better`/`expired` | Pattern §1; FixedFitness ambiguity in Open Questions |
| LS-03 | Seeded runs with a stochastic custom operator identical regardless of thread count | `make_rng_stream` (verified collision-free grid), keyed on offspring index; **whole-run 4-thread equality is impossible (empirically verified), test at step level** — Pitfall 1 + Validation Architecture |
| LS-04 | Lamarckian keeps improved DNA; Baldwinian keeps operator's fitness, restores original DNA | Clone-and-merge pattern §3 removes the `original_dnas` save/restore |
| LS-05 | No new local-search calls after `max_duration_secs` deadline; `None` on wasm32 | Deadline pattern §4 (`try_from_secs_f64` + `checked_add`, cfg-gated) |
| LS-06 | `LocalSearch` enum keeps working via concrete adapters (no blanket impl) | Adapter pattern §5; `LegacyLocalSearch<T>` newtype |
| LS-07 | Local search compares/stores penalised fitness | D-01/D-02/D-03: penalised wrapper §6 + shared direction-aware helper; `age`/`penalty_coefficient` parity |
| LS-08 | Errors from any path stop the run with `GaError`; individual restored; `.expect()` -> `ConfigurationError` | Ordered collect + first-error-by-index §3; build() checks §7 (D-07) |
| LS-09 | `HillClimbing` honours Maximization and `hill_climbing` config | Safe-downcast HC §8; engine resolution picks `cfg.hill_climbing` |
| LS-10 | `local_search` field docs match the real type; runnable custom-operator example on `UniqueChromosome` | Docs list + N-Queens example guidance (D-08/D-09) |
</phase_requirements>

## Summary

Phase 87 is an in-repo engine refactor plus an additive public API; it needs no external libraries and no new dependencies (rand 0.9.5, rayon 1.12.0 already in `Cargo.lock`). Everything the planner needs lives in `src/engines/ga/mod.rs` (two duplicated memetic blocks, two duplicated offspring-penalty blocks, one population-penalty function, `build()`, the `Ga` struct), `src/operations/local_search.rs` (legacy enum/HillClimbing), `src/rng.rs`, `src/constraints.rs` and `src/validators/generic_validator.rs`. All line numbers in CONTEXT.md and the milestone research were re-verified against the current working tree and are still correct (table below).

Three findings reshape the plan relative to the milestone research. (1) **The roadmap's "golden tests confirm extraction changes nothing" is not a real guard for local search**: the four golden examples (`rastrigin`, `nsga2_zdt1`, `cma_es_rastrigin`, `pso_rastrigin`) never enable local search, and the existing `tests/engines/local_search.rs` assertions only check `is_finite()`/`>= 0`. A characterisation test pinned *before* the first `src/` edit is needed (the repo already has the exact pattern: `tests/test_f64_fingerprint.rs`). (2) **Whole-run seeded determinism at 4 threads cannot be asserted**: I ran the repo's own `Ga` seeded (`with_rng_seed(42)`) four times per configuration in this session; a 1-thread rayon pool gave bit-identical results with and without local search, a 4-thread pool gave four different results even *without* local search, because `generation::parent_crossover` calls the global-counter `make_rng()` inside `par_iter`. LS-03's "1 and 4 threads" must therefore be proven on the extracted `memetic::apply_local_search` step (unit test inside the crate with explicit seed, no global state), plus a 1-thread whole-run test in an isolated binary. (3) The `FitnessCache` wrapper replaces `self.fitness_fn` in `build()`, so a separate raw handle must be captured before that point (D-01), and D-01's wrapper must use the same `age` (not the loop index `i`) and `penalty_coefficient` as the offspring penalty block.

**Primary recommendation:** Land it in five ordered plans: (1) pre-edit characterisation test + verbatim extraction to `src/engines/ga/memetic.rs`; (2) `rng::make_rng_stream` + trait/context/adapters/`with_local_search_operator` + clone-and-merge engine step (deadline, ordered strict errors, D-04/D-05); (3) shared direction-aware penalty helper at the three sites + penalised LS wrapper (D-01..D-03); (4) safe-downcast `HillClimbing` for `Range<f64>`/`Range<f32>` honouring Maximization and `hill_climbing`, plus `build()` checks (D-06/D-07); (5) docs, CHANGELOG, N-Queens example, test wiring.

## Verification of milestone-research / CONTEXT claims against the working tree

| Claim | Status | Evidence |
|-------|--------|----------|
| Duplicated memetic block at `mod.rs:1635-1739` and `:2874-2978` | CONFIRMED | `//3a- Apply local search refinement...` at 1635 and 2874; closing braces at 1739 and 2978 [VERIFIED: src/engines/ga/mod.rs:1635-1739, 2874-2978] |
| Duplicated offspring penalty at `:1595-1633` and `:2834-2872` | CONFIRMED | `// Apply constraint penalty to offspring if configured` [VERIFIED: src/engines/ga/mod.rs:1595-1633, 2834-2872] |
| Population penalty in `apply_penalty_to_chromosomes` (`:2332`) | CONFIRMED | `fn apply_penalty_to_chromosomes(&mut self, violations: &[f64], generation: usize)` [VERIFIED: src/engines/ga/mod.rs:2332] |
| `build()` replaces `fitness_fn` with cached wrapper at `:871-879` | CONFIRMED | `self.fitness_fn = Some(wrapped);` [VERIFIED: src/engines/ga/mod.rs:871-879] |
| `with_local_search` at `:1234` is the builder pattern | CONFIRMED | `.get_or_insert_with(LocalSearchConfiguration::default).method = method;` [VERIFIED: src/engines/ga/mod.rs:1234-1240] |
| Wrong doc type at `mod.rs:61` | CONFIRMED | `//! \| `local_search` \| `Option<Arc<dyn LocalSearchOperator<U>>>` \| No \| `None` \| Memetic local search operator \|` [VERIFIED: src/engines/ga/mod.rs:61] |
| Legacy `.expect()` on the fitness function | CONFIRMED (two sites) | `.expect("Fitness function required when local search is configured")` [VERIFIED: src/engines/ga/mod.rs:1702, 2941] |
| Error swallowed today | CONFIRMED | `let _ = search_method.improve(individual, ff.as_ref());` [VERIFIED: src/engines/ga/mod.rs:1714, 2953] |
| `ls_config.hill_climbing` ignored; enum `HillClimbing` uses default | CONFIRMED | `HillClimbingConfig::default().improve(individual, fitness_fn)` inside `impl LocalSearchOperator for LocalSearch` [VERIFIED: src/operations/local_search.rs:42-45] |
| `rng.rs` is process-global, COUNTER-ordered | CONFIRMED | `static SEED: AtomicI64`, `static COUNTER: AtomicU64`, `COUNTER.fetch_add(1, ...)` [VERIFIED: src/rng.rs:33,37,94] |
| Penalty always added (D-02 bug) | CONFIRMED | `c.set_fitness(c.fitness() + coefficient * total_viol);` at 1604 / 2843 and `c.set_fitness(c.fitness() + coefficient * v);` at 2343 [VERIFIED: src/engines/ga/mod.rs] |
| Golden tests do not cover local search | NEW FINDING | `tests/golden/` holds `cma_es_rastrigin.txt nsga2_zdt1.txt pso_rastrigin.txt rastrigin.txt`; `grep local_search examples/` hits only `memetic_rastrigin.rs` and `scatter_search.rs` (scatter has its own unrelated `with_local_search(bool)`) |
| Milestone research "pass `current_seed()`" (PITFALLS Pitfall 1) | SUPERSEDED | ARCHITECTURE's approach is better: pass `self.configuration.rng_seed` (`pub(crate)` field) — no new global accessor needed [VERIFIED: src/configuration.rs `pub(crate) rng_seed: Option<u64>`] |
| ARCHITECTURE: `Duration::from_secs_f64` for deadline | CORRECT BY PITFALLS | Panics on NaN/negative/overflow; use `Duration::try_from_secs_f64` [CITED: doc.rust-lang.org/std/time/struct.Duration.html — "1.66.0"] |

## Architectural Responsibility Map

Single-process library crate; "tiers" are crate layers rather than client/server tiers.

| Capability | Primary Layer | Secondary Layer | Rationale |
|------------|---------------|-----------------|-----------|
| Operator contract (trait, context) | `traits` (trait) + `operations::local_search` (context, adapters) | `operations` re-exports | Matches where `LocalSearchOperator` and `LocalSearch` live today |
| Per-generation LS step (candidate flow, merge, reduce, deadline, errors) | `engines::ga::memetic` | `engines::ga::mod` call sites | Follows the `adaptive.rs`/`aos.rs`/`batch.rs`/`cache.rs` extraction pattern; removes the duplicate |
| Deterministic per-call RNG | `rng` | `engines::ga::memetic` | Pure function of (seed, generation, index); never touches `COUNTER` |
| Penalised fitness wrapper and sign fix | `constraints` (pure helper) | `engines::ga::mod` (three call sites + wrapper construction) | One helper shared by init, offspring and LS wrapper |
| Misconfiguration rejection | `validators::generic_validator` (+ `Ga::build()`) | — | Where `operator_compat_check::<U>` already runs |
| Operator storage | `Ga` struct field | — | `GaConfiguration` is `Clone + PartialEq + serde`; cannot hold `Arc<dyn ...>` |
| Documentation + example | `docs/`, module docs, `examples/` | `CHANGELOG.md`, `README.md` | LS-10 |

## Standard Stack

### Core
| Library | Version | Purpose | Why Standard |
|---------|---------|---------|--------------|
| rand | 0.9.5 (locked) | `SmallRng`, `SeedableRng::seed_from_u64`, `from_os_rng` | Already the crate's RNG; `LocalSearchContext.rng: &mut SmallRng` is the public type the issue specifies [VERIFIED: Cargo.lock `name = "rand" version = "0.9.5"`] |
| rayon | 1.12.0 (locked) | Ordered `into_par_iter().map().collect()` of per-candidate work | Existing parallel pattern; indexed collect preserves order [VERIFIED: Cargo.lock] |
| std only | MSRV 1.81 | `TypeId`, `Any`, `Instant::checked_add`, `Duration::try_from_secs_f64`, `AtomicUsize` | No new dependency (locked milestone constraint) |

### Supporting
None. **No new dependencies** (REQUIREMENTS "Out of Scope": `num-traits`, `web-time` rejected).

### Alternatives Considered
| Instead of | Could Use | Tradeoff |
|------------|-----------|----------|
| `rng::make_rng_stream(seed, gen, idx)` (pure) | `make_rng()` inside the rayon closure | Call-order dependent => not reproducible at >1 thread (Pitfall 1). Rejected |
| `Any` downcast + concrete gene mutation | `RealGene` bound | `impl ChromosomeLocalSearch<U> for HillClimbingConfig` must hold for *every* `U` (no specialization on stable), so a `U::Gene: RealGene` bound is impossible; downcast of the *individual* is the only safe route |
| Clone-and-merge per candidate | In-place mutate + snapshot/restore | Parallel path already clones; clones make revert/Err-restore free and delete the `original_dnas` Baldwinian bookkeeping |

**Installation:** none.

**Version verification:** `Cargo.lock` read this session (rand 0.9.5, rayon 1.12.0); `rustc 1.100.1`, `cargo 1.100.1`, `clippy 0.1.100` installed; project MSRV is 1.81 (`Cargo.toml` `rust-version = "1.81.0"`) so avoid `Option::is_none_or` and `slice::is_sorted` (1.82).

## Package Legitimacy Audit

No external packages are installed or added by this phase; the audit is not applicable. (`gsd_run query package-legitimacy` not run — nothing to check.)

**Packages removed due to [SLOP] verdict:** none
**Packages flagged as suspicious [SUS]:** none

## Architecture Patterns

### System Architecture Diagram

```
 Ga::build()
   |- operator_compat_check::<U>              (existing)
   |- NEW local_search_check::<U>(cfg, has_custom_op, has_fitness_fn)   [D-07]
   |        HillClimbing on U not in {Range<f64>, Range<f32>}  -> ConfigurationError(type_name::<U>())
   |        local_search configured && fitness_fn is None       -> ConfigurationError
   |- NEW self.raw_fitness_fn = self.fitness_fn.clone()   (BEFORE the cache wrap at :871-879)  [D-01]
   '- cache wrap (existing)

 run_with_callback / run_lexicase_with_callback  (two loops, identical LS block today)
   per generation i:
     parent_crossover -> surrogate -> batch -> repair
        -> offspring penalty (shared direction-aware helper)  [D-02]   <- also used by init penalty
        -> memetic::apply_local_search(&mut offspring_buf, ctx_params)  <- ONE call per loop
              |  should_apply?  (EveryNGenerations)                       (verbatim from today)
              |  candidates = AllOffspring | BestN (sort asc by idx) | Probabilistic (make_rng) | ...
              |  resolve op once: custom Arc  OR  enum -> cfg.hill_climbing / LocalSearch adapter
              |  ls_ff = penalised wrapper(raw_ff, constraint_fns, strategy, age, coeff, ps)  or raw_ff  [D-01]
              |  work: Vec<(idx, clone)>  --into_par_iter / iter-->  per-candidate run_one
              |        deadline passed? -> Skipped
              |        rng = make_rng_stream(rng_seed, generation, idx)
              |        op.improve(&mut clone, &ls_ff, &mut LocalSearchContext::new(..))
              |        Err(e)   -> Failed(idx, e)
              |        Ok(n)    -> debug_assert fitness == ls_ff(dna) [D-05]; worse/non-finite? -> Reverted [D-04]
              |  ordered Vec<Outcome> --sequential reduce--> first Err by idx => return Err
              |  merge: Lamarckian = offspring[idx] = clone; Baldwinian = offspring[idx].set_fitness(clone.fitness())
        -> population.add_chromosomes -> elitism -> survivor -> ... (unchanged; observer hooks untouched)
```

### Recommended Project Structure
```
src/
├── engines/ga/memetic.rs                 # NEW: apply_local_search + Outcome (pub(crate)); unit tests inline
├── engines/ga/mod.rs                     # +mod memetic; +Ga fields; +with_local_search_operator; build() checks; 2 call sites
├── operations/local_search.rs            # add `pub mod context; pub mod adapter;` (file-module + sibling dir is valid)
├── operations/local_search/context.rs    # NEW: LocalSearchContext
├── operations/local_search/adapter.rs    # NEW: impl for LocalSearch, HillClimbingConfig (ctx-aware), LegacyLocalSearch<T>
├── traits/operators.rs                   # NEW trait ChromosomeLocalSearch<U> next to LocalSearchOperator
├── traits.rs                             # extend `pub use operators::{...}` list
├── operations.rs                         # extend `pub use local_search::{...}` list (:35-38)
├── rng.rs                                # NEW pub fn make_rng_stream (+ private splitmix64)
├── constraints.rs                        # NEW pub(crate) direction-aware penalty helper; doc fixes
├── validators/generic_validator.rs       # NEW local_search_check::<U>
tests/
├── operations/test_local_search.rs       # NEW, declared in tests/test_operations.rs (inside `mod operations { ... }`)
├── test_local_search_determinism.rs      # NEW isolated binary (1 #[test] or a static Mutex)
├── test_local_search_baseline.rs         # NEW pre-edit characterisation (removed/re-pinned after plan 2)
└── engines/local_search.rs               # existing; add build()-error tests
examples/memetic_nqueens.rs               # NEW (name is discretion), + [[example]] entry
```

### Pattern 1: Trait and context (object safe, non-breaking)
**What:** `ChromosomeLocalSearch<U: LinearChromosome>: Send + Sync` with one non-generic method; `#[non_exhaustive] LocalSearchContext<'a>` with public fields and `new()`.
**When to use:** the only new public surface of the phase.
**Example (recommended design, derived from the issue text and locked decision 5):**
```rust
// src/traits/operators.rs  (ProblemSolving, GaError, LinearChromosome already imported at the top of that file)
pub trait ChromosomeLocalSearch<U: LinearChromosome>: Send + Sync {
    fn improve(
        &self,
        individual: &mut U,
        fitness_fn: &(dyn Fn(&[U::Gene]) -> f64 + Sync),
        ctx: &mut LocalSearchContext<'_>,
    ) -> Result<usize, GaError>;
}

// src/operations/local_search/context.rs
#[non_exhaustive]
pub struct LocalSearchContext<'a> {
    pub rng: &'a mut rand::rngs::SmallRng,
    pub generation: usize,
    pub deadline: Option<std::time::Instant>,   // type is fine on wasm32; only instantiation is gated
    pub problem_solving: ProblemSolving,
}
impl<'a> LocalSearchContext<'a> {
    pub fn new(rng: &'a mut SmallRng, generation: usize, deadline: Option<Instant>, problem_solving: ProblemSolving) -> Self { /* ... */ }
    /// Strictly better under `problem_solving`; NaN on either side -> false.
    pub fn is_better(&self, candidate: f64, current: f64) -> bool {
        match self.problem_solving {
            ProblemSolving::Minimization | ProblemSolving::FixedFitness => candidate < current,
            ProblemSolving::Maximization => candidate > current,
        }
    }
    /// `false` on wasm32 and when no deadline is set; never calls `Instant::now()` without a deadline.
    pub fn expired(&self) -> bool {
        #[cfg(not(target_arch = "wasm32"))]
        { self.deadline.is_some_and(|d| std::time::Instant::now() >= d) }  // is_some_and: 1.70, MSRV-safe
        #[cfg(target_arch = "wasm32")]
        { false }
    }
}
```
Verified legacy signature for contrast (it lacks `+ Sync` on the closure and is generic, hence not object-safe): `fn improve<U>(&self, individual: &mut U, fitness_fn: &dyn Fn(&[U::Gene]) -> f64) -> Result<usize, GaError> where U: LinearChromosome + Send + Sync + 'static + Clone;` [VERIFIED: src/traits/operators.rs:275-281]. A `&(dyn Fn + Sync)` coerces to the legacy `&dyn Fn`, so `LegacyLocalSearch` can forward directly.

### Pattern 2: Storage on `Ga`, precedence, builder
**What:** two new private fields on `Ga` — `local_search_operator: Option<Arc<dyn ChromosomeLocalSearch<U>>>` and `raw_fitness_fn: Option<Arc<FitnessFn<U::Gene>>>` — both added to the single `Ga { .. }` literal in `Default` (the only struct literal; `aos_mutation: None` at `src/engines/ga/mod.rs:462`).
`with_local_search_operator(mut self, op)` goes in the large `impl<U> Ga<U>` block that already holds `with_local_search` (line 773 block; `Ga` bounds there are a superset of `U: LinearChromosome`), and does:
```rust
self.configuration.local_search_configuration.get_or_insert_with(LocalSearchConfiguration::default);
self.local_search_operator = Some(op);
self
```
A user operator wins over `config.method`. `with_local_search_configuration(cfg)` replaces the config but does not touch the operator (document it).
**Checkpoint trap:** on resume both run loops do `self.configuration = ckpt.configuration;` and then restore only selection/crossover/mutation/survivor/problem_solving/max_generations/population_size [VERIFIED: src/engines/ga/mod.rs:1325-1336, 2569-2580]. `local_search_configuration` therefore comes from the checkpoint, so a builder-configured operator/enum is silently disabled when the checkpoint was saved by a non-LS run. Recommend preserving the builder's `local_search_configuration` the same way the other builder operators are preserved (Open Question 4).

### Pattern 3: Clone-and-merge per-candidate flow (the heart of `memetic.rs`)
**What:** operate on clones; merge only accepted results; reduce sequentially over the *ordered* result vector.
**Why:** (a) `Err` and D-04 revert become "do not merge" — no snapshot/restore bookkeeping; (b) parallel path already clones today; (c) deterministic first-error and (later, Phase 88) deterministic stats.
```rust
// Recommended skeleton (types simplified)
enum Outcome { Skipped, Reverted, Kept { improvements: usize } }          // Phase 88 will extend, not replace
let work = |(idx, mut ind): (usize, U)| -> Result<(usize, U, Outcome), (usize, GaError)> {
    if deadline_passed(deadline) { return Ok((idx, ind, Outcome::Skipped)); }   // Instant::now() only if Some(deadline), cfg-gated
    let before = ind.fitness();
    let mut rng = crate::rng::make_rng_stream(seed, generation as u64, idx as u64);
    let mut ctx = LocalSearchContext::new(&mut rng, generation, deadline, ps);
    let n = op.improve(&mut ind, ls_ff, &mut ctx).map_err(|e| (idx, e))?;
    #[cfg(debug_assertions)] debug_check_fitness(&ind, ls_ff);                  // D-05, BEFORE any Baldwinian handling
    let after = ind.fitness();
    if is_worse_or_nonfinite(after, before, ps) { return Ok((idx, /* original clone kept by caller */ ..., Outcome::Reverted)); }
    Ok((idx, ind, Outcome::Kept { improvements: n }))
};
#[cfg(all(not(target_arch = "wasm32"), feature = "parallel"))]
let results: Vec<_> = selected.into_par_iter().map(work).collect();            // indexed collect keeps order
#[cfg(any(target_arch = "wasm32", not(feature = "parallel")))]
let results: Vec<_> = selected.into_iter().map(work).collect();
```
Reduce: iterate `results` in order; the first `Err((idx, e))` (lowest candidate position — see BestN ordering below) is returned *before* any merge (so `offspring_buf` and therefore the run state are untouched: "individual restored"). Merge: Lamarckian `offspring_buf[idx] = ind`; Baldwinian `offspring_buf[idx].set_fitness(ind.fitness())` (DNA, `strategy_params`, `fitness_values` of the original stay — fixes Pitfall 8 without extra code).
**BestN ordering:** `select_nth_unstable_by` leaves `indices[..k]` in unspecified order [VERIFIED: src/engines/ga/mod.rs:1654-1675]. Sort the candidate list ascending by offspring index after selection (cheap, `k` small) so "first error by candidate index" is well defined; RNG streams are keyed on the offspring index so they do not move.

### Pattern 4: Deadline plumbing
```rust
// next to `let start_time = Instant::now();` (:1425 and :2669), cfg-gated
#[cfg(not(target_arch = "wasm32"))]
let ls_deadline: Option<Instant> = self.configuration.max_duration_secs.and_then(|s| {
    std::time::Duration::try_from_secs_f64(s).ok().and_then(|d| start_time.checked_add(d))
});
#[cfg(target_arch = "wasm32")]
let ls_deadline: Option<Instant> = None;
```
`try_from_secs_f64` returns `Err` for negative/NaN/overflow/inf, so "no limit" values give `None` [CITED: doc.rust-lang.org/std/time/struct.Duration.html, since 1.66.0]. The engine's own post-generation stop check (`start_time.elapsed().as_secs_f64() >= max_secs`, :2174/:3413) is unchanged. The existing `max_duration_secs` wasm32 warn at :1427 stays.

### Pattern 5: Adapters (concrete, never blanket)
* `impl<U: LinearChromosome> ChromosomeLocalSearch<U> for LocalSearch` — match variant; `HillClimbing => HillClimbingConfig::default().improve_ctx(..)`.
* `impl<U: LinearChromosome> ChromosomeLocalSearch<U> for HillClimbingConfig` — the new ctx-aware safe implementation (Pattern 8).
* `pub struct LegacyLocalSearch<T>(pub T)` with `impl<U, T: LocalSearchOperator + Send + Sync> ChromosomeLocalSearch<U> for LegacyLocalSearch<T> where U: LinearChromosome + Send + Sync + 'static + Clone` — forwards to `self.0.improve(individual, fitness_fn)` (no ctx use).
No overlap: three distinct concrete self types. Engine resolution once per run:
```rust
let op: Arc<dyn ChromosomeLocalSearch<U>> = match &self.local_search_operator {
    Some(op) => Arc::clone(op),
    None => match cfg.method {
        LocalSearch::HillClimbing => Arc::new(cfg.hill_climbing),   // honours the field ignored today (LS-09)
    },
};
```
Add `fn _assert_object_safe(_: &dyn ChromosomeLocalSearch<UniqueChromosome<i32>>) {}` and a `fn assert_send_sync<T: Send + Sync>()` call on `Arc<dyn ChromosomeLocalSearch<Range<f64>>>` as compile tests (Pitfall 20). `LocalSearch` has a single variant today [VERIFIED: src/operations/local_search.rs:34-39], so the `match` is exhaustive; Phase 89 adds variants and will extend it.

### Pattern 6: Penalised fitness wrapper (D-01) and shared sign helper (D-02)
Verified current penalty arithmetic being unified (all three sites add; offspring sites use `age`, population site uses `generation`):
```text
Static   : fitness + coefficient * total_viol           (apply_static_penalty is also pub + doctested)
Dynamic  : apply_dynamic_penalty(fitness, viol, age|generation, c, alpha, beta) = fitness + (c*gen)^alpha * viol^beta
Adaptive : fitness + coeff * viol, coeff = if self.penalty_coefficient == 0.0 { initial_coefficient } else { self.penalty_coefficient }   (offspring blocks)
```
[VERIFIED: src/engines/ga/mod.rs:1600-1631, 2335-2415; src/constraints.rs:117-144]. Recommended helper (keeps the two public `apply_*_penalty` fns and their doctests byte-identical; D-02 only changes the *combination* sign):
```rust
// constraints.rs
pub(crate) fn penalty_amount(strategy: &PenaltyStrategy, total_viol: f64, gen_or_age: usize, adaptive_coeff: f64) -> f64 { /* >= 0 */ }
pub(crate) fn combine_penalty(fitness: f64, amount: f64, ps: ProblemSolving) -> f64 {
    match ps { ProblemSolving::Maximization => fitness - amount, _ => fitness + amount }   // FixedFitness keeps '+' (unchanged)
}
```
Use at: initial/population (`apply_penalty_to_chromosomes`, keeps passing `generation`), both offspring blocks (keep passing `age`), and the LS wrapper.
Wrapper (built once per generation in `memetic.rs` from captured Copy values so the closure is `Fn + Sync`):
```rust
let ls_ff = move |dna: &[G]| -> f64 {
    let raw = raw_ff(dna);
    let viol: f64 = constraint_fns.iter().map(|f| f(dna)).sum();
    if viol > 0.0 { combine_penalty(raw, penalty_amount(&strategy, viol, age, coeff), ps) } else { raw }
};
```
When `constraint_fns` is `None` **or** `penalty_strategy == PenaltyStrategy::None`, pass `raw_ff` directly (the offspring block adds nothing in that case: `PenaltyStrategy::None => {}`), so the baseline and candidates stay consistent. `coeff` = the bootstrap expression above, captured at the call site with the same value the offspring block used that generation. Pass `age` (loop-local counter that restarts at 0 on checkpoint resume), **not** the absolute generation `i`, or Dynamic penalties diverge from the offspring block [VERIFIED: `age += 1` at src/engines/ga/mod.rs:1454; offspring block uses `age` at :1610]. `ConstraintHandling::FeasibilityRules` is ignored by LS (D-03): the offspring blocks never consult it either (only `process_constraints_population` does, at init).
Existing tests only use `Minimization` with penalties [VERIFIED: tests/test_constraints.rs `with_problem_solving(ProblemSolving::Minimization)` at lines 82, 129, 166, 214; examples/constrained_g1.rs:77], so D-02 breaks no current test; add Maximization tests.

### Pattern 7: `build()` checks (D-07) — extendable for Phase 89
```rust
// validators/generic_validator.rs  (U: 'static is guaranteed by ChromosomeT)
pub fn local_search_check<U>(cfg: &GaConfiguration, has_custom_operator: bool, has_fitness_fn: bool) -> Result<(), GaError>
where U: LinearChromosome + Send + Sync + 'static + Clone {
    let Some(ls) = cfg.local_search_configuration.as_ref() else { return Ok(()) };
    if !has_fitness_fn { return Err(GaError::ConfigurationError("Local search requires a fitness function (with_fitness_fn); it cannot be used with with_batch_evaluator only".into())); }
    if !has_custom_operator {
        match ls.method {
            LocalSearch::HillClimbing => {
                let t = std::any::TypeId::of::<U>();
                if t != TypeId::of::<Range<f64>>() && t != TypeId::of::<Range<f32>>() {
                    return Err(GaError::ConfigurationError(format!("LocalSearch::HillClimbing supports Range<f64> and Range<f32> chromosomes, got {}", std::any::type_name::<U>())));
                }
            }
        }
    }
    Ok(())
}
```
Call it in `build()` right after `operator_compat_check::<U>` (src/engines/ga/mod.rs:837) with `self.local_search_operator.is_some()`, `self.fitness_fn.is_some()`. Keep a run-time `GaError::ConfigurationError` where `.expect()` was (users who skip `build()` still reach `run()`). Phase 89 adds a `match` arm (permutation variants) / an `OperatorCompat::is_permutation_encoding()` check in the same function. Existing builder tests all set `with_fitness_fn` [VERIFIED: tests/engines/local_search.rs `make_ga()`], so D-07 breaks none of them.

### Pattern 8: Safe-downcast HillClimbing (D-06, LS-09)
`impl<U: LinearChromosome> ChromosomeLocalSearch<U> for HillClimbingConfig` cannot name `U::Gene = RangeGenotype<f64>`, so do not downcast the gene slice or the fitness closure. Downcast the **individual** to mutate one gene through its concrete type, then evaluate through the generic `individual.dna()` (same object, sequential borrows):
```rust
enum Kind { F64, F32 }
let kind = { let a: &dyn Any = &*individual; if a.is::<Range<f64>>() { Kind::F64 } else if a.is::<Range<f32>>() { Kind::F32 }
             else { return Err(GaError::LocalSearchError("HillClimbing local search requires Range<f64> or Range<f32>".into())) } };
for iter in 0..self.max_iterations {
    if iter % 8 == 0 && ctx.expired() { break; }      // return best so far, never Err on expiry
    let dim = individual.dna().len(); if dim == 0 { break; }
    let j = ctx.rng.random_range(0..dim);
    let delta = (ctx.rng.random::<f64>() * 2.0 - 1.0) * self.step_size;
    let undo = match kind {                           // mutate ONE gene via the concrete type; remember old value
        Kind::F64 => { let c = (individual as &mut dyn Any).downcast_mut::<Range<f64>>().ok_or_else(..)?; step_f64(&mut c.dna[j], delta) }
        Kind::F32 => { let c = (individual as &mut dyn Any).downcast_mut::<Range<f32>>().ok_or_else(..)?; step_f32(&mut c.dna[j], delta) }
    };
    let new_fitness = fitness_fn(individual.dna());
    if ctx.is_better(new_fitness, individual.fitness()) { individual.set_fitness(new_fitness); improvements += 1; } else { /* write `undo` back into gene j */ }
}
```
Gene shape [VERIFIED: src/types/genotypes/range.rs:44-48]: `pub struct Range<T> { pub id: i32, pub ranges: Arc<[(T, T)]>, pub value: T }`. Keep the legacy clamp rule (clamp to `ranges[0]` only if non-empty; no clamp if empty) so the f64 value path matches legacy; for f32 compute in f64, clamp to `ranges[0]` widened, then narrow through `crate::operations::narrowing::narrow_keep_finite(new_f64, previous, |x| x as f32)` which keeps the previous value on NaN/inf/overflow [VERIFIED: src/operations/narrowing.rs:33-49, `pub(crate) fn narrow_keep_finite<T: Copy + 'static>(new_f64: f64, previous: T, from_f64: impl FnOnce(f64) -> T) -> T`]. This also removes the legacy per-iteration double `dna().to_vec()` clone (legacy clones the whole DNA twice per iteration) — revert is a single-gene write. `Range<f32>`'s `RealGene` impl exists (Phase 85) but its multi-range envelope clamp differs from the legacy `ranges[0]` rule, so do not reuse `with_real_value` unless the planner prefers envelope semantics (call it out in the plan).
The legacy `impl LocalSearchOperator for HillClimbingConfig` (with its `unsafe` block, `make_rng()`, `new_fitness < current_fitness`) stays untouched for direct callers; the test `test_hill_climbing_unsupported_type` asserts `msg.contains("HillClimbing")` on that path [VERIFIED: tests/engines/local_search.rs]. Keep "HillClimbing" in the new error text too.

### Pattern 9: `rng::make_rng_stream`
```rust
pub fn make_rng_stream(seed: Option<u64>, generation: u64, index: u64) -> SmallRng {
    match seed {
        Some(s) => SmallRng::seed_from_u64(splitmix64(splitmix64(splitmix64(s) ^ generation) ^ index)),
        None => SmallRng::from_os_rng(),
    }
}
fn splitmix64(z: u64) -> u64 {   // standard constants; reference vector verified: mix(0) == 0xe220a8397b1dcdaf
    let mut z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}
```
Verified in this session with a scratch program: `splitmix64(0) = 0xe220a8397b1dcdaf` (the published SplitMix64 reference first output) and all 4,000,000 keys for (generation, index) in 2000x2000 are distinct, and `key(42,1,0) != key(42,0,1)` (sequential chaining is non-commutative, unlike additive derivation). Pass `self.configuration.rng_seed` (not a global read): immune to two seeded `Ga`s in one process, works across checkpoint resume because `generation` is the absolute `i`. It must never read or write `COUNTER`. Document: `SmallRng` is `Xoshiro256PlusPlus` on 64-bit and `Xoshiro128PlusPlus` on 32-bit targets and is explicitly "non-portable", so identical seeds give different streams on wasm32 vs native [VERIFIED: ~/.cargo/registry/src/*/rand-0.9.5/src/rngs/small.rs:13-16, 34-35].

### Anti-Patterns to Avoid
- **`make_rng()` inside the parallel closure** (call-order dependent) — use `make_rng_stream`.
- **Passing the cached `fitness_fn` to operators** — serialises on the cache mutex and `hash_dna` allocates a `String` per gene (`format!("{:?}")`) in a hot loop (Pitfall 6); keep and use `raw_fitness_fn`.
- **Penalising the operator's result a second time** (D-01 makes the argument already penalised).
- **Using the loop index `i` instead of `age` in the LS penalty wrapper.**
- **Blanket `impl<T: LocalSearchOperator> ChromosomeLocalSearch<U> for T`** (coherence hazard).
- **Editing only one of the two run loops.** After extraction each loop has one call site; the penalty blocks still exist twice until replaced by the shared helper — edit all three penalty sites.
- **Calling `Instant::now()` unconditionally** (wasm32 panics) — only inside the cfg-gated deadline check, and only when a deadline exists.

## Don't Hand-Roll

| Problem | Don't Build | Use Instead | Why |
|---------|-------------|-------------|-----|
| Keyed seed mixing | `seed + gen + idx` | the three-step splitmix64 chain above | Additive derivation collides ((1,0) vs (0,1)); the chain is verified collision-free on a 4M grid |
| Non-finite f32 narrowing in HillClimbing | custom `is_finite` branch | `operations::narrowing::narrow_keep_finite` | Phase 85 helper already encodes the keep-previous convention |
| Ordered parallel reduce | atomics / `Mutex<Vec>` | `into_par_iter().map().collect::<Vec<_>>()` then a sequential fold | Indexed collect preserves order; deterministic first-error and (Phase 88) stats |
| Deadline arithmetic | `Duration::from_secs_f64` / `start + d` | `try_from_secs_f64` + `Instant::checked_add` | Panics on NaN/negative/overflow |
| Type guard for HillClimbing | `Any` on the instance at run time only | `TypeId::of::<U>()` at `build()` + a safe `downcast_mut` fallback at run time | D-07: fail early, never `unsafe` |
| Restore bookkeeping | `original_dnas` snapshots | operate on clones, merge accepted results | Removes the Baldwinian double-restore bug class entirely |

**Key insight:** every hard problem in this phase (reproducibility, error restoration, Baldwinian restore, deterministic first error) is solved by the same structural choice — pure keyed RNG plus clone-and-merge over an ordered result vector — not by adding mechanisms.

## Common Pitfalls

### Pitfall 1: Asserting whole-run determinism at 4 threads (cannot pass)
**What goes wrong:** LS-03/success criterion 2 literally says "identical results at 1 and 4 threads"; a whole-`Ga` test at 4 threads fails even with no local search.
**Why:** `generation::parent_crossover` builds `let mut rng = crate::rng::make_rng();` inside `process_pair`, run under `parents.par_iter()` [VERIFIED: src/engines/ga/generation.rs:123-124, 381-382]; COUNTER order races.
**Evidence (this session, scratch crate against the working tree, `with_rng_seed(42)`, pop 30, 10 gens, 4 runs each):** 1 thread, LS off -> 4 identical; 1 thread, LS on -> 4 identical; 4 threads, LS off -> 4 different; 4 threads, LS on -> 4 different.
**How to avoid:** prove "regardless of thread count" on the extracted step: an in-crate unit test calls `memetic::apply_local_search` on a hand-built offspring `Vec` with an explicit seed inside `rayon::ThreadPoolBuilder::new().num_threads(n).build()?.install(..)` for n in {1,4} and asserts bit-identical outputs (no global RNG involved, so no flakiness and no separate binary needed); plus `make_rng_stream` pure-function tests; plus a whole-run test **inside a 1-thread pool** in the isolated binary. Gate every `rayon::` reference with `#[cfg(feature = "parallel")]` (the CI matrix includes `--no-default-features`).
**Warning signs:** a test that passes locally on 1 CPU and flakes in CI.

### Pitfall 2: Global-seed races between tests
`set_seed` mutates process-wide statics and `Ga::run` calls `set_seed(self.configuration.rng_seed)` itself [VERIFIED: src/engines/ga/mod.rs:1292]. Any whole-run seeded test shares that state with every other test in its binary. Put whole-run seeded tests in their own top-level binary (`tests/test_local_search_determinism.rs`) with a single `#[test]` or a `static LOCK: Mutex<()>`. Do **not** mark it `#[ignore]` (the repo's existing determinism test is ignored and never runs in CI). Precedent: `tests/test_f64_fingerprint.rs` (single `#[test]` by design).

### Pitfall 3: "Golden tests prove the extraction" is false for LS
The golden examples never enable local search; `tests/engines/local_search.rs` only asserts finiteness. Add a characterisation test **before the first `src/` edit** (pattern: `tests/test_f64_fingerprint.rs` — capture mode env var, pinned `to_bits`, platform pin). Run each of {AllOffspring, BestN, Probabilistic{1.0}, EveryNGenerations{2}} x {Lamarckian, Baldwinian} seeded inside a 1-thread pool (verified deterministic today) and pin `best_chromosome.fitness().to_bits()` plus a population checksum. It must pass unchanged after the verbatim extraction. It is *expected* to change in plan 2 (HillClimbing RNG source moves to `ctx.rng`, locked decision 2) and plan 3/4 (Max fix): re-capture there with the reason recorded in the commit, or retire it once the new keyed-stream tests exist. Platform-pin it like the fingerprint test (sphere uses only `*`/`+`, so it is likely portable, but `Xoshiro` width differs on 32-bit).

### Pitfall 4: Stale `fitness_fn` handle after `build()` wraps the cache
`build()` does `self.fitness_fn.take()` and stores the cached wrapper [VERIFIED: src/engines/ga/mod.rs:871-879], so the raw function is gone by `run()`. Capture `self.raw_fitness_fn = self.fitness_fn.clone()` immediately before that block (cheap `Arc` clone, unconditional is fine). At run time resolve `raw_fitness_fn.or(fitness_fn)` so a `Ga` that skipped `build()` still works (no cache applied either).

### Pitfall 5: Penalty parity (`age`, coefficient, strategy `None`)
See Pattern 6. Also remember `Dynamic` with `alpha > 0` gives a zero penalty at generation 0 for the initial population (`(c*0)^alpha = 0`) — existing behaviour, not a D-02 concern. Adaptive never adapts (deferred #297): the LS wrapper must simply replay the offspring block's coefficient expression.

### Pitfall 6: FixedFitness has no single direction in this codebase
`population.rs` treats `FixedFitness` as "higher is better" (`Maximization | FixedFitness => fit > best_fit`), survivors treat it as distance-to-target, the LS `BestN` sort and `mass_*` treat it as minimisation [VERIFIED: src/population.rs:165,224; src/operations/survivor/fitness.rs:44-97; src/engines/ga/mod.rs:1663-1664]. Recommended for LS: `FixedFitness` behaves as minimisation in `is_better`, in the D-04 revert test, and in the penalty sign (unchanged `+`), matching the BestN block it lives next to. Document it; see Open Question 1.

### Pitfall 7: Debug-check false positives (D-05)
The check re-evaluates `ls_ff(ind.dna())` and compares to `ind.fitness()`. Use a relative tolerance (e.g. `1e-9 * max(1.0, |a|, |b|)`; treat equal non-finites as equal); run it only after `Ok`, before the D-04 revert decision and before any Baldwinian merge. It trips on non-deterministic fitness functions by design (document). Verify during implementation that unchanged offspring (operator returns `Ok(0)`) satisfy it in both `run` and `run_lexicase` loops (their baseline fitness comes from `calculate_fitness`, then the same penalty), otherwise a no-op operator would fail the assert.

### Pitfall 8: Operator touches the individual then returns `Err`
With clone-and-merge the engine's `offspring_buf` entry is never mutated, so "restored before returning" holds structurally; test it by an operator that scrambles DNA, sets a bogus fitness and returns `Err`, then assert the run returns `Err(GaError::..)` and `ga.population` still satisfies `fitness == fitness_fn(dna)` for every chromosome. Return the operator's own `GaError` unchanged (it is `Clone + PartialEq`).

### Pitfall 9: Test files that are never compiled
`tests/operations/test_local_search.rs` runs only if declared inside the `mod operations { ... }` block of `tests/test_operations.rs` (declarations are alphabetical, `test_f32_coverage` then `test_mutation`) [VERIFIED: tests/test_operations.rs]. Confirm with `cargo test --test test_operations -- --list | grep local_search`. `tests/test_local_search_determinism.rs` and `tests/test_local_search_baseline.rs` are auto-discovered (no `autotests = false` in `Cargo.toml`).

### Pitfall 10: Feature-matrix and wasm regressions
CI runs `--no-default-features` (no rayon, no `log`), `--features serde`, `--all-features`, and `cargo check --target wasm32-unknown-unknown --lib` [VERIFIED: .github/workflows/feature-matrix.yml]. Use the canonical combined gate for every `par_iter`/`into_par_iter`; gate rayon-using tests; do not call `.now()`/`.elapsed()` ungated; MSRV 1.81 (no `is_none_or`, `is_sorted`).

### Pitfall 11: Checkpoint resume silently drops the builder's LS config
Pattern 2. Either fix in both loops (preserve builder `local_search_configuration` across `self.configuration = ckpt.configuration`) or document; add a `#[cfg(feature = "serde")]` test.

### Pitfall 12: `Probabilistic` consumes one `make_rng()` per generation
Keep it exactly as today (roadmap recommendation, CONTEXT discretion) so seeded golden/other streams do not shift; it is the one remaining COUNTER consumer in the LS path and it runs sequentially before the parallel section, so it stays deterministic.

## Code Examples

### Isolated determinism test (whole run, 1-thread pool)
```rust
// tests/test_local_search_determinism.rs  — single #[test]; every rayon item behind #[cfg(feature = "parallel")]
#[test]
fn seeded_runs_with_stochastic_operator_are_identical_in_one_thread_pool() {
    let run = || {
        #[cfg(feature = "parallel")]
        { rayon::ThreadPoolBuilder::new().num_threads(1).build().unwrap().install(build_and_run) }
        #[cfg(not(feature = "parallel"))]
        { build_and_run() }
    };
    let (a, b) = (run(), run());
    assert_eq!(a.to_bits(), b.to_bits());
}
```
(`build_and_run` builds a `Ga<Range<f64>>` with `.with_rng_seed(42)`, an `Arc<dyn ChromosomeLocalSearch<_>>` whose `improve` draws from `ctx.rng`, and returns `best_chromosome.fitness()`.) Source of the pattern: scratch probe run this session (see Pitfall 1 evidence).

### Step-level thread-count test (in-crate, no global state)
```rust
// src/engines/ga/memetic.rs  #[cfg(test)] mod tests   (rayon parts behind #[cfg(all(not(target_arch = "wasm32"), feature = "parallel"))])
let outputs: Vec<Vec<u64>> = [1usize, 4].iter().map(|&n| {
    let pool = rayon::ThreadPoolBuilder::new().num_threads(n).build().unwrap();
    pool.install(|| { let mut off = fixture_offspring(); apply_local_search(&mut off, /* seed */ Some(7), /* gen */ 3, ..).unwrap(); fitness_bits(&off) })
}).collect();
assert_eq!(outputs[0], outputs[1]);
```

### Compile-time contract tests (Pitfall 20 of milestone research)
```rust
fn _assert_object_safe(_: &dyn ChromosomeLocalSearch<UniqueChromosome<i32>>) {}
fn _assert_send_sync<T: Send + Sync>() {}
fn _arc_dyn_is_send_sync() { _assert_send_sync::<Arc<dyn ChromosomeLocalSearch<Range<f64>>>>(); }
```

### N-Queens example guidance (D-08, D-09)
`UniqueChromosome<i32>` with alphabet `0..N`, gene index = row, `gene.value` = column (permutation => no row/column clashes; fitness = number of diagonal-attacking pairs, minimise, optimum 0). Use `unique_random_initialization(&alphabet)` (as in `examples/job_scheduling.rs`), `Crossover::Order`/`Pmx`, `Mutation::Swap`/`Insertion`/`Inversion` — the only operators `UniqueChromosome` accepts [VERIFIED: src/types/chromosomes/unique.rs:75-88: crossovers `Pmx, Order, EdgeRecombination, Clone, Rejuvenate`; mutations `Insertion, Swap, Inversion`]. The operator is a min-conflicts swap: pick the most-conflicted queen (ties via `ctx.rng`), try swapping it with each other row, keep the best improving swap, loop up to a cap, poll `ctx.expired()`, `set_fitness` with the value returned by `fitness_fn` (already penalised/raw as provided). Print plain-vs-memetic best side by side from the same `with_rng_seed` and `with_max_generations`. For reproducibility follow `examples/rastrigin.rs`: when `--seed` is passed pin rayon to 1 thread via `build_global()` under the combined cfg gate [VERIFIED: examples/rastrigin.rs:51-62]. Do not assert memetic < plain inside the example (stochastic); print only. Add an `[[example]]` entry in `Cargo.toml` (existing entries use `required-features = ["logging"]` when they use `LogObserver`), a row in `README.md` examples table and `docs/examples.md`, and a compile+run smoke test in `tests/engines/test_examples.rs` (existing `cargo_build_example`/`cargo_run_example` helpers). The existing `nqueens_range` example is `Range`-based and does not overlap.

## State of the Art

| Old Approach | Current Approach | When Changed | Impact |
|--------------|------------------|--------------|--------|
| Legacy `LocalSearchOperator::improve<U>` generic, not object-safe, errors swallowed, minimisation-only HC with `unsafe` cast | Object-safe `ChromosomeLocalSearch<U>` with ctx RNG/deadline/direction, strict errors, safe downcast | This phase | Legacy trait and its `impl` remain for direct callers |
| Penalties always added | Direction-aware (`-` for Maximization) | This phase (D-02) | CHANGELOG "fixed"; behaviour change for Maximization + penalty users |
| `memetic` code duplicated in two run loops | `memetic::apply_local_search` | This phase | Phase 88 hooks/stats attach in one place |

**Deprecated/outdated:** `docs/memetic.md` documents a `search()` method, `max_steps`, `bounds` that do not exist [VERIFIED: docs/memetic.md:25-33 vs src/operations/local_search.rs `HillClimbingConfig { step_size, max_iterations }`] and says local search is sequential (it is parallel on native with `parallel`). Phase 89 rewrites it; Phase 87 should add a "Custom local search operators" section, fix the false `search()`/`max_steps`/`bounds`/sequential statements it directly contradicts, and fix `README.md:27` ("via `LocalSearchOperator`").

## Assumptions Log

| # | Claim | Section | Risk if Wrong |
|---|-------|---------|---------------|
| A1 | `FixedFitness` behaves as minimisation in `LocalSearchContext::is_better`, the D-04 revert test and the penalty sign | Pitfall 6 / Pattern 1 | A FixedFitness user would see LS pull away from the target; needs user confirmation (codebase is itself inconsistent) |
| A2 | Non-finite (NaN/inf) results from `Ok` operators are treated as worse and reverted (CONTEXT's own recommendation) | Pattern 3 | An operator legitimately returning `-inf` for minimisation would be reverted |
| A3 | D-05 tolerance `1e-9 * max(1, |a|, |b|)` | Pitfall 7 | Too tight trips on benign float re-association; too loose misses staleness (CONTEXT leaves it to discretion) |
| A4 | `Instant::checked_add` is MSRV-1.81-safe (stable long before 1.81) | Pattern 4 | Compile failure on MSRV; trivially checked in CI with the MSRV job if one exists |
| A5 | Preserving the builder's `local_search_configuration` across checkpoint resume is acceptable behaviour change | Pitfall 11 | Resume semantics change slightly (builder wins, consistent with D-04 hybrid rule) |
| A6 | Negative/NaN/infinite `max_duration_secs` => no LS deadline (the engine's own stop check is unchanged) | Pattern 4 | A negative value arguably means "already expired" |
| A7 | Sorting BestN candidates ascending by offspring index does not alter results beyond ordering (RNG is keyed on index) | Pattern 3 | None expected; extraction commit must keep the unsorted order verbatim, sort is added in the behaviour commit |
| A8 | Example board size / population (e.g. N 12-16, pop 60-100, 200-500 gens) will show a visible memetic advantage | Code Examples | Tune when the example is run; needs implementer runs, cannot be verified before the operator exists |
| A9 | Whole-run 1-thread-pool determinism holds for operators using only `ctx.rng` | Pitfall 1 | Verified for HillClimbing-today and for no-LS; not yet for a custom keyed-RNG operator (should hold; assert it) |
| A10 | `Ga` unit-level lexicase loop baseline fitness equals `ls_ff(dna)` for unchanged offspring | Pitfall 7 | `debug_assert` false positive in `run_lexicase`; test a no-op operator in both loops |

## Open Questions (RESOLVED)

1. **FixedFitness direction in local search**
   - What we know: the codebase is inconsistent (above). `LocalSearchContext` has no `fitness_target`, so it cannot compute distance.
   - What's unclear: whether anyone combines `FixedFitness` with local search.
   - Recommendation: minimisation semantics + docs note (A1); `#[non_exhaustive]` lets a later release add `fitness_target`.
   - **RESOLVED:** minimisation semantics, documented. Planner assumption, not confirmed by the user.

2. **How much of the Phase 88 `Outcome` to build now**
   - What we know: ARCHITECTURE wants `apply_local_search` to already return an outcome reduction; Phase 88 adds `LocalSearchStats`.
   - What's unclear: unused fields trigger `dead_code` warnings (CI clippy runs `--all-targets --all-features`).
   - Recommendation: build `Outcome { Skipped | Reverted | Kept{improvements} }` and a private reduction that Phase 88 extends; only include fields that something in Phase 87 reads (error/merge decisions, tests).
   - **RESOLVED:** only what Phase 87 reads is built; Phase 88 extends it.

3. **Debug-check scope under `run_lexicase`** — see A10; verify with a no-op-operator test in both loops. **RESOLVED:** results with unchanged DNA and fitness are exempt from the check (87-04). Planner assumption.

4. **Checkpoint override of `local_search_configuration`** — fix in this phase (two 1-line restores, one per loop, plus a serde test) or document and defer? Recommend fix: it is the only way `with_local_search_operator` + `with_checkpoint` can work. **RESOLVED:** fixed in 87-04; the builder's configuration wins if set. Planner assumption.

5. **Should `PenaltyStrategy` docs and `docs/constraints.md` state the new sign table?** — Yes (D-02 CHANGELOG "fixed"); fix `src/constraints.rs` lines 27-30 ("added to the raw fitness") and 43/49 formulas wording to "added for minimisation, subtracted for maximisation"; keep the public `apply_static_penalty`/`apply_dynamic_penalty` doc formulas (they are the magnitude helpers). **RESOLVED:** yes, done in this phase.

## Environment Availability

| Dependency | Required By | Available | Version | Fallback |
|------------|------------|-----------|---------|----------|
| rustc / cargo | build, tests | yes | 1.100.1 | — |
| clippy | phase gate | yes | 0.1.100 | — |
| wasm32 target | `cargo check --target wasm32-unknown-unknown` | yes | `wasm32-unknown-unknown` installed | — |
| cargo-semver-checks | milestone-close semver check (not a phase-87 gate) | no | — | run at milestone close; skip here |
| GitHub CLI (`gh`) | read #294; post-plan issue sync (user's global CLAUDE.md) | yes | keyring creds; must use `GITHUB_TOKEN= gh ...` | — |
| MSRV 1.81 toolchain | MSRV compliance | not installed locally | — | rely on avoiding 1.82+ APIs; CI |

**Missing dependencies with no fallback:** none.
**Missing dependencies with fallback:** `cargo-semver-checks` (defer to milestone close).

## Validation Architecture

Nyquist validation is enabled (`.planning/config.json` is absent in this repo; treated as enabled per instructions).

### Test Framework
| Property | Value |
|----------|-------|
| Framework | Rust built-in `cargo test` (libtest) + doctests; divan benches not needed here |
| Config file | `Cargo.toml` (`[profile.test] opt-level = 1`); no extra config |
| Quick run command | `cargo test --lib memetic && cargo test --test test_operations local_search && cargo test --test test_engines local_search` |
| Full suite command | `cargo test && cargo test --features serde && cargo test --no-default-features && cargo clippy --all-targets --all-features && cargo doc --no-deps && cargo check --target wasm32-unknown-unknown --lib && cargo test --test golden_tests` |

### Phase Requirements -> Test Map
| Req ID | Behavior | Test Type | Automated Command | File Exists? |
|--------|----------|-----------|-------------------|-------------|
| LS-01 | Custom op registered via `with_local_search_operator` runs under all 4 strategies; op beats enum; `get_or_insert_with` makes `Ga` apply it without `with_local_search`; object-safe + `Send + Sync` compile tests | integration + compile | `cargo test --test test_operations test_local_search` | Wave 0 (new file + `mod` line) |
| LS-02 | `LocalSearchContext::new/is_better/expired` semantics (Min/Max/Fixed, NaN, no deadline, past deadline) | unit | `cargo test --test test_operations test_local_search_context` | Wave 0 |
| LS-03 | `make_rng_stream` pure (same args same stream; differs across gen/idx/seed; no COUNTER use); step-level 1 vs 4 threads identical; whole run in 1-thread pool identical | unit + isolated integration | `cargo test --lib memetic` ; `cargo test --test test_local_search_determinism` ; `cargo test --test test_rng make_rng_stream` | Wave 0 (rng tests can live in `tests/test_rng.rs`, which already exists) |
| LS-04 | Lamarckian keeps DNA+fitness; Baldwinian: fitness = operator's, DNA = original, `strategy_params`/other state untouched; Baldwinian also correct on `Err`/revert | integration | `cargo test --test test_operations test_local_search_modes` | Wave 0 |
| LS-05 | slow operator (sleep) + `with_max_duration_secs`: calls << candidate count; `ctx.deadline` is `None` on wasm (cfg test/compile) | integration + wasm check | `cargo test --test test_operations test_local_search_deadline` ; `cargo check --target wasm32-unknown-unknown --lib` | Wave 0 |
| LS-06 | existing enum configs unchanged API; `LegacyLocalSearch<T>` forwards; no blanket impl (compile) | integration | `cargo test --test test_engines local_search` (existing 6 tests keep passing) | exists + extend |
| LS-07 | penalised fn handed to operator = raw +/- penalty in both directions, for Static/Dynamic(age)/Adaptive; infeasible stays worse than feasible after LS; no double penalty; `FeasibilityRules` ignored | integration | `cargo test --test test_operations test_local_search_penalty` ; `cargo test --test test_constraints` | Wave 0 (+ add Maximization cases to `tests/test_constraints.rs`) |
| LS-08 | operator `Err` and built-in `Err` stop the run with `GaError`, population consistent afterwards; first error by lowest index; batch-evaluator-only + LS -> `ConfigurationError` at `build()`; HillClimbing on `Binary` -> `ConfigurationError` naming the type; run-time fallback error without `build()` | integration | `cargo test --test test_engines local_search` | exists + extend |
| LS-09 | HC improves under Maximization; honours `hill_climbing` (e.g. `max_iterations: 0` run == no-LS run bit-for-bit in a 1-thread pool with AllOffspring); `Range<f32>` bounds/finite; D-04 revert of a worsening operator | integration | `cargo test --test test_operations test_local_search_hill_climbing` | Wave 0 |
| LS-10 | `cargo doc --no-deps` zero warnings; module-doc table row fixed; example builds and runs | doc + smoke | `cargo doc --no-deps` ; `cargo test --test test_engines memetic_nqueens` | Wave 0 (example + smoke test) |

### Sampling Rate
- **Per task commit:** the quick run command (plus `cargo clippy` on touched code).
- **Per wave merge:** full suite command (excluding `--no-default-features` until wave 2+ introduce rayon-gated tests; then include).
- **Phase gate:** full suite green, `cargo test --test golden_tests`, `cargo test --features serde`, wasm check, zero rustdoc warnings, before `/gsd-verify-work`.

### Wave 0 Gaps
- [ ] `tests/test_local_search_baseline.rs` — pre-edit characterisation (capture mode like `tests/test_f64_fingerprint.rs`), 1-thread pool, 4 strategies x 2 modes; must be written and captured before any `src/` edit
- [ ] `tests/operations/test_local_search.rs` + `mod test_local_search;` inside `mod operations { }` of `tests/test_operations.rs` — covers LS-01/02/04/05/06/07/09
- [ ] `tests/test_local_search_determinism.rs` — isolated binary (LS-03)
- [ ] `src/engines/ga/memetic.rs` `#[cfg(test)]` unit tests (step-level 1 vs 4 threads, revert, skip, first-error ordering)
- [ ] `tests/test_rng.rs` additions for `make_rng_stream` (file exists)
- [ ] `tests/test_constraints.rs` Maximization + penalty cases (file exists)
- [ ] `tests/engines/local_search.rs` build()-error cases; `tests/engines/test_examples.rs` smoke for the new example
- Framework install: none.

## Security Domain

`security_enforcement` is not disabled (no `.planning/config.json`), so included. This is an offline library: no authentication, sessions, network or persistence surface beyond existing serde checkpoints.

### Applicable ASVS Categories

| ASVS Category | Applies | Standard Control |
|---------------|---------|-----------------|
| V2 Authentication | no | — |
| V3 Session Management | no | — |
| V4 Access Control | no | — |
| V5 Input Validation | yes | Config validated at `build()` (D-07) returning `GaError::ConfigurationError`; numeric config via `try_from_secs_f64`; operator results validated (non-finite, worse) before merge |
| V6 Cryptography | no | SmallRng is explicitly non-cryptographic; document, never use for security |
| V14/memory safety (Rust-specific) | yes | Removes the `unsafe` pointer cast from the engine path (safe `downcast_mut`); legacy `unsafe` remains only in the untouched legacy impl |

### Known Threat Patterns for this stack

| Pattern | STRIDE | Standard Mitigation |
|---------|--------|---------------------|
| Panicking or non-terminating user operator stalls/aborts a run | Denial of service | Deadline skips new calls; document that operators must poll `ctx.expired()`; panics propagate through rayon (document, do not catch) |
| Malicious/corrupted checkpoint injecting config | Tampering | Out of scope (existing checkpoint trust note in docs); do not widen it |
| Operator returns corrupt state (DNA length change, NaN fitness) | Tampering | D-04 revert on non-finite/worse; D-05 debug check; do not trust `Ok(n)` counts |
| Stack/recursion or unbounded loops in built-in HC | DoS | `max_iterations` bound and `ctx.expired()` poll |

## Project Constraints (from CLAUDE.md)

Extracted from `./CLAUDE.md` and the user's global `~/.claude/CLAUDE.md`; the planner must verify compliance:
- **Branching:** work on `milestone/v3.1.0` (current branch); `feat/294` cut from it; PRs target the milestone branch, never `main`. `Cargo.toml` already shows `version = "3.1.0"` (uncommitted in the working tree; the milestone-branch version bump must be the first commit — Phase 85 owns it).
- **GitHub auth:** use `GITHUB_TOKEN= gh ...`.
- **No breaking changes:** additive only; new trait/struct/fn/builder method; `LocalSearchContext` `#[non_exhaustive]`; behaviour changes (D-02, HillClimbing fix, error propagation) get CHANGELOG entries; D-07 and D-02 are accepted, documented behaviour changes.
- **WASM (mandatory):** no ungated `Instant::now()/.elapsed()`; combined `all(not(target_arch = "wasm32"), feature = "parallel")` gate for rayon, duplicating only the iterator expression; run `cargo check --target wasm32-unknown-unknown`.
- **Observability:** never remove/bypass observer notification points (none exist inside the LS block; extraction must not move any `self.notify` call); Phase 88 inserts `on_local_search`.
- **Code style:** enum + factory for operators (the new trait is the sanctioned exception per locked decisions); `info!(target="ga_events", ...)`/`log_warn!` macros with `target`; operator implementations in their own files under `src/operations/<type>/`; builder methods via traits where applicable; errors as `GaError` variants; tests in-file `#[cfg(test)]` or `tests/`.
- **Performance:** pre-allocate with `with_capacity`; prefer in-place `dna_mut()`/single-gene writes over `dna().to_vec()`; `select_nth_unstable_by` for top-k (already used).
- **Testing gate:** `cargo test`, `cargo test --features serde`, `cargo clippy`, zero rustdoc warnings (+ golden, wasm check, MSRV-1.81 API discipline per roadmap).
- **Tool discipline:** do not re-read files already read.
- **Global CLAUDE.md:** after `/gsd-plan-phase`, sync GitHub issue #294 via `~/.config/opencode/skills/gsd-github/scripts/update-issue.sh` (non-blocking); after verify-work passes, close with `close-issue.sh <n> "Phase 87 verified."` (find the number via `gh issue list --search "Phase 87:" --json number --jq '.[0].number'`; #294 per roadmap).

## Sources

### Primary (HIGH confidence — read this session)
- `src/engines/ga/mod.rs` (struct 300-419; `Default` 431-465; `build()` 816-952; `with_local_search` 1234-1240; `run_with_callback` 1265-2217 incl. LS block 1635-1739; penalty blocks 1595-1633; `process_constraints_population`/penalties 2241-2418; lexicase loop 2523-; duplicates 2834-2978)
- `src/operations/local_search.rs` (full), `src/operations.rs:25-38`, `src/traits/operators.rs:225-282`, `src/traits.rs:40-70`, `src/traits/operator_compat.rs`, `src/traits/linear_chromosome.rs`
- `src/rng.rs` (full), `src/constraints.rs` (full), `src/validators/generic_validator.rs` (full), `src/configuration.rs` (300-490), `src/engines/ga/generation.rs` (100-160, 365-405), `src/engines/ga/adaptive.rs` (conventions)
- `src/types/chromosomes/range.rs`, `src/types/genotypes/range.rs`, `src/types/genotypes/unique.rs`, `src/types/chromosomes/unique.rs` (compat lists), `src/operations/narrowing.rs`, `src/traits/real_gene.rs` (header), `src/error.rs`
- `tests/engines/local_search.rs`, `tests/test_operations.rs`, `tests/golden_tests.rs`, `tests/test_f64_fingerprint.rs` (header), `tests/test_rng.rs` (head), `tests/test_constraints.rs` (grep), `.github/workflows/{feature-matrix,examples-smoke,rust-clippy}.yml`, `Cargo.toml`, `Cargo.lock`, `examples/{memetic_rastrigin,job_scheduling,nqueens_range,rastrigin}.rs`, `docs/memetic.md`, `docs/constraints.md`, `CHANGELOG.md`
- `~/.cargo/registry/src/*/rand-0.9.5/src/rngs/small.rs` (SmallRng algorithm per pointer width, non-portable)
- GitHub issue #294 (`GITHUB_TOKEN= gh issue view 294`) — original API proposal and acceptance criteria
- Empirical probes (scratch crate in the session scratchpad, path dependency on the working tree): 1-thread vs 4-thread seeded determinism; splitmix64 reference vector and collision grid
- `.planning/{ROADMAP,REQUIREMENTS,STATE}.md`, `.planning/research/{ARCHITECTURE,PITFALLS}.md`, `87-CONTEXT.md`

### Secondary (MEDIUM confidence)
- https://doc.rust-lang.org/std/time/struct.Duration.html — `Duration::try_from_secs_f64` marked `1.66.0` [CITED]

### Tertiary (LOW confidence)
- None used. `Instant::checked_add` stabilisation version is from training knowledge ([ASSUMED], A4).

## Metadata

**Confidence breakdown:**
- Standard stack: HIGH — no new dependencies; versions read from `Cargo.lock`.
- Architecture: HIGH for integration points (all read); MEDIUM for the exact helper/function signatures (design recommendations the planner may adjust).
- Pitfalls: HIGH — the determinism and golden-coverage findings are empirically/structurally verified in this session.

**Research date:** 2026-12-11
**Valid until:** until Phase 86 changes land on `src/engines/ga/mod.rs` / `src/validators/generic_validator.rs` (currently only a trivial import reorder there) — re-check line numbers if the working tree moves; otherwise ~30 days.
