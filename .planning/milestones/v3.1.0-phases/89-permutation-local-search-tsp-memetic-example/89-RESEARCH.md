# Phase 89: Permutation Local Search & TSP Memetic Example - Research

**Researched:** 2026-12-14
**Domain:** Rust GA library - permutation local search (hill climbing, simulated annealing), delta-evaluation hook, memetic TSP example/bench/docs
**Confidence:** HIGH (codebase integration points read this session), MEDIUM (SA/HC default parameter values: literature-range guesses to be tuned by the benchmark)

<user_constraints>
## User Constraints (from CONTEXT.md)

### Locked Decisions

The locked milestone decisions in `.planning/ROADMAP.md` §"v3.1.0 Milestone Notes" (in particular 1, 3, 4 and 5), the Phase 89 notes, and the Phase 87/88 CONTEXT decisions still apply. Phase 87 D-04 is a given here: the engine reverts results that are worse, so operators return their best.

**Delta-evaluation hook**
- **D-01:** The hook returns the **fitness change** `new_fitness - old_fitness` of a move applied to the current DNA, in the same units and sign as the fitness function. The operators apply direction through `ctx.is_better`, so hook authors never reason about min/max. `None` means "evaluate fully". Moves are reorder-only (`Swap(i, j)`, `Insert(from, to)`, `Reverse(i, j)`), matching the neighbourhood moves. - **Reversibility:** costly - this is the published contract of the hook trait; user hooks are written against it.
- **D-02:** When constraint penalties are active (constraint fns plus a `PenaltyStrategy` other than `None`), the operators **ignore the hook** and use full evaluation through the penalised `fitness_fn` they received. The result is always correct, just slower. Document this. The operator needs to know penalties are active: add a field or helper to `LocalSearchContext`, which is `#[non_exhaustive]`, so the change is additive. Planner picks the shape.
- **D-03:** Operators that used delta evaluation **re-evaluate once at the end** with the full `fitness_fn` and store that value as the final fitness. Delta drift or a buggy hook can never leave a stale fitness, and the Phase 87 debug stale-fitness check keeps passing.
- **D-04:** Delta calls are counted in a **new field `LocalSearchStats.delta_evaluations: u64`** (`#[serde(default)]`); `evaluations` keeps meaning full fitness calls. Operators need a way to report delta calls, e.g. a counter on `LocalSearchContext` that `refine_offspring` sums in its sequential reduce. `LocalSearchStats` has not shipped yet (v3.1.0 is unreleased), so the new field breaks nothing. Update the observers that emit per-field values (Log/Tracing/Metrics) to include it.

**build() guard**
- **D-05:** Add a default method `ChromosomeLocalSearch::requires_permutation(&self) -> bool { false }`. The built-in permutation operator structs return `true`, and `build()` checks it for both the enum variants **and** operators registered through `with_local_search_operator`. User operators can opt in. This narrows Phase 87 D-07 ("custom operators are not type-checked"): they are checked only when they declare the requirement. - **Reversibility:** costly - this adds a public trait method that user operators may override.
- **D-06:** Add a default method `OperatorCompat::is_permutation_encoding() -> bool { false }`. `UniqueChromosome` returns `true`. `MultiUniqueChromosome` stays `false`, because moves would cross group boundaries. User-defined permutation types can opt in. Rejections are a `GaError::ConfigurationError` that names the chromosome type and extend `local_search_check` in `src/validators/generic_validator.rs` (its match on `LocalSearch` has no wildcard arm, so the new variants force a decision there).

**Search budget and defaults**
- **D-07:** `PermutationHillClimbing.max_iterations` counts **moves evaluated** (each neighbour tried, full or delta). The search also stops at a true local optimum (a full pass with no improvement) and after `max_no_improve` moves, and polls `ctx.expired()` inside the loop.
- **D-08:** `PermutationHillClimbingConfig::default()` = **`TwoOpt` + `FirstImprovement`**, with a randomised scan order from `ctx.rng`. `Mixed` = a Swap -> Insertion -> TwoOpt cascade that restarts from Swap on improvement (hill climbing) and a random move type per step (SA), as the roadmap fixes.
- **D-09:** SA `cooling_rate: Option<f64>`. `None` derives `alpha = (Tf/T0)^(1/max_iterations)`, so the schedule always finishes within the budget. `Some(rate)` overrides it. The config stays `Copy`.
- **D-10:** Auto-calibrated T0 targets an acceptance ratio chi0 exposed as a config field, starting at **0.4**. The final default is picked from the GA-vs-memetic benchmark during the phase; record the chosen value and why in the SUMMARY.

**TSP example and benchmark**
- **D-11:** **One example, `examples/tsp_local_search.rs`** (`[[example]]` with `required-features = ["logging"]`), on `UniqueChromosome`. It runs a plain GA and the memetic variants side by side, and covers the #153 criteria: Order (OX) crossover with a comment on why, Inversion mutation, a progress callback, the documented optimum and the final route. When closing #153, comment on it to explain the name (`tsp_local_search`, not `tsp`) and the chromosome type (`UniqueChromosome`, not `Range<i32>`).
- **D-12:** The instance is **cities on a circle**: the optimum is exactly known (the polygon perimeter), so the example and the test report the gap to optimum without external data.
- **D-13:** The example and the divan bench compare **plain GA / memetic + PermutationHillClimbing / memetic + SimulatedAnnealing with an O(1) 2-opt delta hook**. The TSP delta hook lives in the example and bench; there is no TSP-specific code in the library.
- **D-14:** The PLS-06 test asserts that the memetic GA beats the plain GA **at equal generations** (10-attempt retry loop). The example also prints the evaluations each side used (`evaluations` + `delta_evaluations` from `LocalSearchStats`), so the cost is shown honestly. There is no equal-evaluation assertion.

### Claude's Discretion
- Name and exact shape of the hook trait (e.g. `MoveDelta<T>` vs a closure type), and how structs carry it (`with_delta(Arc<...>)`).
- Exact config field names and defaults other than those above (`max_iterations`, `max_no_improve`, `sample_size`, `final_temperature` ratio, number of T0 calibration samples).
- Instance size (n) for the example, the test and the bench. A convex circle instance is easy for 2-opt, so the bench may add a seeded random instance to make timings meaningful.
- Test file layout, following Phase 87: operator tests in `tests/operations/test_local_search.rs`, engine-level TSP test in `tests/engines/`, all wired into their harness.
- Bench file name (`benches/local_search.rs` per roadmap gate `cargo bench --bench local_search --no-run`).

### Deferred Ideas (OUT OF SCOPE)
None new. The discussion stayed within phase scope. Or-opt, MultiUnique-aware moves and SA reheating remain in REQUIREMENTS.md Future / Out of Scope.
</user_constraints>

<phase_requirements>
## Phase Requirements

| ID | Description | Research Support |
|----|-------------|------------------|
| PLS-01 | `PermutationHillClimbing` with `Swap`/`Insertion`/`TwoOpt`/`Mixed` neighbourhoods and `FirstImprovement`/`BestImprovement` (optional sample size) | In-place reorder moves with exact inverses; zero-alloc randomised scan (modular stride); VND cascade for `Mixed`; `BestImprovement { sample_size }` payload enum (Architecture Patterns 1-3) |
| PLS-02 | `SimulatedAnnealing` (geometric cooling, `exp(-delta/T)`, optional auto-calibrated T0), returns best seen | Single `gain()` helper, chi0 calibration formula, budget-derived alpha, best-so-far snapshot (Pattern 4) |
| PLS-03 | Valid permutations; HC never worsens; min and max; poll deadline | Whole-gene moves only (`swap`/`rotate`/`reverse` on `dna_mut()`); `ctx.expired()` polling; property-test loop (Validation Architecture) |
| PLS-04 | Optional delta hook; fall back on `None` | Hook trait + `Option<Arc<dyn ...>>` carried by structs; D-02 penalty bypass via context flag; D-03 final re-eval; D-04 counter (Pattern 5) |
| PLS-05 | Permutation operator on non-permutation chromosome rejected at `build()` | `OperatorCompat::is_permutation_encoding()`, `ChromosomeLocalSearch::requires_permutation()`, extended `local_search_check` (Pattern 6) |
| PLS-06 | Memetic beats plain GA on small TSP at equal generations (10-retry); divan bench | Measured plain-GA baseline on a circle instance (gap 180-420 %), so the assertion is very safe (Pitfall 9); bench wiring (Pattern 8) |
| PLS-07 | TSP example runnable; `docs/` covers permutation operators | `[[example]] tsp_local_search`, `docs/memetic.md` rewrite, CHANGELOG/README/docs/examples.md entries (Doc deliverables) |
</phase_requirements>

## Summary

All new work is additive on top of the Phase 87/88 foundation already in the working tree. The integration surface is small and fully read: `src/operations/local_search.rs` (enum `LocalSearch`, `Copy`, with one unit variant `HillClimbing`; exhaustive `match` in `LocalSearchOperator::improve` and `factory_with_config`), `adapter.rs` (`impl ChromosomeLocalSearch<U> for LocalSearch` always forwards to `HillClimbingConfig`; `built_in_operator` returns `&self.hill_climbing`), `context.rs` (`#[non_exhaustive]` `LocalSearchContext` with `new(rng, generation, deadline, problem_solving)`), `engines/ga/memetic.rs::refine_offspring` (per-candidate tuple + sequential reduce), and `validators/generic_validator.rs::local_search_check` (no wildcard arm). New operators are plain generic implementations over `U: LinearChromosome` that only reorder whole genes through `dna_mut()`, so validity of the permutation holds by construction and every move has an exact inverse.

The design decisions that matter most for plan quality: (1) the `Copy` enum variants carry `Copy` config structs (`PermutationHillClimbingConfig`, `SimulatedAnnealingConfig`) which themselves implement `ChromosomeLocalSearch<U>`, so `built_in_operator` can return a reference into `self.method` with no allocation; (2) the delta hook is only reachable through generic **structs** that carry an `Arc<dyn ...>` and are registered via `with_local_search_operator` (locked decision 4); (3) `build()` needs the custom operator itself, so `local_search_check` changes signature and gains an `OperatorCompat` bound; (4) adding `delta_evaluations` to `LocalSearchStats` breaks ~9 struct-literal sites in tests and one doc example, which must be updated in the same plan; (5) two Phase 88 defects sit in the exact function this phase edits (`refine_offspring`) and should be fixed there.

A measured baseline removes the main flakiness risk of PLS-06: a plain GA (Order + Inversion + Tournament + Fitness survivor, elitism 2) on a circle instance reaches a gap to the optimum of roughly 180-250 % at n=30, pop 50, 30 generations and 270-350 % at n=40, 40 generations (10 runs each; scratch run this session). A 2-opt local search reaches the optimum on a convex instance, so `memetic < plain` is a near-certain assertion, not a coin flip.

**Primary recommendation:** Implement shared pure helpers first (`neighbourhood.rs`: `PermutationMove`, `apply`/`undo`, move decoding, `gain()`), then the two operators as `Copy` configs + hook-carrying generic structs, then the engine/validator/stats plumbing (context flag + delta counter, `delta_evaluations`, `requires_permutation`, `is_permutation_encoding`), then tests, example, bench and docs.

## Architectural Responsibility Map

| Capability | Primary Tier | Secondary Tier | Rationale |
|------------|-------------|----------------|-----------|
| Move generation / apply / undo / `gain()` | Library `operations::local_search::neighbourhood` | - | Pure functions, unit-testable without a `Ga` |
| HC / SA search loops, budget, deadline polling | Library operators (`ChromosomeLocalSearch` impls) | `LocalSearchContext` (rng, `expired`, `is_better`) | Operator owns its loop; context supplies per-call randomness and clock |
| Delta hook trait + struct wrappers | Library public API | User code (hook impl) | Library ships the hook, never TSP code (D-13) |
| Penalty-active flag and delta counter | `LocalSearchContext` (additive fields) | `refine_offspring` (sets flag, sums counter) | Engine knows penalties; operator needs to read it |
| Misuse guard | `Ga::build()` via `local_search_check` | `OperatorCompat`, `ChromosomeLocalSearch::requires_permutation` | Fail at build, not at generation 1 |
| Stats (`delta_evaluations`) and observer emission | `stats.rs` + `refine_offspring` reduce | Log/Tracing/Metrics observers | Cost must be visible per generation |
| TSP instance, 2-opt delta, comparison harness | Examples + benches + tests (user-side) | - | Instance data and TSP delta never live in `src/` |

## Standard Stack

### Core
| Library | Version | Purpose | Why Standard |
|---------|---------|---------|--------------|
| `rand` | 0.9.2 (already a dependency) | `Rng::random_range`, `random::<f64>()`, `SliceRandom` if needed | Existing RNG stack; operators draw only from `ctx.rng` (`SmallRng`) [VERIFIED: Cargo.toml `rand = "0.9.2"`] |
| `divan` | 0.1.21 (dev-dependency, already present) | Benchmark `benches/local_search.rs` | Repo benches use divan with `harness = false` [VERIFIED: Cargo.toml `divan = "0.1.21"`, `benches/aos.rs` uses `#[divan::bench]` and `divan::main()`] |

### Supporting
None. `serde` derives are gated by the existing `serde` feature (`cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))`), `log` by `logging`. No new crates (milestone rule: "no new dependencies"; MSRV 1.81.0).

### Alternatives Considered
| Instead of | Could Use | Tradeoff |
|------------|-----------|----------|
| Hand-rolled randomised scan | `rand::seq::SliceRandom::shuffle` on an index `Vec` | Allocates O(neighbourhood) per call; the modular-stride scan is allocation free (Pattern 2) |
| `proptest` for property tests | Seeded loops over `rng::make_rng()` | `proptest` would be a new dev-dependency; the repo has none |

**Installation:** none.

**Version verification:** `rand`, `divan` taken from `Cargo.toml` read this session. No new package is introduced, so no registry lookup was needed.

## Package Legitimacy Audit

No external packages are installed by this phase (no new `[dependencies]` or `[dev-dependencies]`). Audit: none required.

**Packages removed due to [SLOP] verdict:** none
**Packages flagged as suspicious [SUS]:** none

## Architecture Patterns

### System Architecture Diagram

```
Ga::build()
  |-- operator_compat_check::<U>            (existing)
  |-- local_search_check::<U>(cfg, custom_operator, has_fitness_fn)   (CHANGED)
  |       |-- method is PermutationHC / SA  -> require U::is_permutation_encoding()
  |       `-- custom operator && op.requires_permutation() -> same check
  v
Ga::run  -- per generation --> local_search_step(offspring, ...)
  |   select_candidates (strategy)  ->  penalised? (constraint_fns && PenaltyStrategy != None)
  v
refine_offspring  (par_iter over candidates, own SmallRng stream per idx)
  |   ctx = LocalSearchContext::new(rng, gen, deadline, problem_solving) [+ penalties flag]
  |   counting_fn wraps fitness_fn  (full evaluations)
  v
operator.improve(individual, counting_fn, ctx)
  |
  |-- PermutationHillClimbing                 |-- SimulatedAnnealing
  |     pass loop over neighbourhood          |     calibrate T0 (sample M moves)  -> alpha
  |     move m -> hook? --Some(d)--> gain     |     per step: random move -> hook? / full eval
  |                  `--None/penalised--> apply, full eval, keep or undo
  |     accept (first/best) ; stop at local optimum / max_iterations / max_no_improve / expired
  |                                           |     accept gain>0 or u < exp(gain/T); keep best snapshot
  v
  restore best (SA) ; if hook used: ONE full re-evaluation -> set_fitness   (D-03)
  v
reduce (sequential): sum evaluations, delta_evaluations (ctx counter), improvements, improved, best_delta
  v
engine reverts worse results (Phase 87 D-04) -> Lamarckian/Baldwinian write-back -> LocalSearchStats -> observers
```

### Recommended Project Structure
```
src/operations/
├── local_search.rs                      # parent file (keep; NEVER add local_search/mod.rs -> E0761)
└── local_search/
    ├── adapter.rs                       # existing; dispatch on new variants, built_in_operator
    ├── context.rs                       # existing; + penalties flag, + delta counter
    ├── neighbourhood.rs                 # NEW: PermutationMove, apply/undo, move decoding, gain(), config enums
    ├── permutation_hill_climbing.rs     # NEW: config + struct (hook) + impl ChromosomeLocalSearch
    └── simulated_annealing.rs           # NEW: config + struct (hook) + impl ChromosomeLocalSearch
benches/local_search.rs                  # NEW (divan)
examples/tsp_local_search.rs             # NEW
tests/operations/test_local_search.rs    # extend (operator-level tests, existing file already in harness)
tests/engines/test_tsp_memetic.rs        # NEW, wire into tests/test_engines.rs
```
`local_search.rs` today declares `pub mod adapter; pub mod context;` [VERIFIED: src/operations/local_search.rs:7-8] and `src/operations.rs` re-exports `factory, factory_with_config, HillClimbingConfig, LegacyLocalSearch, LocalSearch, LocalSearchApplicationStrategy, LocalSearchContext, LocalSearchMode` [VERIFIED: src/operations.rs:35-38]; both lists need the new public types.

### Pattern 1: Reorder-only moves with exact inverses (neighbourhood.rs)
**What:** `PermutationMove::{Swap(usize, usize), Insert(usize, usize), Reverse(usize, usize)}` (D-01 names). Pin the semantics in rustdoc, because user delta hooks are written against them (costly to change):
- `Swap(i, j)`, `i < j`: `dna.swap(i, j)`; inverse = itself.
- `Reverse(i, j)`, `i < j`, inclusive: `dna[i..=j].reverse()`; inverse = itself.
- `Insert(from, to)`, `from != to`: gene ends at index `to`; `from < to` -> `dna[from..=to].rotate_left(1)`, `from > to` -> `dna[to..=from].rotate_right(1)`; inverse = `Insert(to, from)`.
**Why:** `UniqueGenotype<T>` is `{ id: i32, value: T }` [VERIFIED: src/types/genotypes/unique.rs `pub struct UniqueGenotype<T> { pub id: i32, pub value: T, }`]; PITFALLS.md #19 records that uniqueness is tracked via gene ids, so only whole-gene moves are safe. `GeneT: Default + Clone + Sync + Send` [VERIFIED: src/traits/gene.rs:29] so genes can be snapshotted.
**Degenerate handling:** n < 2 -> every move generator returns nothing and the operator returns `Ok(0)` without evaluating; n < 3 -> `TwoOpt` returns nothing (and in `Mixed` the TwoOpt stage is skipped).
**Counts:** Swap n(n-1)/2, Insertion n(n-1), TwoOpt n(n-1)/2 (adjacent `Reverse` overlaps `Swap`; harmless).

### Pattern 2: Zero-allocation randomised scan [ASSUMED design]
Decode a linear move index `m in [0, size)` into a pair arithmetically and visit `idx = (start + k * stride) % size` for `k in 0..size`, with `start` random and `stride` random and coprime to `size` (hand-written `gcd`; `usize::is_multiple_of` is NOT available on MSRV 1.81). This visits every move exactly once in a pseudo-random order with no `Vec`. Draws come from `ctx.rng` only. For `BestImprovement { sample_size: Some(k) }` draw `k` random indices (with replacement is acceptable and allocation-free; document it).

### Pattern 3: Hill climbing loop (D-07, D-08)
- Baseline fitness = `individual.fitness()`; if it is not finite (direct call on an unevaluated chromosome), evaluate once with `fitness_fn`.
- `FirstImprovement`: scan; apply the first move with `gain > 0`; keep scanning from the new state (a "pass" ends when a full scan finds no improving move = true local optimum, stop).
- `BestImprovement{sample_size}`: evaluate all (or sampled) moves of a pass, apply the best strictly-improving one; stop when none.
- `Mixed` = VND: stages Swap -> Insertion -> TwoOpt; on improvement restart at Swap; stop when all three stages find no improving move.
- Budget: `max_iterations` counts every move evaluated (full or delta); also stop at `max_no_improve` consecutive non-improving moves; call `ctx.expired()` every few moves (the existing hill climber polls `iter % 8 == 0` [VERIFIED: adapter.rs:66]).
- `improvements` returned = number of accepted moves. Fitness never gets worse: a move is accepted only if `gain > 0`.
- Evaluate in place: apply move on `individual.dna_mut()`, call `fitness_fn(individual.dna())`, keep or `undo`. No per-neighbour `Vec` clone (CLAUDE.md performance rule).

### Pattern 4: Simulated annealing (PLS-02, D-09, D-10)
- One tested helper: `pub(crate) fn gain(ps: ProblemSolving, current: f64, candidate: f64) -> f64` returning `current - candidate` for `Minimization | FixedFitness` and `candidate - current` for `Maximization` (positive = better). Both HC and SA route every comparison through it [PITFALLS.md #18]. `ctx.is_better` already has this mapping [VERIFIED: context.rs:65-68 `ProblemSolving::Minimization | ProblemSolving::FixedFitness => candidate < current, ProblemSolving::Maximization => candidate > current`].
- Acceptance: `g = gain(...)`; accept if `g > 0.0`, else accept if `g.is_finite() && rng.random::<f64>() < (g / T).exp()` (g <= 0 so exponent <= 0). A NaN/inf candidate is rejected.
- T0 calibration (scale-free): sample M moves from the start state (hook or apply/undo+full eval), collect uphill losses `L = -g` for `g < 0`, `T0 = mean(L) / -ln(chi0)` (so a mean-sized loss is accepted with probability chi0 = 0.4). Fallback when no uphill sample exists: small positive T0 derived from `max(|fitness|, 1.0)`. Calibration evaluations count as evaluations/delta evaluations. `Some(T0)` skips calibration.
- Cooling (D-09): `alpha = (Tf/T0)^(1/max_iterations)`; with `Tf = T0 * final_temperature_ratio` this reduces to `alpha = ratio^(1/max_iterations)`, independent of T0. `cooling_rate: Some(a)` overrides. Cool once per proposal.
- Best-so-far: keep `best_fitness` and a `Vec<U::Gene>` snapshot, refreshed only on a new best (`clear` + `extend_from_slice` reuses the allocation); at the end restore it with `dna_mut().clone_from_slice(&best)`. Returned `improvements` = number of new-best events. Result is never worse than the input.
- `Mixed` for SA = uniform random move type per proposal.

### Pattern 5: Delta hook, penalty bypass, counters (PLS-04, D-01..D-04)
- Hook trait (name/shape is discretion; recommended): `trait MoveDelta<G>: Send + Sync { fn delta(&self, dna: &[G], mv: PermutationMove) -> Option<f64>; }` plus a blanket impl for closures `Fn(&[G], PermutationMove) -> Option<f64> + Send + Sync`. `dna` is the **current, unmodified** DNA; the return value is `new - old` in the fitness function's own units and sign (D-01).
- Carriers are generic structs, not enum variants (locked decision 4): `PermutationHillClimbing<G> { config, delta: Option<Arc<dyn MoveDelta<G>>> }` and `SimulatedAnnealing<G> { .. }` with `::new(config)` and `.with_delta(Arc<..>)`. `impl<U: LinearChromosome> ChromosomeLocalSearch<U> for PermutationHillClimbing<U::Gene>` is valid (U is constrained by the trait parameter). Registered with `Ga::with_local_search_operator(Arc<dyn ChromosomeLocalSearch<U>>)` [VERIFIED: src/engines/ga/mod.rs:1298-1307].
- Per move: if `delta.is_some() && !ctx.penalties_active()` and hook returns `Some(d)` -> candidate fitness = `current + d`, `ctx.delta_evaluations += 1`, no apply; otherwise apply the move, one full evaluation, keep or undo. A hook returning `None` for some move kinds (the example's hook handles only `Reverse`) is the intended showcase of the fallback.
- D-03: if any delta evaluation was used, finish with ONE full `fitness_fn` re-evaluation of the final DNA and `set_fitness` it. Recommended extra safety (cheap): when a hook was used, snapshot the starting DNA/fitness once; if the final re-evaluated fitness is not strictly better than the start (buggy hook), restore the start. This keeps the "HC never worsens" guarantee for direct callers; the engine would revert anyway [VERIFIED: operators.rs contract "A worse or non-finite result is reverted"].
- Context additions (additive, `#[non_exhaustive]` already [VERIFIED: context.rs:30]): `penalties_active: bool` (set by `refine_offspring`, default false in `new`) with a public reader, and a `delta_evaluations: u64` counter with a public `count_delta_evaluations(n)` method. Keep `LocalSearchContext::new` at 4 arguments so existing tests/doc examples compile.
- Engine: `StepContext` (currently `rng_seed, generation, problem_solving, deadline` [VERIFIED: memetic.rs:13-19]) gets `penalised: bool`; `local_search_step` already computes `penalised` (`Some((constraint_fns, strategy))` branch, memetic.rs:353-358). The per-candidate tuple in `refine` grows by one `u64` (and the `RefineResult` alias); the sequential reduce sums it into `LocalSearchStats.delta_evaluations`.

### Pattern 6: build() guard (PLS-05, D-05, D-06)
- `OperatorCompat::is_permutation_encoding() -> bool { false }` (default method on the trait [VERIFIED: operator_compat.rs:74-92, two default methods today]). `UniqueChromosome` impl overrides to `true` (impl at unique.rs:74). `MultiUniqueChromosome` has its own `OperatorCompat` impl [VERIFIED: grep multi_unique.rs:187] and must stay `false` (leave untouched; default applies if it does not override).
- `ChromosomeLocalSearch::requires_permutation(&self) -> bool { false }` default method [trait at operators.rs:405-418 has only `improve`]; `PermutationHillClimbingConfig`, `SimulatedAnnealingConfig`, both structs and the `LocalSearch` enum impl (match on variant) return `true` where applicable.
- `local_search_check` today: `pub fn local_search_check<U>(configuration, has_custom_operator: bool, has_fitness_fn: bool) where U: LinearChromosome + 'static` [VERIFIED: generic_validator.rs:232-239]. Change to take `custom_operator: Option<&dyn ChromosomeLocalSearch<U>>` and add `+ OperatorCompat` to the bound (`build()` already has it: the preceding `operator_compat_check::<U>` requires `U: LinearChromosome + OperatorCompat + Send + Sync + 'static + Clone` [VERIFIED: generic_validator.rs:200-203]). Call site: `src/engines/ga/mod.rs:851-855` passes `self.local_search_operator.is_some()` today -> pass `self.local_search_operator.as_deref()`.
- Custom operator wins over the enum [VERIFIED: ga/mod.rs doc "An operator registered here wins over `LocalSearchConfiguration.method`"], so when a custom operator is present only its `requires_permutation()` is checked; otherwise match the enum with NO wildcard arm (new arms: `PermutationHillClimbing(_) | SimulatedAnnealing(_)` -> require `U::is_permutation_encoding()`).
- Error message names the type via `std::any::type_name::<U>()` (same style as the HillClimbing arm) and points to `UniqueChromosome`.

### Pattern 7: Enum, adapter and legacy-trait plumbing
- New variants: `LocalSearch::PermutationHillClimbing(PermutationHillClimbingConfig)` and `LocalSearch::SimulatedAnnealing(SimulatedAnnealingConfig)`. Configs derive `Copy, Clone, Debug, PartialEq` (+ serde under the feature). The existing unit variant keeps its serde form (externally tagged enum: unit variant stays a string), so old checkpoints load [ASSUMED: serde default representation; add a serde round-trip test of `LocalSearch::HillClimbing` to verify].
- `built_in_operator` (adapter.rs:224-226 returns `&self.hill_climbing`) becomes `match &self.method { HillClimbing => &self.hill_climbing, PermutationHillClimbing(c) => c, SimulatedAnnealing(c) => c }`; the configs implement `ChromosomeLocalSearch<U>` directly.
- `impl ChromosomeLocalSearch<U> for LocalSearch` (adapter.rs:19-33) dispatches per variant.
- The two exhaustive matches in `local_search.rs` need arms: legacy `LocalSearchOperator::improve` (recommended: `Err(GaError::LocalSearchError("... runs inside Ga / via ChromosomeLocalSearch"))` for the new variants; discretion) and `factory_with_config` (returns the config unchanged for the new variants).

### Pattern 8: Bench, example, manifest
- `[[bench]] name = "local_search" harness = false` (no `required-features`; the gate is `cargo bench --bench local_search --no-run`). Bench style: `mod x { use super::*; #[divan::bench] fn name(bencher: divan::Bencher) { bencher.bench(|| {...}) } }` and `fn main() { divan::main(); }` [VERIFIED: benches/aos.rs lines 1-60, 101-102].
- `[[example]] name = "tsp_local_search" required-features = ["logging"]` (D-11).
- Optionally add `tsp_local_search` to `.github/workflows/examples-smoke.yml` matrix (runs `cargo run --example X --release`, 5 minute timeout) [VERIFIED: examples-smoke.yml:21-33,51]. Keep example runtime well under a minute.

### Anti-Patterns to Avoid
- **Swapping only `.value` fields or cloning one gene over another:** breaks id-based uniqueness (PITFALLS #19). Only `swap/rotate/reverse` of whole genes.
- **Calling `crate::rng::make_rng()` inside an operator:** breaks per-call determinism; use `ctx.rng` only [VERIFIED: operators.rs contract "All randomness must come from `ctx.rng`"].
- **`Instant::now()` / `.elapsed()` in new code:** use `ctx.expired()` (already wasm-safe).
- **Per-neighbour `dna().to_vec()` clones, or a `Vec` of all moves per call:** allocation in the hot path.
- **A wildcard arm in `local_search_check` or the other exhaustive matches:** defeats the compile-time forcing function.
- **`is_better` for SA acceptance:** SA needs the signed magnitude; use `gain()`.
- **Adding `local_search/mod.rs`:** E0761 with the existing `local_search.rs`.

## Don't Hand-Roll

| Problem | Don't Build | Use Instead | Why |
|---------|-------------|-------------|-----|
| Slice reversal/rotation/swap | Manual element loops | `<[T]>::swap`, `reverse`, `rotate_left/right` | Whole-gene moves, exact inverses, std-tested |
| Per-candidate RNG streams | Own seeding | `ctx.rng` (engine builds it via `rng::make_rng_stream`) | Thread-count-independent determinism (Phase 87) |
| Min/max direction logic | `if minimising {..}` in each operator | one `gain()` helper + `ctx.is_better` | PITFALLS #18: SA sign inversion under maximisation |
| Evaluation counting | Counting inside operators | Engine's `counting_fn` wrapper (full evals) + `ctx` delta counter | Already aggregated in the sequential reduce |
| Stale-fitness safety | Trusting accumulated deltas | One final full evaluation (D-03) | Phase 87 debug check `fitness_is_current` would otherwise trip |
| Property-test framework | New dev-dependency | Seeded loops with `rng::make_rng()` | No new dependencies allowed |

**Key insight:** every hard part here (validity, determinism, direction, counting) already has a single owner in the Phase 87/88 foundation; the new operators must plug into those owners rather than reimplement them.

## Common Pitfalls

### Pitfall 1: SA sign error under Maximization
**What goes wrong:** `exp(-(new-cur)/T)` accepts every worse move when maximising.
**Why:** formula is correct only for minimisation.
**How to avoid:** all acceptance through `gain()`; test the same problem as min and as negated max and require mirrored results; include `FixedFitness`.
**Warning signs:** `improved == 0` always on max problems; result fitness decreasing.

### Pitfall 2: Invalid permutation after a move
**What goes wrong:** duplicate/missing ids or values.
**How to avoid:** whole-gene moves only; test helper asserts sorted ids and sorted values equal the original after every operator call, for all neighbourhoods, both directions, and n in {0,1,2,3,small,larger}.

### Pitfall 3: Tiny n panics
**What goes wrong:** `random_range(0..0)` panics for n = 0/1; 2-opt on n < 3 has no valid move.
**How to avoid:** early `Ok(0)` for n < 2 (n < 3 for TwoOpt-only), skipping stages in `Mixed`; SA with n < 2 returns before calibration.

### Pitfall 4: Hook semantics mismatch for cyclic TSP
**What goes wrong:** the naive 2-opt delta `d(a,c)+d(b,d)-d(a,b)-d(c,d)` is wrong for `Reverse(0, n-1)` (whole-tour reversal): with `a = dna[n-1] = c` and `d = dna[0] = b` it yields `-2*d(b,c)` instead of 0. Also wrong if `a == d`.
**How to avoid:** the example/bench hook must return `Some(0.0)` for the whole-tour reversal and `None` for `Swap`/`Insert`. Document the exact `Reverse(i, j)` = inclusive `dna[i..=j]` reversal in the trait rustdoc. Test the hook against full re-evaluation for random moves (example-level test).

### Pitfall 5: Delta drift leaves a stale fitness
**How to avoid:** D-03 final re-evaluation; test with a deliberately wrong hook: stored fitness must still equal `fitness_fn(dna)`.

### Pitfall 6: Penalised runs silently use a hook
**What goes wrong:** hook knows only the raw objective; with penalties the operator would accept moves on the wrong landscape.
**How to avoid:** D-02 flag; test that with constraint fns + `PenaltyStrategy` != `None` the hook is never called (counter test) and `delta_evaluations == 0`.

### Pitfall 7: Overrunning the deadline
**What goes wrong:** `BestImprovement` over a full neighbourhood at n=200 is ~20k full evaluations per pass (PITFALLS #11).
**How to avoid:** poll `ctx.expired()` inside the move loop (every few moves, not only per pass); honour `sample_size`; test with an already-passed deadline and with a slow fitness fn (existing pattern: `SlowIdle` in memetic.rs tests).

### Pitfall 8: Adding `delta_evaluations` breaks struct literals
**What goes wrong:** `LocalSearchStats` is not `#[non_exhaustive]`; literals without `..Default::default()` stop compiling. [VERIFIED by grep: literals at tests/observe/observer/test_local_search.rs (7 sites), tests/engines/test_local_search_stats.rs:53 and :102, src/stats.rs:44 doc example, src/engines/ga/memetic.rs:281]
**How to avoid:** update every site in the same plan as the field addition; add `delta_evaluations` to the Log/Tracing/Metrics emissions [VERIFIED sites: log.rs:140-152, tracing_observer.rs:249-263, metrics_observer.rs:139-152] (metrics: `ga.local_search.delta_evaluations` counter).

### Pitfall 9: PLS-06 flakiness
**What goes wrong:** a convex circle is trivial for 2-opt; if the GA also reaches the optimum the strict `<` fails.
**Measured baseline (scratch run this session, 10 runs each, plain GA: Tournament + Order + Inversion + Survivor::Fitness, elitism 2, couples = pop/2):** gap to optimum n=30/pop 50/30 gens: 180-249 %; n=40/pop 50/40 gens: 271-354 %; n=40/pop 50/100 gens: 142-198 %; n=50/pop 60/60 gens: 342-418 %. So plain GA is far from optimal at these sizes while 2-opt reaches the optimum [ASSUMED: memetic gap ~0 % for TwoOpt on a convex instance; verify when running the test]. Use n >= 30 with <= 50 generations; keep the 10-attempt retry loop anyway. Assert `memetic_best < plain_best` (optionally with a margin) and print the gap.

### Pitfall 10: Phase 88 defects in the function being edited (verify, then fix early)
- `src/engines/ga/memetic.rs:153` `let start = Instant::now();` is not wasm-gated (`Instant` comes from `use super::*` on wasm; compiles, panics at run time on `wasm32-unknown-unknown`) [VERIFIED: memetic.rs:153, imports at lines 8-9]. Gate it like the rest of the repo (`#[cfg(not(target_arch = "wasm32"))] let start = Instant::now();` and `elapsed = 0.0` on wasm).
- `memetic.rs:249-251` `Ok(Some(individual)) => { total_improved += 1; ... }` counts every non-reverted candidate, including equal-fitness ones, so `improved` can exceed the number of strictly improved candidates [VERIFIED: memetic.rs:248-252 and revert test at :185-187 `ctx.is_better(original_fitness, individual.fitness())` keeps equal results]. Fix by counting `delta > 0.0` (per-candidate best_delta is already strictly positive only on strict improvement, lines 195-208). Check the effect on `tests/engines/test_local_search_stats.rs` assertions.

### Pitfall 11: Toolchain trap for the WASM gate
`which -a cargo` finds Homebrew `/opt/homebrew/bin/cargo` (rustc 1.100.1) first; it has no `wasm32-unknown-unknown` std, so `cargo check --target wasm32-unknown-unknown` fails with E0463 even though rustup lists the target as installed. Working invocation this session: `T=~/.rustup/toolchains/stable-aarch64-apple-darwin/bin; RUSTC=$T/rustc $T/cargo check --target wasm32-unknown-unknown` (rustc 1.94.1) -> `Finished` on the current tree [VERIFIED: ran this session]. Also keep MSRV 1.81 in mind: no `is_none_or`, `is_sorted`, `is_multiple_of`.

## Code Examples

### Move apply/undo (neighbourhood.rs)
```rust
// Source: std slice API; semantics pinned by D-01 (Swap(i,j), Insert(from,to), Reverse(i,j))
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum PermutationMove { Swap(usize, usize), Insert(usize, usize), Reverse(usize, usize) }

pub(crate) fn apply<G>(dna: &mut [G], mv: PermutationMove) {
    match mv {
        PermutationMove::Swap(i, j) => dna.swap(i, j),
        PermutationMove::Reverse(i, j) => dna[i..=j].reverse(),
        PermutationMove::Insert(from, to) if from < to => dna[from..=to].rotate_left(1),
        PermutationMove::Insert(from, to) => dna[to..=from].rotate_right(1),
    }
}
pub(crate) fn undo<G>(dna: &mut [G], mv: PermutationMove) {
    match mv {
        PermutationMove::Insert(from, to) => apply(dna, PermutationMove::Insert(to, from)),
        other => apply(dna, other), // Swap and Reverse are self-inverse
    }
}
```

### Direction helper (single source for min/max)
```rust
// ProblemSolving variants verified: Minimization, Maximization, FixedFitness (context.rs:66-67)
pub(crate) fn gain(ps: ProblemSolving, current: f64, candidate: f64) -> f64 {
    match ps {
        ProblemSolving::Minimization | ProblemSolving::FixedFitness => current - candidate,
        ProblemSolving::Maximization => candidate - current,
    }
}
// SA accept: g > 0.0 || (g.is_finite() && ctx.rng.random::<f64>() < (g / temperature).exp())
```

### Trait contract being extended (verified signature)
```rust
// operators.rs:405-418 (current): add the defaulted method, do not touch `improve`
pub trait ChromosomeLocalSearch<U: LinearChromosome>: Send + Sync {
    fn improve(&self, individual: &mut U,
               fitness_fn: &(dyn Fn(&[U::Gene]) -> f64 + Sync),
               ctx: &mut LocalSearchContext<'_>) -> Result<usize, GaError>;
    // NEW (D-05):
    fn requires_permutation(&self) -> bool { false }
}
```

### TSP 2-opt delta hook (example/bench, not library code)
```rust
// cyclic tour; Reverse(i,j) reverses dna[i..=j]; returns new - old (D-01)
let hook = move |dna: &[UniqueGenotype<i32>], mv: PermutationMove| -> Option<f64> {
    let n = dna.len();
    match mv {
        PermutationMove::Reverse(i, j) => {
            if i == 0 && j == n - 1 { return Some(0.0); } // whole-tour reversal keeps the cycle
            let a = dna[(i + n - 1) % n].value as usize;
            let (b, c) = (dna[i].value as usize, dna[j].value as usize);
            let d = dna[(j + 1) % n].value as usize;
            Some(dist(a, c) + dist(b, d) - dist(a, b) - dist(c, d))
        }
        _ => None, // Swap / Insert: fall back to full evaluation
    }
};
```

### Circle instance with known optimum (D-12)
```rust
// n cities at angle 2*pi*k/n on the unit circle; optimum = polygon perimeter
let optimum = n as f64 * 2.0 * (std::f64::consts::PI / n as f64).sin();
```

### Memetic wiring (matches existing conventions)
```rust
// examples/memetic_nqueens.rs pattern: operator registered first, configuration keeps it
Ga::<UniqueChromosome<i32>>::new()
    .with_initialization_fn(move |_n, _| unique_random_initialization(&alphabet))
    .with_crossover_method(Crossover::Order)      // valid for UniqueChromosome
    .with_mutation_method(Mutation::Inversion)    // valid for UniqueChromosome
    .with_local_search(LocalSearch::PermutationHillClimbing(PermutationHillClimbingConfig::default()))
    .with_local_search_configuration(LocalSearchConfiguration { /* strategy, mode */ ..Default::default() })
// NOTE: with_local_search_configuration REPLACES the whole config incl. `method`
// (configuration.rs LocalSearchConfiguration { method, application_strategy, mode, hill_climbing }),
// so call it first, then with_local_search(method); or set `method` inside the struct.
```
[Order caveat VERIFIED: ga/mod.rs:1265-1271 `with_local_search` mutates `.method` of the existing/default config; `with_local_search_configuration` (ga/mod.rs:693-696) assigns the whole `Some(config)`.]

## State of the Art

| Old Approach | Current Approach | When Changed | Impact |
|--------------|------------------|--------------|--------|
| Fixed T0 (ParadisEO `moSA` T0=10) | Scale-free T0 from sampled uphill deltas (acceptance-ratio rule) | Johnson et al. 1989 / Ben-Ameur 2004 [CITED: .planning/research/FEATURES.md "Simulated-annealing defaults"] | Works for tour lengths 1e2 or 1e6 |
| Cooling by guessed alpha | Budget-derived alpha, `exp` over known step count (moptipy style) | [CITED: FEATURES.md D5] | Schedule always finishes inside `max_iterations` |
| Black-box full evaluation per neighbour | Optional O(1) delta hook, `None` falls back | ParadisEO/OR-Tools practice [CITED: FEATURES.md D1] | Makes memetic TSP usable at larger n |
| Return last SA state | Return best-so-far | standard | Never worse than input |

**Deprecated/outdated:** none relevant. Reheating, Or-opt, don't-look bits, neighbour lists are explicitly out of scope.

## Assumptions Log

| # | Claim | Section | Risk if Wrong |
|---|-------|---------|---------------|
| A1 | Modular-stride scan with coprime random stride is an acceptable "randomised scan order" for FirstImprovement | Pattern 2 | Slight scan-order bias; fall back to a per-pass shuffled `Vec<u32>` |
| A2 | Sampling with replacement for `BestImprovement{sample_size}` is acceptable (ARCHITECTURE.md says "without replacement" in FEATURES D8) | Pattern 2 | Duplicate samples waste a few evaluations; switch to partial Fisher-Yates if the user wants exactness |
| A3 | Suggested defaults: HC `max_iterations` ~ 1000, `max_no_improve` ~ 500 or `usize::MAX`-style disable; SA `max_iterations` ~ 500-1000, `final_temperature_ratio` ~ 0.01, calibration samples M ~ 30, chi0 0.4 (chi0 fixed by D-10; rest unmeasured) | Patterns 3-4 | Weak memetic gain or wasted evaluations; tune in the benchmark and record in SUMMARY (D-10) |
| A4 | SA fallback T0 when no uphill sample exists = small multiple of `max(abs(fitness), 1.0)` | Pattern 4 | SA degenerates to hill climbing on a flat/plateau start; harmless but should be tested |
| A5 | Legacy `LocalSearchOperator::improve` on the new enum variants should return `GaError::LocalSearchError` rather than emulate the Ga path | Pattern 7 | A reviewer may prefer a working minimising fallback; low impact |
| A6 | Existing unit variant `HillClimbing` keeps its serde form after adding tuple variants (serde external tagging) | Pattern 7 | Old checkpoints fail to load; covered by a round-trip test |
| A7 | 2-opt reaches the optimum on a convex circle instance, so memetic gap is ~0 % | Pitfall 9 | If not, memetic vs plain margin is smaller; the 10-retry loop still protects |
| A8 | Hook struct names `PermutationHillClimbing<G>` / `SimulatedAnnealing<G>` and trait name `MoveDelta<G>` | Pattern 5 | Naming only (discretion area) |
| A9 | Adding `tsp_local_search` to the examples-smoke matrix is desirable | Pattern 8 | None functionally; optional CI addition |

## Open Questions

1. **Does `MultiUniqueChromosome` override `OperatorCompat` such that the default `false` applies unchanged?**
   - What we know: it has its own `impl OperatorCompat` at multi_unique.rs:187 [VERIFIED by grep, body not read].
   - Recommendation: planner task reads that impl and adds a test asserting `is_permutation_encoding() == false` plus a build rejection test.
2. **Chosen defaults (chi0 final value, ratio, budgets).**
   - Recommendation: bench plan includes a small parameter sweep (n=30 circle + seeded random n=50) and records the winning chi0 in the SUMMARY per D-10.
3. **Phase 88 defect fixes: in this phase or Phase 88 verification?**
   - Recommendation: fix both inside the `refine_offspring` task of this phase (same function, wasm gate is a standard-gate requirement), with a regression test for `improved`.
4. **Hook trait placement/re-exports** (`operations::local_search::{PermutationMove, MoveDelta}` and `operations::` re-export, plus prelude if one exists). Discretion; follow how `LocalSearchContext` is re-exported (`operations.rs:35-38`).

## Environment Availability

| Dependency | Required By | Available | Version | Fallback |
|------------|------------|-----------|---------|----------|
| Rust toolchain (native) | build/test | yes | rustc/cargo 1.100.1 (Homebrew, first in PATH) | - |
| rustup stable toolchain with wasm32 std | `cargo check --target wasm32-unknown-unknown` gate | yes (only via rustup binaries) | rustc 1.94.1 | Use `RUSTC=~/.rustup/toolchains/stable-aarch64-apple-darwin/bin/rustc ~/.rustup/toolchains/stable-aarch64-apple-darwin/bin/cargo check --target wasm32-unknown-unknown` |
| divan | `cargo bench --bench local_search --no-run` | yes (dev-dependency) | 0.1.21 | - |
| `gh` CLI | issue sync/closing #296/#153 | yes | - | use `GITHUB_TOKEN= gh ...` (CLAUDE.md) |

**Missing dependencies with no fallback:** none.
**Missing dependencies with fallback:** plain `cargo check --target wasm32-unknown-unknown` fails under the Homebrew toolchain (E0463) - use the rustup binaries above.

## Validation Architecture

### Test Framework
| Property | Value |
|----------|-------|
| Framework | Rust built-in `cargo test` (unit tests in-file + integration harnesses `tests/test_operations.rs`, `tests/test_engines.rs`, `tests/test_observe.rs`); divan for benches |
| Config file | `Cargo.toml` (`[profile.test] opt-level = 1`); no separate test config |
| Quick run command | `cargo test --test test_operations local_search` and `cargo test --lib local_search` |
| Full suite command | `cargo test && cargo test --features serde && cargo clippy && cargo doc --no-deps && cargo test --test golden_tests` + wasm check + `cargo bench --bench local_search --no-run` |

New files under `tests/<dir>/` MUST be declared in their harness (`tests/test_operations.rs` already has `mod test_local_search;` at line 21; `tests/test_engines.rs` has `mod local_search;`, `mod test_local_search_stats;`) [VERIFIED by grep]. No `proptest`; property tests are seeded loops.

### Phase Requirements -> Test Map
| Req ID | Behavior | Test Type | Automated Command | File Exists? |
|--------|----------|-----------|-------------------|-------------|
| PLS-01 | Every neighbourhood x acceptance returns a valid permutation, never worsens; Mixed VND; sample_size honoured; move count budget (D-07) | unit + integration | `cargo test --test test_operations permutation` | extend `tests/operations/test_local_search.rs` (exists) |
| PLS-01 | `apply`/`undo` round trip, move decoding covers each move exactly once, `gain()` truth table incl. NaN | unit (in-file) | `cargo test --lib neighbourhood` | Wave 0 (new file) |
| PLS-02 | SA result never worse than input, min and max mirrored, FixedFitness, T0 calibration positive/finite, explicit T0/cooling override, best-so-far restore | integration | `cargo test --test test_operations simulated_annealing` | extend existing |
| PLS-03 | Alphabet preserved for n in {0,1,2,3,5,20}; deadline in the past returns immediately with no evaluations; slow fitness stops promptly | integration | `cargo test --test test_operations deadline` | extend existing |
| PLS-04 | Hook used (counter >0, `delta_evaluations>0`, fewer full evals); `None` falls back; lying hook still gives stored fitness == `fitness_fn(dna)`; penalties active -> hook never called | integration | `cargo test --test test_operations delta` | extend existing |
| PLS-05 | `Range<f64>`+permutation variant -> `ConfigurationError` naming the type; `MultiUniqueChromosome` rejected; `UniqueChromosome` accepted; custom operator with `requires_permutation()==true` on `Range` rejected; custom default operator still unchecked | integration | `cargo test --test test_engines permutation_guard` | Wave 0 (new tests, in `tests/engines/local_search.rs` or new file) |
| PLS-06 | Memetic (HC and SA) best < plain best at equal generations, 10-attempt retry; stats report evaluations/delta_evaluations | engine integration | `cargo test --test test_engines tsp_memetic` | Wave 0: `tests/engines/test_tsp_memetic.rs` + harness line |
| PLS-06 | Bench compiles | build | `cargo bench --bench local_search --no-run` | Wave 0: `benches/local_search.rs` + `[[bench]]` |
| PLS-07 | Example runs; docs build with zero rustdoc warnings | smoke/doc | `cargo run --example tsp_local_search --release` and `cargo doc --no-deps` | Wave 0 |
| D-04 | `LocalSearchStats.delta_evaluations` default 0, serde round trip, old JSON without the field deserialises | unit | `cargo test --features serde --test test_engines local_search_stats` | extend `tests/engines/test_local_search_stats.rs` |
| D-04 | Observers emit the new field | unit | `cargo test --features observer-tracing,observer-metrics,serde` | extend observer tests |
| Pitfall 10 | `improved` counts only strict improvements; wasm check passes | unit + check | `cargo test --test test_engines local_search_stats`; wasm command above | extend |

### Sampling Rate
- **Per task commit:** `cargo test --lib local_search` and the touched test target (< 30 s).
- **Per wave merge:** `cargo test && cargo test --features serde && cargo clippy`.
- **Phase gate:** full standard gate (see Milestone Notes: `cargo test`, `cargo test --features serde`, `cargo clippy`, `cargo doc --no-deps`, wasm check, `cargo test --test golden_tests`, feature matrix) plus `cargo bench --bench local_search --no-run` before `/gsd-verify-work`.

### Wave 0 Gaps
- [ ] `src/operations/local_search/neighbourhood.rs` (+ in-file tests) - covers PLS-01/03 helpers
- [ ] `tests/engines/test_tsp_memetic.rs` + `mod test_tsp_memetic;` in `tests/test_engines.rs` - PLS-06
- [ ] `benches/local_search.rs` + `[[bench]]` entry - PLS-06
- [ ] `examples/tsp_local_search.rs` + `[[example]]` entry - PLS-07
- [ ] Update all `LocalSearchStats { .. }` literals (9 test sites + doc example + memetic.rs) when `delta_evaluations` lands
- [ ] Framework install: none needed.

## Security Domain

`security_enforcement` is not set to false anywhere found (no `.planning/config.json` exists in this repo; treated as enabled). This phase is a pure computation library change: no network, auth, persistence or deserialisation of untrusted input beyond existing serde checkpoint types.

### Applicable ASVS Categories

| ASVS Category | Applies | Standard Control |
|---------------|---------|-----------------|
| V2 Authentication | no | - |
| V3 Session Management | no | - |
| V4 Access Control | no | - |
| V5 Input Validation | yes | Validate config values at `build()` / operator entry: `max_iterations`, `chi0` in (0,1), `cooling_rate` in (0,1), `final_temperature_ratio` in (0,1), `sample_size >= 1`, temperatures finite and positive; reject with `GaError::ConfigurationError` (or no-op) instead of producing NaN/inf or panicking |
| V6 Cryptography | no | RNG is non-cryptographic `SmallRng` by design |

### Known Threat Patterns for this stack

| Pattern | STRIDE | Standard Mitigation |
|---------|--------|---------------------|
| Out-of-range indices from a buggy/untrusted user hook or from tiny n | Tampering / DoS (panic) | Generate moves only from validated index ranges; hook receives indices, never returns them; early return for n < 2 / n < 3 |
| Non-terminating or very long search (CPU DoS) | DoS | `max_iterations` budget, true-local-optimum stop, `ctx.expired()` polling, `sample_size` cap |
| NaN/inf fitness or hook delta corrupting acceptance | Tampering | Reject non-finite gains; final full re-evaluation (D-03); engine reverts non-finite results |
| Deserialised checkpoint with extreme config (serde feature) | DoS | Same config validation as above |

## Project Constraints (from CLAUDE.md)

- Never branch from `main` for features; work on `milestone/v3.1.0`; `feat/<issue>` from the milestone branch; PRs target the milestone branch.
- `GITHUB_TOKEN= gh <command>` for GitHub CLI.
- PR gates: `cargo test`, `cargo test --features serde`, `cargo clippy`, zero rustdoc warnings.
- No breaking changes by default: new enum variants, builder methods, defaulted trait methods, `Option` fields are fine (this phase's `requires_permutation`/`is_permutation_encoding` are defaulted).
- WASM mandatory: no unconditional `Instant::now()`/`.elapsed()`; rayon only behind `all(not(target_arch = "wasm32"), feature = "parallel")`; run `cargo check --target wasm32-unknown-unknown` (see Pitfall 11 for the working toolchain); new dependencies must support wasm (none added).
- Performance: in-place mutation via `dna_mut()`, `with_capacity` in hot paths, no `dna().to_vec()` per neighbour.
- Observability must not be bypassed; the `GaObserver` notification points stay; new stats field must be emitted by observers.
- Code style: enum + factory pattern for operators; each operator in its own file under `src/operations/<type>/`; `target="ga_events"` in log macros; errors as `GaError` variants; tests in-file or `tests/`.
- Tool discipline: do not re-read files unnecessarily.
- Mandatory GitHub issue sync after plan-phase (update-issue.sh) and close issues after verify (#296, #153) per `~/.claude/CLAUDE.md`; when closing #153 add the explanatory comment from D-11.
- MSRV 1.81.0: avoid `is_none_or`, `is_sorted`, `is_multiple_of`.

## Documentation deliverables (PLS-07)
- `docs/memetic.md` full rewrite: overview, trait/context (incl. new `penalties_active`, delta counter), built-in `HillClimbingConfig`, `PermutationHillClimbing` and `SimulatedAnnealing` (config tables, neighbourhood and acceptance semantics, `Mixed` definitions, T0 calibration and cooling formulas), delta hook contract (exact `Swap`/`Insert`/`Reverse` semantics, sign, `None`, penalty bypass, final re-evaluation), `build()` guard, stats incl. `delta_evaluations`, TSP example walkthrough. The current file documents only the generic trait and `HillClimbingConfig` (205 lines, read this session).
- `docs/examples.md` table (+ run command list near line 501), `README.md` examples table (line ~585), `CHANGELOG.md` "Added - Permutation local search (GitHub #296, #153, Phase 89)" under `[3.1.0] - Unreleased`, and `docs/benchmarks.md` if it lists benches.

## Sources

### Primary (HIGH confidence)
- Source files read this session: `src/operations/local_search.rs`, `local_search/adapter.rs`, `local_search/context.rs`, `src/engines/ga/memetic.rs` (lines 1-420), `src/traits/operators.rs` (270-418), `src/traits/operator_compat.rs`, `src/validators/generic_validator.rs` (190-304), `src/engines/ga/mod.rs` (830-875, 1280-1320), `src/types/chromosomes/unique.rs`, `src/types/genotypes/unique.rs`, `src/stats.rs` (30-110), `src/configuration.rs` (300-360), `Cargo.toml`, `benches/aos.rs`, `examples/memetic_nqueens.rs`, `examples/job_scheduling.rs`, `docs/memetic.md`, tests harness files, `.github/workflows/examples-smoke.yml`.
- `.planning/phases/89-.../89-CONTEXT.md`, `.planning/ROADMAP.md` (Milestone Notes), `.planning/REQUIREMENTS.md` (PLS), `.planning/research/{FEATURES,ARCHITECTURE,PITFALLS}.md`.
- GitHub issues #296 and #153 bodies (via `gh issue view`).
- Local experiments this session: plain-GA circle-TSP baseline (scratch crate), wasm32 check with rustup toolchain.

### Secondary (MEDIUM confidence)
- Literature-range SA parameters as summarised in `.planning/research/FEATURES.md` (Johnson et al. 1989, Ben-Ameur 2004, moptipy, ParadisEO `moSA`) - not re-fetched this session.

### Tertiary (LOW confidence)
- Suggested default numeric budgets (A3, A4): to be tuned by the benchmark.

## Metadata

**Confidence breakdown:**
- Standard stack: HIGH - no new dependencies; versions read from Cargo.toml.
- Architecture: HIGH - every integration point read in current working-tree state.
- Pitfalls: HIGH for integration/sign/validity pitfalls (verified in code + PITFALLS.md); MEDIUM for parameter defaults.

**Research date:** 2026-12-14
**Valid until:** 2027-01-13 (stable internal codebase; revisit if Phase 88 follow-up edits `memetic.rs`)
