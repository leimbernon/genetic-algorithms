# Phase 87: Pluggable Local Search Foundation - Pattern Map

**Mapped:** 2026-12-11
**Files analyzed:** 17 new/modified
**Analogs found:** 16 / 17
(All analog paths verified git-tracked; no gitignored mirrors involved.)

## File Classification

| New/Modified File | Role | Data Flow | Closest Analog | Match |
|---|---|---|---|---|
| `src/engines/ga/memetic.rs` (new) | service (step module) | batch / transform (parallel per-candidate) | `src/engines/ga/cache.rs`, `adaptive.rs`, `batch.rs` | role-match |
| `src/engines/ga/mod.rs` (mod) | engine | request-response | self (`with_local_search` ~:1234, `build()` ~:837-879, penalty blocks, memetic blocks) | exact |
| `src/traits/operators.rs` (mod: `ChromosomeLocalSearch<U>`) | trait | request-response | `LocalSearchOperator` same file :268-281 | exact |
| `src/traits.rs` (mod) | config (re-exports) | n/a | its own `pub use operators::{...}` | exact |
| `src/operations/local_search/context.rs` (new) | model | n/a | `HillClimbingConfig` / `LocalSearchApplicationStrategy` in `src/operations/local_search.rs` | role-match |
| `src/operations/local_search/adapter.rs` (new) | adapter | transform | `impl LocalSearchOperator for LocalSearch` `src/operations/local_search.rs:~30-47` | exact |
| `src/operations/local_search.rs` / `src/operations.rs` (mod) | config (module wiring) | n/a | `operations.rs:35-38` `pub use local_search::{...}` | exact |
| `src/rng.rs` (mod: `make_rng_stream`) | utility | transform | `make_rng` in same file | role-match |
| `src/constraints.rs` (mod: `penalty_amount`, `combine_penalty`) | utility | transform | `apply_static_penalty` / `apply_dynamic_penalty` :100-145 | exact |
| `src/validators/generic_validator.rs` (mod: `local_search_check`) | validator | request-response | `operator_compat_check` :200-221 | exact |
| `tests/test_local_search_baseline.rs` (new) | test | batch | `tests/test_f64_fingerprint.rs` | exact |
| `tests/test_local_search_determinism.rs` (new) | test | batch | `tests/test_f64_fingerprint.rs` (single `#[test]`, isolated binary) | role-match |
| `tests/operations/test_local_search.rs` (new) + `tests/test_operations.rs` | test | request-response | existing `mod operations { ... }` entries | exact |
| `tests/engines/local_search.rs` (mod) | test | request-response | self (`make_ga()` helper) | exact |
| `src/engines/ga/memetic.rs` inline `#[cfg(test)]` | test | batch | CLAUDE.md "tests in same file" | partial |
| `examples/memetic_nqueens.rs` (new) + `Cargo.toml` `[[example]]` | example | batch | `examples/job_scheduling.rs`, `examples/memetic_rastrigin.rs` | role-match |
| docs: `docs/memetic.md`, `src/constraints.rs` docs, `src/engines/ga/mod.rs:61`, CHANGELOG, README | docs | n/a | existing CHANGELOG "fixed/changed" entries | role-match |

## Pattern Assignments

### `src/engines/ga/memetic.rs` (step module, batch)

**Analog:** `src/engines/ga/cache.rs` (also `adaptive.rs`, `aos.rs`, `batch.rs`)

**Header and imports** (cache.rs:1-4):
```rust
//! Extracted from src/engines/ga.rs in phase 69-04 — fitness cache helpers (D-07 snapshot/delta).

use super::*;
```
Add `mod memetic;` in `mod.rs` next to the other step modules. Functions are `pub(crate)`, return `Result<_, GaError>`, and map errors with `GaError::InternalError(...)` (cache.rs:14-20).

**Core pattern:** extract the duplicated blocks verbatim first (`mod.rs:1635-1739` and `:2874-2978`), then refactor to clone-and-merge. See RESEARCH Pattern 3 (skeleton, ordered `into_par_iter().map().collect()` then a sequential reduce, first error by candidate index). Rayon uses the canonical gate:
```rust
#[cfg(all(not(target_arch = "wasm32"), feature = "parallel"))]
let results: Vec<_> = selected.into_par_iter().map(work).collect();
#[cfg(any(target_arch = "wasm32", not(feature = "parallel")))]
let results: Vec<_> = selected.into_iter().map(work).collect();
```
**Deadline:** RESEARCH Pattern 4 (`try_from_secs_f64` + `checked_add`, cfg-gated, `None` on wasm32).
**Errors:** return the operator's `GaError` unchanged. Replace the `.expect(...)` at `mod.rs:1702`/`:2941` with `GaError::ConfigurationError`. Remove `let _ =` at `:1714`/`:2953`.

---

### `src/engines/ga/mod.rs` (engine)

**Analog:** itself.
- **New builder `with_local_search_operator`:** copy `with_local_search` (~:1234-1240):
  `self.configuration.local_search_configuration.get_or_insert_with(LocalSearchConfiguration::default)...` then `self.local_search_operator = Some(op); self`.
- **New fields** (`local_search_operator`, `raw_fitness_fn`): add to the single `Ga { .. }` literal in `Default` (near `aos_mutation: None`, ~:462).
- **`build()`:** call `local_search_check::<U>` right after `operator_compat_check::<U>` (~:837). Set `self.raw_fitness_fn = self.fitness_fn.clone()` BEFORE the cache wrap at :871-879.
- **Three penalty sites** (`:1595-1633`, `:2834-2872`, `apply_penalty_to_chromosomes` `:2332-2415`): replace `c.set_fitness(c.fitness() + ...)` with `combine_penalty(...)` (D-02). Offspring sites pass `age`; the population site passes `generation`.
- **Checkpoint resume** (`:1325-1336`, `:2569-2580`): `self.configuration = ckpt.configuration;` drops the builder's `local_search_configuration`. Preserve it like the other builder operators (RESEARCH Pitfall 11).
- Fix the doc type at `:61`.

---

### `src/traits/operators.rs` (trait)

**Analog:** `LocalSearchOperator` (lines 268-281):
```rust
fn improve<U>(&self, individual: &mut U, fitness_fn: &dyn Fn(&[U::Gene]) -> f64) -> Result<usize, GaError>
where U: LinearChromosome + Send + Sync + 'static + Clone;
```
The new trait is object-safe, not generic per method:
```rust
pub trait ChromosomeLocalSearch<U: LinearChromosome>: Send + Sync {
    fn improve(&self, individual: &mut U,
        fitness_fn: &(dyn Fn(&[U::Gene]) -> f64 + Sync),
        ctx: &mut LocalSearchContext<'_>) -> Result<usize, GaError>;
}
```
Re-export through the `pub use operators::{...}` list in `src/traits.rs`. Add compile-time `_assert_object_safe` and `Send + Sync` checks in tests.

---

### `src/operations/local_search/context.rs` and `adapter.rs`

**Analog:** `src/operations/local_search.rs` (enum `LocalSearch` impl, lines ~30-47):
```rust
impl LocalSearchOperator for LocalSearch {
    fn improve<U>(&self, individual: &mut U, fitness_fn: &dyn Fn(&[U::Gene]) -> f64) -> Result<usize, GaError>
    where U: LinearChromosome + Send + Sync + 'static + Clone {
        match self { LocalSearch::HillClimbing => HillClimbingConfig::default().improve(individual, fitness_fn) }
    }
}
```
Adapters are three distinct concrete self types (`LocalSearch`, `HillClimbingConfig`, `LegacyLocalSearch<T>`), never a blanket impl. `LocalSearchContext` is `#[non_exhaustive]` with `new()`, `is_better`, `expired` (full code in RESEARCH Pattern 1). Wire `pub mod context; pub mod adapter;` into `local_search.rs`. Extend `src/operations.rs:35-38`. Existing imports in `local_search.rs`: `crate::error::GaError`, `crate::traits::{LinearChromosome, LocalSearchOperator}`, `rand::Rng`, `std::borrow::Cow`.
**Safe HillClimbing:** RESEARCH Pattern 8 (downcast the individual, `narrow_keep_finite` from `src/operations/narrowing.rs:33-49` for f32). Leave the legacy `impl LocalSearchOperator for HillClimbingConfig` untouched.

---

### `src/rng.rs` (`make_rng_stream`)

**Analog:** `make_rng` in the same file. Imports already present: `rand::rngs::SmallRng; rand::SeedableRng;`. Must not touch `SEED`/`COUNTER`. Implementation: RESEARCH Pattern 9 (three-step splitmix64 chain). Document that `SmallRng` is non-portable between 32 and 64-bit targets. Add a doctest in the style of the module-level example.

---

### `src/constraints.rs` (penalty helper)

**Analog:** lines 100-145:
```rust
pub fn apply_static_penalty(fitness: f64, total_violation: f64, coefficient: f64) -> f64 {
    fitness + coefficient * total_violation
}
pub fn apply_dynamic_penalty(fitness, total_violation, generation: usize, c, alpha, beta) -> f64 { ... }
```
Keep both public functions and their doctests byte-identical. Add `pub(crate) fn penalty_amount(...)` and `pub(crate) fn combine_penalty(fitness, amount, ps)` (`Maximization` subtracts; others add). Fix the module and `PenaltyStrategy` docs that say the penalty is "added" for every direction.

---

### `src/validators/generic_validator.rs` (`local_search_check`)

**Analog:** `operator_compat_check` (lines 200-221):
```rust
pub fn operator_compat_check<U>(configuration: &GaConfiguration) -> Result<(), GaError>
where U: LinearChromosome + OperatorCompat + Send + Sync + 'static + Clone,
{
    if let Some(valid) = U::valid_crossovers() {
        if !valid.contains(&configuration.crossover_configuration.method) {
            return Err(GaError::ConfigurationError(format!(
                "Crossover::{:?} is not valid for this chromosome type. Valid crossovers: {:?}", ...
```
Use `GaError::ConfigurationError(format!(..., std::any::type_name::<U>()))`. The `TypeId::of::<U>()` check against `Range<f64>`/`Range<f32>` is in RESEARCH Pattern 7. Keep "HillClimbing" in the message text, because the test `test_hill_climbing_unsupported_type` asserts on it. Structure the `match ls.method` so Phase 89 can add arms.

---

### `tests/test_local_search_baseline.rs` and `tests/test_local_search_determinism.rs`

**Analog:** `tests/test_f64_fingerprint.rs`. Key conventions (header lines 1-50):
- Dedicated binary with a single `#[test]`, because `src/rng.rs` globals race.
- Capture mode via env var (`GA_F64_FINGERPRINT_CAPTURE=1 ... -- --nocapture`) that prints tuples and panics.
- Pinned `to_bits()` table and a platform pin that prints SKIPPED elsewhere.
- Imports: `genetic_algorithms::chromosomes::Range as RangeChromosome`, `genetic_algorithms::configuration::ProblemSolving`, `genetic_algorithms::genotypes::Range as RangeGenotype`.
Run `Ga` inside a 1-thread rayon pool, with every `rayon::` reference behind `#[cfg(feature = "parallel")]`. The baseline file must be committed BEFORE the first `src/` edit. Do not use `#[ignore]`.

---

### `tests/operations/test_local_search.rs`

Declare it in `tests/test_operations.rs` inside `mod operations { ... }`, alphabetically after `test_f32_coverage` and before `test_mutation`. Verify with `cargo test --test test_operations -- --list | grep local_search`.

### `tests/engines/local_search.rs`

Existing `make_ga()` helper sets `with_fitness_fn`. Add build()-error tests (HillClimbing on `Binary`, no fitness function), the revert test, and the Maximization penalty tests. Existing penalty tests use only Minimization (`tests/test_constraints.rs`).

---

### `examples/memetic_nqueens.rs` (+ `Cargo.toml`)

**Analogs:** `examples/job_scheduling.rs` (`UniqueChromosome<i32>` permutation setup, Order crossover, PermutationInsert mutation, `/*! ... */` header with Problem / Representation / Operators / Features sections) and `examples/memetic_rastrigin.rs` (memetic config). `Cargo.toml` already has `[[example]] name = "memetic_rastrigin"` at ~:155. Add a matching entry. Run plain GA and memetic GA with the same seed and generations, then print both results (D-09).

## Shared Patterns

### Error handling
**Source:** `src/error.rs` (`GaError`: `ConfigurationError`, `InternalError`, `LocalSearchError`)
**Apply to:** `memetic.rs`, `validators`, `adapter.rs`, `mod.rs`. Propagate the operator's `GaError` with `?`, never `let _ =` or `.expect`.

### WASM and rayon gate
**Source:** CLAUDE.md canonical combined gate (shown above). `Instant::now()` only inside `#[cfg(not(target_arch = "wasm32"))]`. MSRV 1.81 (no `is_none_or`, `is_sorted`). Run `cargo check --target wasm32-unknown-unknown`, `cargo test --no-default-features`, and `cargo test --features serde`.

### Penalised fitness
**Source:** the new `constraints.rs` helper. **Apply to:** init population, both offspring blocks, and the LS wrapper. Pass `age` (not `i`) and the same `penalty_coefficient` bootstrap as the offspring block. When there are no constraint functions or the strategy is `None`, pass the raw fitness function.

### Observability
Do not remove or bypass observer notification points in the two run loops while extracting.

## No Analog Found

| File | Role | Reason |
|---|---|---|
| Keyed per-candidate RNG derivation (inside `make_rng_stream`) | utility | Only global-counter `make_rng` exists. Use the RESEARCH Pattern 9 design. |

## Metadata

**Analog search scope:** `src/engines/ga/`, `src/operations/`, `src/traits/`, `src/validators/`, `src/rng.rs`, `src/constraints.rs`, `tests/`, `examples/`
**Files scanned:** about 12 read or sampled. The second page of 87-RESEARCH.md (lines 472-648) was not read. Anything there beyond what is cited here is unmapped.
**Pattern extraction date:** 2026-12-11
