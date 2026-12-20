# Phase 89: Permutation Local Search & TSP Memetic Example - Pattern Map

**Mapped:** 2026-12-14
**Files analyzed:** 22 (7 new source/test/bench/example files, 15 modified)
**Analogs found:** 21 / 22

All analog paths below are git-tracked (verified with `git ls-files`). Line numbers refer to the current working tree (uncommitted Phase 88 edits included).

## File Classification

| New/Modified File | Role | Data Flow | Closest Analog | Match Quality |
|-------------------|------|-----------|----------------|---------------|
| `src/operations/local_search/neighbourhood.rs` (new) | utility | transform | `src/operations/narrowing.rs` (pure helpers) + `context.rs` (`is_better` direction mapping) | role-match |
| `src/operations/local_search/permutation_hill_climbing.rs` (new) | operator | request-response (in-place loop) | `src/operations/local_search/adapter.rs` `impl ChromosomeLocalSearch for HillClimbingConfig` (lines 37-130) | exact |
| `src/operations/local_search/simulated_annealing.rs` (new) | operator | request-response (in-place loop) | same as above, plus `examples/memetic_nqueens.rs` `MinConflictsSwap` (struct-with-config operator) | exact |
| `src/operations/local_search.rs` (mod) | config/enum | transform | itself: enum `LocalSearch` lines 33-61, `factory_with_config` line 206 | exact |
| `src/operations/local_search/adapter.rs` (mod) | adapter | request-response | itself, lines 19-33 and 222-226 | exact |
| `src/operations/local_search/context.rs` (mod) | context | request-response | itself, lines 29-56 | exact |
| `src/operations.rs` (mod, re-exports) | config | n/a | itself, lines 35-38 | exact |
| `src/traits/operators.rs` (mod, `requires_permutation`) | trait | n/a | `OperatorCompat` default methods, `src/traits/operator_compat.rs:74-92` | role-match |
| `src/traits/operator_compat.rs` (mod, `is_permutation_encoding`) | trait | n/a | itself, default methods `valid_crossovers` / `valid_mutations` | exact |
| `src/types/chromosomes/unique.rs` (mod) | model | n/a | itself, `impl OperatorCompat for UniqueChromosome` line 74 | exact |
| `src/validators/generic_validator.rs` (mod, `local_search_check`) | validator | request-response | itself, lines 225-262 | exact |
| `src/engines/ga/mod.rs` (mod, call site ~851-855) | engine | request-response | itself | exact |
| `src/engines/ga/memetic.rs` (mod, `StepContext`, tuple, reduce, Phase 88 fixes) | service | batch (par_iter + sequential reduce) | itself, lines 11-19 and 140-300 | exact |
| `src/stats.rs` (mod, `delta_evaluations`) | model | transform | itself, `LocalSearchStats` lines 40-75 | exact |
| `src/observe/observer/{log,tracing_observer,metrics_observer}.rs` (mod) | observer | event-driven | themselves (`on_local_search`) | exact |
| `tests/operations/test_local_search.rs` (mod) | test | request-response | itself (helper `context()` at line 27, `unique_random_initialization` imports) | exact |
| `tests/engines/test_tsp_memetic.rs` (new) + `tests/test_engines.rs` | test | batch | `tests/engines/test_local_search_stats.rs`, `tests/engines/local_search.rs` | role-match |
| `tests/engines/test_local_search_stats.rs`, `tests/observe/observer/test_local_search.rs` (mod, struct literals) | test | n/a | themselves | exact |
| `benches/local_search.rs` (new) | bench | batch | `benches/aos.rs` | exact |
| `examples/tsp_local_search.rs` (new) | example | batch | `examples/memetic_nqueens.rs` (UniqueChromosome + memetic) and `examples/job_scheduling.rs` | exact |
| `Cargo.toml` (`[[bench]] local_search`, `[[example]] tsp_local_search`) | config | n/a | existing `[[example]] job_scheduling` (required-features = ["logging"]) and `[[bench]] selection` (harness = false) | exact |
| `docs/memetic.md`, `docs/examples.md`, `README.md`, `CHANGELOG.md` | docs | n/a | existing `docs/memetic.md` | exact |

## Pattern Assignments

### `src/operations/local_search/permutation_hill_climbing.rs` and `simulated_annealing.rs` (operator, in-place search loop)

**Analog:** `src/operations/local_search/adapter.rs` (`impl ChromosomeLocalSearch<U> for HillClimbingConfig`, lines 37-130). The new files sit beside `adapter.rs` and `context.rs`. Do NOT create `local_search/mod.rs` (E0761); declare `pub mod neighbourhood; pub mod permutation_hill_climbing; pub mod simulated_annealing;` in `src/operations/local_search.rs` next to lines 7-8.

**Imports pattern** (adapter.rs lines 7-14):
```rust
use super::{HillClimbingConfig, LocalSearch, LocalSearchContext};
use crate::configuration::LocalSearchConfiguration;
use crate::error::GaError;
use crate::traits::{ChromosomeLocalSearch, LinearChromosome, LocalSearchOperator};
use rand::Rng;
```

**Trait impl signature + context-aware loop** (adapter.rs lines 37-75):
```rust
impl<U: LinearChromosome> ChromosomeLocalSearch<U> for HillClimbingConfig {
    fn improve(
        &self,
        individual: &mut U,
        fitness_fn: &(dyn Fn(&[U::Gene]) -> f64 + Sync),
        ctx: &mut LocalSearchContext<'_>,
    ) -> Result<usize, GaError> {
        ...
        for iter in 0..max_iter {
            // Periodic deadline check (avoid calling expired() every iteration)
            if iter % 8 == 0 && ctx.expired() {
                break;
            }
            let dim = individual.dna().len();
            if dim == 0 { break; }
            let j = ctx.rng.random_range(0..dim);
```

**Evaluate / accept / revert pattern** (adapter.rs lines 105-120): evaluate with `fitness_fn(individual.dna())`, accept with `ctx.is_better(new, individual.fitness())` then `individual.set_fitness(new)`, else undo in place. New operators do the same but with `apply`/`undo` on `individual.dna_mut()` and whole-gene `swap`/`rotate`/`reverse` only (never touch `.value` or clone one gene over another; uniqueness is by gene id).

**Struct-with-config operator + `Arc` registration pattern** (examples/memetic_nqueens.rs lines 66-90): `struct MinConflictsSwap { max_swaps: usize }` with `impl ChromosomeLocalSearch<UniqueChromosome<i32>> for ...`; loop starts with `if ctx.expired() { break; }`, `if n < 2 { break; }` (tiny-n guard to copy), all randomness from `ctx.rng`. Hook-carrying structs (`PermutationHillClimbing<G> { config, delta: Option<Arc<dyn MoveDelta<G>>> }`) are registered via `Ga::with_local_search_operator(Arc<dyn ChromosomeLocalSearch<U>>)`.

**Direction helper:** copy the match from `context.rs` lines 64-69, but return a signed magnitude (`gain()` in RESEARCH Code Examples):
```rust
match self.problem_solving {
    ProblemSolving::Minimization | ProblemSolving::FixedFitness => candidate < current,
    ProblemSolving::Maximization => candidate > current,
}
```

**New in this phase (no analog):** the `requires_permutation(&self) -> bool { true }` override on config structs and hook structs; D-03 final full re-evaluation + `set_fitness`; `ctx.count_delta_evaluations(n)`; `ctx.penalties_active()` check before using the hook.

---

### `src/operations/local_search.rs` (enum + factory)

**Analog:** itself.

Current module header (lines 7-9) and enum (lines 33-35, `#[derive(Copy, Clone, Debug, PartialEq)]` + `cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))`, single unit variant `HillClimbing`). Add `PermutationHillClimbing(PermutationHillClimbingConfig)` and `SimulatedAnnealing(SimulatedAnnealingConfig)`; configs derive `Copy, Clone, Debug, PartialEq` plus the same serde `cfg_attr`.

Exhaustive matches that force arms (no wildcard): `LocalSearchOperator::improve` at line 61 (`LocalSearch::HillClimbing => {`) and `factory_with_config` at line 206 (`LocalSearch::HillClimbing => config,`). New variants: legacy `improve` returns `Err(GaError::LocalSearchError(..))`, `factory_with_config` returns `config` unchanged.

---

### `src/operations/local_search/adapter.rs` (dispatch)

**Analog:** itself.

Enum impl to dispatch per variant (lines 19-33; currently always forwards to `HillClimbingConfig::default()`):
```rust
impl<U: LinearChromosome> ChromosomeLocalSearch<U> for LocalSearch {
    fn improve(&self, individual: &mut U, fitness_fn: ..., ctx: ...) -> Result<usize, GaError> {
        <HillClimbingConfig as ChromosomeLocalSearch<U>>::improve(
            &HillClimbingConfig::default(), individual, fitness_fn, ctx)
    }
}
```
Replace with a `match self` forwarding each variant to its config; also override `requires_permutation` by variant.

`built_in_operator` (lines 222-226), to become a `match &self.method`:
```rust
impl LocalSearchConfiguration {
    pub(crate) fn built_in_operator<U: LinearChromosome>(&self) -> &dyn ChromosomeLocalSearch<U> {
        &self.hill_climbing
    }
}
```

---

### `src/operations/local_search/context.rs` (penalties flag + delta counter)

**Analog:** itself.

Struct is already `#[non_exhaustive]` (lines 29-40), so adding fields is additive. Keep `new` at 4 args (lines 44-56) so existing tests/doc examples compile; default the new fields in `new`:
```rust
#[derive(Debug)]
#[non_exhaustive]
pub struct LocalSearchContext<'a> {
    pub rng: &'a mut SmallRng,
    pub generation: usize,
    pub deadline: Option<Instant>,
    pub problem_solving: ProblemSolving,
}
```
Add `penalties_active: bool` (public reader `penalties_active()`; set by engine through a `pub(crate)` setter) and `delta_evaluations: u64` with `count_delta_evaluations(n)` and a reader. `expired()` (lines 76-85) is the wasm-safe deadline poll to reuse; never call `Instant::now()` in new code.

---

### `src/validators/generic_validator.rs::local_search_check` (validator)

**Analog:** itself, lines 225-262.

Existing signature and no-wildcard match (to change `has_custom_operator: bool` into `Option<&dyn ChromosomeLocalSearch<U>>` and add `OperatorCompat` bound):
```rust
pub fn local_search_check<U>(
    configuration: &GaConfiguration,
    has_custom_operator: bool,
    has_fitness_fn: bool,
) -> Result<(), GaError>
where
    U: LinearChromosome + 'static,
{
    let Some(local_search) = configuration.local_search_configuration.as_ref() else { return Ok(()); };
    if !has_fitness_fn { return Err(GaError::ConfigurationError("Local search needs a fitness function: ...".to_string())); }
    if has_custom_operator { return Ok(()); }
    match local_search.method {
        crate::operations::local_search::LocalSearch::HillClimbing => {
            if !crate::operations::local_search::HillClimbingConfig::supports::<U>() {
                return Err(GaError::ConfigurationError(format!(
                    "LocalSearch::HillClimbing supports {} chromosomes only, not {}. Register your own operator with with_local_search_operator.",
                    crate::operations::local_search::adapter::HILL_CLIMBING_TYPES,
                    std::any::type_name::<U>()
                )));
            }
        }
    }
    Ok(())
}
```
New behaviour: if a custom operator is present, only check `op.requires_permutation() && !U::is_permutation_encoding()`; else the new arms `PermutationHillClimbing(_) | SimulatedAnnealing(_)` do the same check. Error text uses `std::any::type_name::<U>()` and points to `UniqueChromosome`. Update the doc comment at lines 225-231 (custom operators are now checked when they opt in). Call site: `src/engines/ga/mod.rs` ~851-855 (pass `self.local_search_operator.as_deref()`).

---

### `src/traits/operator_compat.rs` and `src/traits/operators.rs` (default trait methods)

**Analog:** `OperatorCompat` default-method style (operator_compat.rs lines 74-92):
```rust
pub trait OperatorCompat {
    fn valid_crossovers() -> Option<&'static [Crossover]> { None }
    fn valid_mutations() -> Option<&'static [Mutation]> { None }
}
```
Add `fn is_permutation_encoding() -> bool { false }` with the same doc style. Override to `true` in `src/types/chromosomes/unique.rs` inside `impl<T: Sync + Send + Clone + Default + Debug + 'static> OperatorCompat for UniqueChromosome<T>` (line 74). Leave `MultiUniqueChromosome` untouched (verify its impl at multi_unique.rs:187 does not override).

`ChromosomeLocalSearch` (operators.rs ~405-418) currently has only `improve`; append `fn requires_permutation(&self) -> bool { false }` with rustdoc.

---

### `src/engines/ga/memetic.rs::refine_offspring` (service, batch)

**Analog:** itself.

`StepContext` (lines 11-19) gets `penalised: bool`. Context construction (lines ~155-165) sets the flag. The per-candidate tuple (line 155 closure return `(usize, Result<Option<U>, GaError>, u64, u64, f64)` and alias `RefineResult<U>`) grows by one `u64` for delta evaluations read from `ctx` after `improve`. Sequential reduce (lines ~232-262) sums it into `LocalSearchStats.delta_evaluations`; the final struct literal (lines ~290-297) adds the field.

Counting wrapper to leave as is (full evaluations only):
```rust
let evaluations = AtomicU64::new(0);
let counting_fn = |dna: &[U::Gene]| {
    evaluations.fetch_add(1, Ordering::Relaxed);
    fitness_fn(dna)
};
```

Phase 88 defects to fix in the same function: (1) line 153 `let start = Instant::now();` needs `#[cfg(not(target_arch = "wasm32"))]` gating (and `elapsed = 0.0` on wasm, matching the file's existing wasm-gated imports at lines 7-8); (2) the reduce arm `Ok(Some(individual)) => { total_improved += 1; ...}` counts equal-fitness results; count only when per-candidate `delta > 0.0`. Rayon gate to keep: `#[cfg(all(not(target_arch = "wasm32"), feature = "parallel"))] ... par_iter()` with the `any(...)` twin.

---

### `src/stats.rs` + observers (`delta_evaluations`)

**Analog:** `LocalSearchStats` fields (stats.rs lines 40-75), each as:
```rust
/// ...
#[cfg_attr(feature = "serde", serde(default))]
pub evaluations: u64,
```
Add `delta_evaluations: u64` identically and update the doc example literal at stats.rs ~43-52. Struct literals without `..Default::default()` that must gain the field: `tests/observe/observer/test_local_search.rs` (7 sites), `tests/engines/test_local_search_stats.rs` (:53, :102), `src/engines/ga/memetic.rs` (~290).

Observer emission, copy each style:
- Log (`src/observe/observer/log.rs` lines 140-152): extend the format string with `delta_evaluations={}` and the arg `stats.delta_evaluations`.
- Metrics (`metrics_observer.rs` lines 139-152): add
  ```rust
  metrics::counter!("ga.local_search.delta_evaluations", "run_id" => self.run_id)
      .increment(stats.delta_evaluations);
  ```
- Tracing (`tracing_observer.rs` lines 249-263): add the field beside `evaluations` in the event.

---

### `benches/local_search.rs` (bench)

**Analog:** `benches/aos.rs`.

Header/imports style (lines 1-20) and module-per-case layout (lines 38+), ending with (lines 101-103):
```rust
mod aos {
    use super::*;
    #[divan::bench]
    fn name(bencher: divan::Bencher) { bencher.bench(|| { let _ = ga.run(); }); }
}

fn main() {
    divan::main();
}
```
Use consts at the top (`const POPULATION_SIZE`, `MAX_GENERATIONS`), one bench module each for plain GA / HC / SA+delta hook. Cargo.toml entry copies the `[[bench]] name = "selection" harness = false` form (Cargo.toml lines 65-67); no `required-features` (gate: `cargo bench --bench local_search --no-run`).

---

### `examples/tsp_local_search.rs` (example)

**Analog:** `examples/memetic_nqueens.rs` (UniqueChromosome memetic), conventions:
- Module doc `/*! # ... ## Problem ## Representation ## Notes ## Run ```sh cargo run --example ... ``` */` (lines 1-47).
- Seeded determinism: `pin_rayon_to_one_thread()` under `#[cfg(all(not(target_arch = "wasm32"), feature = "parallel"))]` (lines 49-56).
- Imports (lines 58-76):
```rust
use genetic_algorithms::chromosomes::UniqueChromosome;
use genetic_algorithms::configuration::{LocalSearchConfiguration, ProblemSolving};
use genetic_algorithms::ga::Ga;
use genetic_algorithms::genotypes::UniqueGenotype;
use genetic_algorithms::initializers::unique_random_initialization;
use genetic_algorithms::operations::{Crossover, LocalSearch, LocalSearchApplicationStrategy, LocalSearchMode, Mutation, Selection, Survivor, ...};
use genetic_algorithms::traits::{ChromosomeT, ConfigurationT, CrossoverConfig, ElitismConfig, LocalSearchConfig, MutationConfig, SelectionConfig, StoppingConfig};
use std::sync::Arc;
```
- Builder wiring: `Ga::<UniqueChromosome<i32>>::new().with_initialization_fn(move |_n, _| unique_random_initialization(&alphabet)).with_crossover_method(Crossover::Order).with_mutation_method(Mutation::Inversion)...`. Careful: `with_local_search_configuration` REPLACES the whole config including `method`; call it before `with_local_search(method)` (ga/mod.rs:1265-1271 vs 693-696). Operators with hooks go in via `.with_local_search_operator(Arc::new(...))`.
- Fitness style: plain `fn nqueens_fitness(dna: &[UniqueGenotype<i32>]) -> f64`; TSP version computes cyclic tour length and the circle optimum `n * 2 * sin(PI/n)`.
- Cargo.toml: `[[example]] name = "tsp_local_search" required-features = ["logging"]` copying the `job_scheduling` entry (Cargo.toml ~lines 172-174). Optionally add to `.github/workflows/examples-smoke.yml` matrix.
- The 2-opt delta hook must return `Some(0.0)` for `Reverse(0, n-1)` and `None` for `Swap`/`Insert` (RESEARCH Pitfall 4).

---

### `tests/operations/test_local_search.rs` and `tests/engines/test_tsp_memetic.rs` (tests)

**Analog (operator tests):** `tests/operations/test_local_search.rs`, already wired at `tests/test_operations.rs:21`. Reuse the helper (lines 27-33):
```rust
fn context<'a>(rng: &'a mut rand::rngs::SmallRng, deadline: Option<Instant>, problem_solving: ProblemSolving) -> LocalSearchContext<'a> {
    LocalSearchContext::new(rng, 0, deadline, problem_solving)
}
```
Imports at lines 3-22 already cover `UniqueChromosome`, `UniqueGenotype`, `unique_random_initialization`, `ChromosomeLocalSearch`, atomics, `Arc`. Rejection-at-build style: see `hill_climbing_rejects_other_types` (line 612) for the `ConfigurationError` assertion shape. Property tests are seeded loops via `rng::make_rng()` (no proptest).

**Analog (engine test):** `tests/engines/test_local_search_stats.rs` and `tests/engines/local_search.rs` for Ga + memetic build and stats assertions. New file `tests/engines/test_tsp_memetic.rs` must be declared as `mod test_tsp_memetic;` inside the `mod engines { ... }` block in `tests/test_engines.rs` (alongside line 7 `mod test_local_search_stats;`). Use the 10-attempt retry loop from D-14.

---

## Shared Patterns

### Randomness and determinism
**Source:** `src/engines/ga/memetic.rs` lines ~155-165 (`crate::rng::make_rng_stream(step.rng_seed, generation, idx)`); operators draw only from `ctx.rng`.
**Apply to:** both new operators, the T0 calibration, the scan-order logic. Never call `rng::make_rng()` inside an operator.

### Deadline polling
**Source:** `adapter.rs` line 66 (`if iter % 8 == 0 && ctx.expired() { break; }`) and `context.rs` lines 76-85.
**Apply to:** the HC move loop, SA loop, calibration loop. No `Instant::now()` in new code (WASM).

### Revert-worse and stale-fitness contract
**Source:** `memetic.rs` lines ~177-190 (`debug_assert!(fitness_is_current(...))`, then `reverted = !finite || ctx.is_better(original_fitness, individual.fitness())`).
**Apply to:** both operators: always `set_fitness` with a value matching the final DNA (D-03 final full re-evaluation when a hook was used).

### Tiny-n guards
**Source:** `examples/memetic_nqueens.rs` (`if n < 2 { break; }`).
**Apply to:** HC and SA return `Ok(0)` for n < 2; TwoOpt generates nothing for n < 3.

### ConfigurationError message style
**Source:** `generic_validator.rs` HillClimbing arm: names the type with `std::any::type_name::<U>()` and points to the remedy.
**Apply to:** the new permutation guard.

### Additive-only API
**Source:** `OperatorCompat` default methods; `#[non_exhaustive]` `LocalSearchContext`; `#[serde(default)]` stats fields.
**Apply to:** all new trait methods, context fields and stats fields.

### Re-exports
**Source:** `src/operations.rs` lines 35-38 (re-exports `factory, factory_with_config, HillClimbingConfig, LegacyLocalSearch, LocalSearch, LocalSearchApplicationStrategy, LocalSearchContext, LocalSearchMode`).
**Apply to:** add `PermutationHillClimbing`, `PermutationHillClimbingConfig`, `SimulatedAnnealing`, `SimulatedAnnealingConfig`, `PermutationMove`, `MoveDelta`, neighbourhood/acceptance config enums.

### Compile gate commands
`cargo test`, `cargo test --features serde`, `cargo clippy`, `cargo doc --no-deps`, `cargo bench --bench local_search --no-run`, and the wasm check using the rustup toolchain (RESEARCH Pitfall 11). MSRV 1.81: avoid `is_none_or`, `is_sorted`, `is_multiple_of`.

## No Analog Found

| File / piece | Role | Data Flow | Reason |
|------|------|-----------|--------|
| `neighbourhood.rs` move apply/undo, linear move decoding, coprime-stride scan | utility | transform | No existing pure move-generation helpers; use RESEARCH Patterns 1-2 and "Move apply/undo" code example |
| `MoveDelta<G>` hook trait (+ closure blanket impl) | trait | request-response | No existing user-supplied delta/hook trait; the closest style is `ChromosomeLocalSearch` (Send + Sync, object-safe) |
| SA T0 calibration / cooling schedule | operator | transform | No existing annealing code; use RESEARCH Pattern 4 |
| Circle-TSP instance and 2-opt delta | example/bench | transform | New; formulas in RESEARCH Code Examples |

## Metadata

**Analog search scope:** `src/operations/`, `src/operations/local_search/`, `src/engines/ga/`, `src/traits/`, `src/validators/`, `src/observe/observer/`, `src/stats.rs`, `benches/`, `examples/`, `tests/operations/`, `tests/engines/`, `Cargo.toml`.
**Files scanned:** ~20 read or sectioned; tracked-source gate verified for `src/operations/local_search*`, `src/engines/ga/memetic.rs`, `benches/aos.rs`, `examples/memetic_nqueens.rs`, `tests/engines/*`, `tests/operations/test_local_search.rs`.
**Pattern extraction date:** 2026-12-14
