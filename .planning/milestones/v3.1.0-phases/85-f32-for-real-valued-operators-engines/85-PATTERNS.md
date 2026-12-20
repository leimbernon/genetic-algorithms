# Phase 85: f32 for Real-Valued Operators & Engines - Pattern Map

**Mapped:** 2026-12-10
**Files analyzed:** 22 (new/modified)
**Analogs found:** 22 / 22 (all tracked in git)

## File Classification

| New/Modified File | Role | Data Flow | Closest Analog | Match |
|---|---|---|---|---|
| `src/traits/real_gene.rs` (MOD: f32 impls, module doc, `narrow_f32`) | gene trait impl | transform | same file, `Range<f64>` / `MultiRangeGenotype<f64>` impls (L54-96) | exact |
| `src/operations/narrowing.rs` (NEW, `pub(crate)`) | utility | transform | `try_type!` `dyn Any` downcast in `src/operations/crossover.rs` (L79-82) | role-match |
| `src/operations.rs` (MOD: `mod narrowing;`) | module decl | n/a | `pub mod ...;` list at L27-32 | exact |
| `src/operations/mutation/{gaussian,cauchy,levy_flight,uniform,polynomial,non_uniform,differential,self_adaptive_gaussian}.rs` (MOD: guard at final write) | operator | transform | `gaussian.rs` L57-68 | exact |
| `src/operations/crossover/{sbx,arithmetic,blend_alpha,undx,spx,pcx}.rs` (MOD: guard at final write) | operator | transform | `sbx.rs` L85-100 | exact |
| `src/traits/real_gene.rs` docs + `docs/traits.md` (NEW RealGene section), `docs/{engines,pso,cma,eda}.md` | docs | n/a | existing doc sections | partial |
| `tests/operations/test_f64_fingerprint.rs` (NEW, Wave 0) | test | transform | `tests/operations/test_mutation_differential.rs` | role-match |
| `tests/operations/test_f32_coverage.rs` + bounds (NEW) | test | request-response | `tests/operations/test_mutation_differential.rs` (`make_f32_population`, L9-24) | role-match |
| `tests/traits/test_real_gene_f32.rs` (NEW) | test | transform | `tests/traits/test_operator_compat.rs` (aggregator `tests/test_traits.rs`) | role-match |
| `tests/engines/test_f32_engines.rs` (NEW) | test | batch | `tests/engines/cma/test_cma.rs` (L1-40 helpers) | exact |
| `tests/observe/test_checkpoint_f32.rs` (NEW, serde) | test | file-I/O | `tests/engines/warm_starting/test_warm_starting.rs` L275-360 | exact |
| `tests/test_{operations,engines,traits,observe}.rs` (MOD: register) | test wiring | n/a | existing `mod` lists | exact |

## Pattern Assignments

### `src/traits/real_gene.rs` (gene trait impl, transform)

**Analog:** same file, f64 impls (L53-96). Imports (L14-15) already include `MultiRangeGenotype, Range, GeneT`.

**f64 impl to mirror** (L54-76):
```rust
impl RealGene for Range<f64> {
    #[inline] fn real_value(&self) -> f64 { self.value }
    #[inline] fn with_real_value(&self, value: f64) -> Self {
        let mut g = self.clone(); g.value = value; g
    }
    #[inline] fn bounds(&self) -> Option<(f64, f64)> { self.ranges.first().copied() }
}
impl RealGene for MultiRangeGenotype<f64> { /* bounds: Some((self.lo, self.hi)) at L93-95 */ }
```
For f32: `real_value` is `self.value as f64`; `bounds` is `self.ranges.first().map(|&(lo,hi)| (lo as f64, hi as f64))` (D-05); `with_real_value` goes through `narrow_f32(value, bounds, self.value)`. The full verified body is in 85-RESEARCH.md "Pattern 1". Use `value.max(lo).min(hi)` after an `is_finite()` check, never `f64::clamp`. Keep MSRV 1.81 (no `is_none_or`). Do not edit the f64 impls. Update the module doc (L8-11), which names f64 only.

---

### `src/operations/narrowing.rs` (utility, NEW)

**Analog:** `try_type!` `dyn Any` downcast in `src/operations/crossover.rs` (L79-82 use `try_type!(f64); try_type!(f32); ...`). Code is in 85-RESEARCH.md "Pattern 2" (`narrow_keep_finite<T: Copy + 'static>`). The helper is a no-op for non-f32 types, adds no RNG draws, and is declared in `src/operations.rs` beside L27-32 (`mod narrowing;` or `pub(crate) mod`).

---

### Mutation operators (operator, transform)

**Analog:** `src/operations/mutation/gaussian.rs`

**Where to change** (L57-68; also the second site at L181):
```rust
let current: f64 = T::to_f64(gene.value);
...
let new_val_f64 = (current + noise).clamp(lo_f64, hi_f64);

gene.value = T::from_f64(new_val_f64);          // L67 -> narrow_keep_finite(new_val_f64, gene.value, T::from_f64)
individual.set_gene(idx, gene);
```
Bounds: `where T: Sync + Send + Clone + Default + Debug + PartialOrd + Copy + 'static + GaussianConvertible` (L38). `'static` and `Copy` are already there. Change only the final write. Do not touch the `rng.random_range` calls (L46, 54, 62, 63), because that would change the draw order. Run `cargo test --test golden_tests` after each file.

---

### Crossover operators (operator, transform)

**Analog:** `src/operations/crossover/sbx.rs`

**Where to change** (L85-100):
```rust
let (c1_clamped, c2_clamped) = if !dna1[i].ranges.is_empty() {
    let lo: f64 = T::to_f64(dna1[i].ranges[0].0);
    let hi: f64 = T::to_f64(dna1[i].ranges[0].1);
    (c1_val.clamp(lo, hi), c2_val.clamp(lo, hi))
} else { (c1_val, c2_val) };
let mut gene1 = dna1[i].clone();
let mut gene2 = dna2[i].clone();
gene1.value = T::from_f64(c1_clamped);   // -> narrow_keep_finite(c1_clamped, dna1[i].value, T::from_f64)
gene2.value = T::from_f64(c2_clamped);   // -> narrow_keep_finite(c2_clamped, dna2[i].value, T::from_f64)
```
"previous" is the parent's gene value. Apply the same change in arithmetic, blend_alpha, undx, spx and pcx. The `try_type!(f32)` dispatch already exists (`crossover.rs` L79-82, 115-118, 158-161, 330-333, 373-376), so leave it alone.

---

### `tests/operations/test_f32_coverage.rs` (and bounds / fingerprint tests)

**Analog:** `tests/operations/test_mutation_differential.rs`

**Imports and f32 fixture** (L1-24):
```rust
use genetic_algorithms::chromosomes::{Binary as BinaryChromosome, Range as RangeChromosome};
use genetic_algorithms::genotypes::Range as RangeGenotype;
use genetic_algorithms::traits::LinearChromosome;
use std::borrow::Cow;

fn make_f32_population(size: usize) -> Vec<RangeChromosome<f32>> {
    (0..size).map(|i| {
        let mut c = RangeChromosome::<f32>::new();
        let dna: Vec<_> = (0_i32..3)
            .map(|j| RangeGenotype::new(j, vec![(0.0f32, 100.0f32)], (i as f32 * 10.0).min(90.0)))
            .collect();
        c.set_dna(Cow::Owned(dna));
        c
    }).collect()
}
```
For the compile-time exhaustive `match` on `Mutation`/`Crossover` (no wildcard arm), see 85-RESEARCH.md Pattern 3. Fingerprint test: use `genetic_algorithms::rng::set_seed(Some(42))` and compare `to_bits()` values captured from the unmodified tree. Capture them BEFORE any `src/` edit.

---

### `tests/engines/test_f32_engines.rs` (test, batch)

**Analog:** `tests/engines/cma/test_cma.rs`

**Imports and helpers** (L7-40):
```rust
use genetic_algorithms::chromosomes::Range as RangeChromosome;
use genetic_algorithms::cma::{CmaConfiguration, CmaEngine, RestartStrategy};
use genetic_algorithms::configuration::ProblemSolving;
use genetic_algorithms::genotypes::Range as RangeGene;
use genetic_algorithms::rng;
use genetic_algorithms::traits::{ChromosomeT, GeneT, LinearChromosome, RealGene};
use rand::Rng;

fn sphere(dna: &[RangeGene<f64>]) -> f64 { dna.iter().map(|g| g.value() * g.value()).sum() }

fn random_pop(n: usize, dim: usize, lo: f64, hi: f64, seed: u64) -> Vec<RangeChromosome<f64>> {
    rng::set_seed(Some(seed));
    let mut r = rng::make_rng();
    (0..n).map(|_| {
        let dna: Vec<RangeGene<f64>> = (0..dim).map(|j| {
            let v = r.random::<f64>() * (hi - lo) + lo;
            RangeGene::new(j as i32, vec![(lo, hi)], v) /* ... */
```
Make an f32 copy: `lo`/`hi` become `f32`, and the fitness widens with `g.value as f64` before squaring. The shape is in 85-RESEARCH.md "Code Examples". For DE, Scatter, PSO and EDA, copy the helpers from `tests/engines/{de,scatter,pso,eda}/*.rs`. Assert gene error `<= F32_TOL * max(1,|x*|)` with an off-grid optimum of 0.1. Do not assert tightly on Rastrigin.

---

### `tests/observe/test_checkpoint_f32.rs` (test, file-I/O, `#![cfg(feature = "serde")]`)

**Analog:** `tests/engines/warm_starting/test_warm_starting.rs` L275-360. It builds `Ga<RangeChromosome<i32>>`, runs it, calls `save_checkpoint` into `std::env::temp_dir().join("..._ckpt.json")`, then builds a second `Ga` with `.with_checkpoint(path)` and asserts `stats().len()`. Swap to `Range<f32>`. Add a `to_bits()` comparison after `load_checkpoint::<RangeChromosome<f32>>`. Make sure no NaN fitness is serialized.

---

### `tests/traits/test_real_gene_f32.rs` (test)

**Analog:** `tests/traits/test_operator_compat.rs`. The D-01 unit tests are in 85-RESEARCH.md "D-01 unit test".

---

### Test wiring (MOD)

Add one line to each aggregator, or the new tests will not run:
- `tests/test_operations.rs`: inside `mod operations { ... }` (L1+, alphabetical, `mod test_crossover...; mod test_mutation...;`)
- `tests/test_engines.rs`: inside `mod engines { ... }` (e.g. `mod test_f32_engines;` beside `mod test_ga;`)
- `tests/test_traits.rs`: `mod traits { mod test_operator_compat; ... }`
- `tests/test_observe.rs`: `mod observe { mod test_checkpoint; mod test_serde; ... }`

## Shared Patterns

### f32-only non-finite guard (D-01/D-02)
**Source:** new `src/operations/narrowing.rs`, `narrow_f32` in `real_gene.rs`
**Apply to:** every final `gene.value = T::from_f64(..)` write in the 8 mutations and 6 crossovers (gaussian L67/L181, sbx L99-100). Engines are not edited. The f32 `with_real_value` is the single choke point for DE, CMA-ES, Scatter, PSO and EDA.

### Clamp in f64, then narrow
**Source:** `gaussian.rs` L55-65 and `sbx.rs` L88-95. They already clamp against `T::to_f64(lo/hi)` before `T::from_f64`. Keep that order.

### Golden gate
**Source:** `tests/golden_tests.rs` (4 tests, f64-only). Run `cargo test --test golden_tests` after each operator file edit. Add the pre-edit f64 `to_bits()` fingerprints for operators and engines the goldens don't cover (DE, Scatter, EDA, Cauchy, Levy, and others).

### Seeded determinism in tests
**Source:** `tests/engines/cma/test_cma.rs` L28-31: `rng::set_seed(Some(seed)); let mut r = rng::make_rng();`

## No Analog Found

| File | Role | Reason |
|---|---|---|
| `docs/traits.md` RealGene section | docs | The file has no RealGene text today. Write it from scratch, and update the "Variable type" lines in `docs/{engines,pso,cma,eda}.md`. |
| Compile-time exhaustive coverage `match` | test | No existing exhaustive-enum guard. Use 85-RESEARCH.md Pattern 3. |

## Metadata

**Analog search scope:** `src/traits`, `src/operations/{mutation,crossover}`, `tests/{operations,engines,traits,observe}` and the aggregators.
**Tracked-source check:** `git ls-files` confirmed `gaussian.rs`, `sbx.rs`, the four aggregators and `test_mutation_differential.rs` are tracked. `src/traits/real_gene.rs`, `docs/traits.md` and the cma/de test files were counted tracked (4 of 4 checked in one call).
**Pattern extraction date:** 2026-12-10
