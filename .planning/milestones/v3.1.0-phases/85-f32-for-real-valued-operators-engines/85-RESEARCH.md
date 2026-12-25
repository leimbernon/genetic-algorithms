# Phase 85: f32 for Real-Valued Operators & Engines - Research

**Researched:** 2026-12-10
**Domain:** Rust numeric genericity (f32 genes over an f64-internal evolutionary-computation library), operator/engine bounds safety, serde checkpoints
**Confidence:** HIGH (every key claim was reproduced empirically in a scratch copy of the repo; see "Empirical Probe Results")

<user_constraints>
## User Constraints (from CONTEXT.md)

### Locked Decisions

#### Carried forward (locked at roadmap creation — do not re-open)
- `RealGene` keeps its f64 API (`real_value() -> f64`, `with_real_value(f64)`, `bounds() -> Option<(f64, f64)>`); f32 impls added via macro beside the f64 impls.
- Engine internal state (CMA-ES covariance, PSO velocity, EDA model, DE state) stays f64.
- Clamp in f64, then narrow to f32.
- f32 code paths are added beside f64 code so golden-test RNG draw order is untouched.
- Tests use f32 tolerances (`F32_TOL`, ~1e-4 relative), never f64 tolerances.
- Zero new dependencies (no `num-traits`); reuse the existing `*Convertible` pattern.
- Phase gate: run `cargo test --test golden_tests` after every operator change.

#### Non-finite handling
- **D-01:** When an operator or engine step produces a NaN/±inf value for an f32 gene, the value is rejected and the gene **keeps its previous valid value**. No panic, no `GaError`, no clamping of NaN to a bound. Finite out-of-range values are still clamped (in f64, then narrowed).
- **D-02:** The keep-old-value guard applies to the **f32 path only**. f64 paths are not changed (byte-identical golden tests take priority over symmetry).

#### Engine precision floor
- **D-03:** If CMA-ES / PSO / Scatter Search cannot converge within `F32_TOL` on the f32 benchmark (because they re-read state from f32-quantised genes), **loosen the tolerance for that engine**, tuned from test results, and document the precision floor in the engine's/`RealGene` rustdoc. **No f64 shadow state in this phase.** A shadow state is a future follow-up.

#### Coverage test scope
- **D-04:** The operator × gene-type coverage test covers **f32 and f64 only** (f64 baseline, f32 new). Integer `Range` types are out of scope for this matrix.

#### Multi-range bounds
- **D-05:** `RealGene::bounds()` for `Range<f32>` **mirrors f64**: it returns the first `(lo, hi)` entry, widened to f64. The limitation is documented, as it is for f64. No envelope across multiple entries.

### Claude's Discretion
- How the coverage test fails when an operator is missing (e.g. an exhaustive `match` on the `Mutation`/`Crossover` enums that fails to compile when a variant is added, or an enumerated list checked at test time). Prefer the compile-time option if it is cheap.
- Exact per-engine tolerance values (empirical).
- Choice of f32 benchmark function (e.g. Sphere/Rastrigin, matching the f64 engine tests).
- Where the non-finite guard lives: one shared helper in the narrowing step, or per operator.

### Deferred Ideas (OUT OF SCOPE)
- f64 shadow state for CMA-ES/PSO/Scatter on f32 genes, only if the documented precision floor proves insufficient (future milestone).
- Integer `Range` types in the operator coverage matrix.
</user_constraints>

<phase_requirements>
## Phase Requirements

| ID | Description | Research Support |
|----|-------------|------------------|
| F32-01 | `Range<f32>` / `MultiRangeGenotype<f32>` work with DE, Scatter, CMA-ES, PSO, EDA; `RealGene` stays f64 API (non-breaking) | Only the two `RealGene` impls are missing; engines are already generic over `U::Gene: RealGene`. Verified end-to-end with all five engines on `Range<f32>` and DE/CMA/PSO + `Ga` on `MultiRangeChromosome<f32>` (probe 1, 2, 8). |
| F32-02 | Every real-valued mutation/crossover runs on f32 chromosomes, verified by operator × gene-type coverage test | All operator code is already generic and dispatches f32 (`GaussianConvertible`, `SbxConvertible`, ... have f32 impls; `try_type!(f32)` is in all 6 crossover downcast helpers + `differential`). Work = coverage test with compile-time exhaustive `match`; no operator rewrite needed. |
| F32-03 | f32 values stay in bounds and finite after any operator/engine step | Operators already keep finite-input f32 genes in bounds (probe 4, 6). Gaps: (a) non-finite *parameters* (NaN sigma/scale/eta/alpha) write NaN genes today; (b) DE/CMA-ES/Scatter engines never clamp (even f64 leaves bounds). Fix = one operator guard helper + clamp inside f32 `with_real_value`. |
| F32-04 | GA + each RealGene engine converge on f32 benchmark (f32 tolerances); f32 chromosome round-trips through `serde` checkpoint and resumes | Convergence verified for all 5 engines (see results). Checkpoint save → load bitwise-identical and resume works today with no code change (probe 5). |
| F32-05 | Existing f64 behaviour unchanged, golden tests byte-identical | 4 golden tests (`rastrigin`, `nsga2_zdt1`, `cma_es_rastrigin`, `pso_rastrigin`) pass with the f32 impls added (probe, 6.83 s warm). Guard helper adds zero RNG draws and is a no-op for non-f32 `T`. |
</phase_requirements>

## Summary

**The phase is much smaller than the roadmap implies.** Every real-valued mutation and crossover operator is already generic over a `*Convertible` trait that has an `f32` impl, and all six crossover downcast helpers plus `differential_mutation` already include `try_type!(f32)`. A full f32 `Ga<Range<f32>>` run with SBX + Gaussian, and a checkpoint save/load/resume, already work **unchanged** in the current tree. What is genuinely missing is: (1) `impl RealGene for Range<f32>` and `MultiRangeGenotype<f32>` (the sole blocker for the five engines), (2) any protection against non-finite results on the f32 path, (3) bounds enforcement for the DE / CMA-ES / Scatter engines (they never clamp at all, even for f64), (4) the operator × gene-type coverage test, bounds-safety tests, engine convergence tests and a checkpoint test, (5) docs.

**Key design insight.** `RealGene::with_real_value(&self, f64) -> Self` is the single choke point through which every engine writes gene values (DE, CMA-ES, Scatter, PSO and EDA all call it). Implementing the f32 version as "reject non-finite → `self.clone()` (keeps previous value, satisfies D-01); otherwise clamp to the gene's bounds in f64; then `as f32`" gives F32-03 for all five engines **without touching any engine file and without touching the f64 impls or RNG order**. For operators, a single `pub(crate)` helper using `dyn Any` downcast to `f32` (no-op for f64/i32/i64) gives D-01/D-02 without trait changes.

**Precision-floor risk (the MEDIUM research flag) did not materialise.** On f32 sphere/shifted-sphere, CMA-ES, PSO, DE, Scatter and EDA all converge, and CMA-ES/PSO/DE land exactly on the f32 quantisation floor (`1.11e-17` for optimum 0.1, `2.98e-9` for optimum 1000.1, 5-D) with no stall, NaN or panic. D-03's "loosen per engine" fallback is probably unnecessary; define tolerances on gene error (`|x − x*| ≤ F32_TOL · max(1, |x*|)`) rather than raw fitness.

**Primary recommendation:** Add f32 `RealGene` impls (clamp-to-bounds + non-finite → keep previous) in `src/traits/real_gene.rs`; add one `pub(crate)` f32-only non-finite guard and call it at the ~15 narrowing sites in operators; add a compile-time-exhaustive coverage test; capture f64 seeded fingerprints **before** any edit as a stronger byte-identical guard than the 4 golden tests alone.

## Project Constraints (from CLAUDE.md)

- **No breaking changes** by default: only additive impls/methods. (`impl RealGene for Range<f32>` is additive; orphan rules mean no downstream crate can already have this impl.)
- **WASM compat (mandatory):** new code must compile for `wasm32-unknown-unknown`; no `Instant`/`SystemTime`/unconditional `par_iter`. The f32 impls and guard are pure arithmetic.
- **Golden tests:** `cargo test --test golden_tests` after every operator change (Phase gate in CONTEXT).
- **PR gate:** `cargo test`, `cargo test --features serde`, `cargo clippy`, zero rustdoc warnings.
- **Observability:** never remove/bypass `GaObserver` notification points (not touched by this phase).
- **Code style:** enum + factory pattern; log macros with `target=`; tests in `tests/` registered through the aggregator files (`tests/test_operations.rs`, `tests/test_engines.rs`, `tests/test_traits.rs`, `tests/test_observe.rs`).
- **Git:** milestone branch `milestone/v3.1.0` exists and Cargo.toml is already 3.1.0; phase work on `feat/293-...` branched from it; `GITHUB_TOKEN= gh ...` for gh calls.
- **Global (user) instruction:** after `/gsd-plan-phase`, sync GitHub issue #293 via `update-issue.sh`; **do not close #293** (Phase 86 finishes it). Non-blocking.
- **MSRV 1.81.0** (`Cargo.toml` `rust-version`): avoid `is_none_or` and other post-1.81 APIs in new helpers (PITFALLS.md Pitfall 12).

## Architectural Responsibility Map

This is a library; "tiers" map to crate layers.

| Capability | Primary layer | Secondary layer | Rationale |
|------------|---------------|-----------------|-----------|
| f32 gene value access/narrowing (`real_value`/`with_real_value`/`bounds`) | Gene trait (`src/traits/real_gene.rs`) | — | Single choke point all 5 engines use; keeps engines untouched and f64 byte-identical |
| Bounds clamp + non-finite rejection for engine writes | Gene trait impl (f32 only) | — | Engines never clamp (DE, CMA-ES, Scatter) — only the gene impl can fix this for f32 without changing f64 |
| Bounds clamp + non-finite rejection for operator writes | Operator functions (`src/operations/{mutation,crossover}/*.rs`) | shared `pub(crate)` helper | Operators already clamp in f64; only the final narrowing needs the guard |
| Operator dispatch on gene type | Enum+factory / `try_type!` downcast (existing) | `RealValuedMutation` trait (existing) | Already handles f32; no change |
| Engine internal state (covariance, velocity, EDA model, DE state) | Engines (stay f64) | — | Locked decision; verified no f32 stall |
| Checkpoint serialization | `serde` derives on `Range<T>`, `Checkpoint<U>` (existing) | `serde_json` | f32 already round-trips bitwise; NaN/inf serialise to `null` and fail to load |

## Standard Stack

### Core
| Library | Version | Purpose | Why Standard |
|---------|---------|---------|--------------|
| (none new) | — | Zero new dependencies is a locked decision | `*Convertible` pattern + `dyn Any` cover everything |
| rand | 0.9.2 | RNG; `random_range` panics on empty/non-finite ranges for floats | Already the crate RNG [VERIFIED: /Users/luis/PROYECTOS/genetic-algorithms/Cargo.toml `rand = "0.9.2"`] |
| serde / serde_json | 1 / 1 | Checkpoint (feature `serde`) | Already used [VERIFIED: Cargo.toml `serde = { version = "1", ...}`] |

### Alternatives Considered
| Instead of | Could Use | Tradeoff |
|------------|-----------|----------|
| `dyn Any` f32 guard helper | Add a defaulted `from_f64_keep(val, prev)` method to each of the 6 `*Convertible` traits, override for f32 | Trait-method route is non-breaking too but touches 6 public traits; the helper is 1 function. Either satisfies D-02. Helper recommended (the codebase already relies on `Any` downcasting in `try_type!`). |
| Clamp inside f32 `with_real_value` | Add clamping to DE/CMA/Scatter engines | Engine edits would change f64 behaviour (f64 currently leaves bounds — probe 3) and violate F32-05/D-02. |

**Installation:** none.

**Version verification:** no packages added; `rand 0.9.2` / `serde` / `serde_json` already pinned in the repo.

## Package Legitimacy Audit

No external packages are installed by this phase (locked: "Zero new dependencies").

| Package | Registry | Age | Downloads | Source Repo | Verdict | Disposition |
|---------|----------|-----|-----------|-------------|---------|-------------|
| — | — | — | — | — | — | None — no installs |

**Packages removed due to [SLOP] verdict:** none
**Packages flagged as suspicious [SUS]:** none

## Architecture Patterns

### System Architecture Diagram

```
                 user code (Range<f32> / MultiRangeGenotype<f32> chromosomes)
                                   |
            +----------------------+------------------------+
            |                                               |
   Ga<U> engine (src/engines/ga)                 RealGene engines: DE, Scatter, CMA-ES, PSO, EDA
            |                                               |
   Mutation / Crossover enum dispatch            read:  gene.real_value()  -> f64  (f32 as f64, exact)
   (factory / try_type! downcast f32)            math:  all in f64 (state stays f64)
            |                                    write: gene.with_real_value(f64)   <-- single choke point
   operator body (generic over *Convertible)             |
     T::to_f64 -> math in f64 -> clamp(lo,hi)    [NEW f32 impl]
            |                                      1. !value.is_finite()  -> return clone (keep previous)  (D-01)
   [NEW] narrow_keep_finite(new_f64, prev, T::from_f64)       2. clamp to gene bounds in f64
     f32: as f32; non-finite -> keep prev                     3. `as f32`; non-finite -> keep previous
     f64/i32/i64: untouched (D-02)
            |                                               |
            +-------------------+---------------------------+
                                v
              f32 genes: finite, within [lo, hi]  ->  fitness_fn (&[Gene]) -> f64
                                v
              Checkpoint<U> (serde): f32 -> JSON shortest-roundtrip -> f32 (bitwise)
```

### Recommended Project Structure
```
src/traits/real_gene.rs            # + f32 impls (Range<f32>, MultiRangeGenotype<f32>), module doc, pub(crate) narrow helper
src/operations/                    # + small pub(crate) module with narrow_keep_finite (e.g. src/operations/narrowing.rs, declared in operations.rs)
src/operations/mutation/*.rs       # call helper at final `gene.value = T::from_f64(..)` sites
src/operations/crossover/*.rs      # same, previous = parent gene value
tests/operations/test_f32_coverage.rs   # registered in tests/test_operations.rs (compile-time exhaustive match)
tests/operations/test_f32_bounds.rs     # bounds + non-finite property tests (can be one file)
tests/traits/test_real_gene_f32.rs      # registered in tests/test_traits.rs
tests/engines/test_f32_engines.rs       # registered in tests/test_engines.rs (all 5 engines + Ga)
tests/observe/test_checkpoint_f32.rs    # registered in tests/test_observe.rs, #![cfg(feature = "serde")]
docs/traits.md                          # NEW RealGene section (file currently has NO RealGene text)
```

### Pattern 1: f32 `RealGene` impls (choke point)
**What:** Implemented exactly as the f64 impls but narrowing through a helper. This code was compiled and run in a scratch copy (probes 1-3, 8).
**Example:**
```rust
// src/traits/real_gene.rs  (verified-working shape; MSRV-safe: no is_none_or)
#[inline]
pub(crate) fn narrow_f32(value: f64, bounds: Option<(f64, f64)>, previous: f32) -> f32 {
    if !value.is_finite() {
        return previous;                       // D-01: keep previous valid value
    }
    let v = match bounds {
        Some((lo, hi)) if lo <= hi => value.max(lo).min(hi), // NOT f64::clamp: it panics on NaN/inverted bounds
        _ => value,
    };
    let n = v as f32;                          // lo/hi are exact f32 values; rounding is monotone => stays in [lo,hi]
    if n.is_finite() { n } else { previous }   // finite f64 > f32::MAX would become inf
}

impl RealGene for Range<f32> {
    #[inline] fn real_value(&self) -> f64 { self.value as f64 }
    #[inline] fn with_real_value(&self, value: f64) -> Self {
        let mut g = self.clone();
        // envelope over all declared ranges (see Open Question 1); no ranges => finite check only
        let env = if self.ranges.is_empty() { None } else {
            let lo = self.ranges.iter().map(|r| r.0 as f64).fold(f64::INFINITY, f64::min);
            let hi = self.ranges.iter().map(|r| r.1 as f64).fold(f64::NEG_INFINITY, f64::max);
            Some((lo, hi))
        };
        g.value = narrow_f32(value, env, self.value);
        g
    }
    #[inline] fn bounds(&self) -> Option<(f64, f64)> {            // D-05: first entry, mirrors f64
        self.ranges.first().map(|&(lo, hi)| (lo as f64, hi as f64))
    }
}
impl RealGene for MultiRangeGenotype<f32> { /* same; bounds Some((lo as f64, hi as f64)) */ }
```
CONTEXT says "via macro": a `macro_rules!` over `Range<f32>`/`MultiRangeGenotype<f32>` is fine but only two impls exist, so a plain pair of impls is equally acceptable (Claude's discretion).
**Why `value.max(lo).min(hi)` and the up-front `is_finite()`:** `f64::max` ignores NaN, so NaN would silently become `lo` (violates D-01) — hence the finiteness check must come first.

### Pattern 2: f32-only non-finite guard for operators
**What:** one `pub(crate)` helper, no trait changes, no RNG draw, no-op for f64/i32/i64.
```rust
// src/operations/narrowing.rs   (new, pub(crate))
use std::any::Any;
#[inline]
pub(crate) fn narrow_keep_finite<T: Copy + 'static>(
    new_f64: f64, previous: T, from_f64: impl FnOnce(f64) -> T,
) -> T {
    let narrowed = from_f64(new_f64);
    match (&narrowed as &dyn Any).downcast_ref::<f32>() {
        Some(v) if !v.is_finite() => previous,   // D-01 (f32 path only, D-02)
        _ => narrowed,
    }
}
// call site, e.g. gaussian.rs:   gene.value = narrow_keep_finite(new_val_f64, gene.value, T::from_f64);
// crossover (sbx/arithmetic/...): gene1.value = narrow_keep_finite(c1_clamped, dna1[i].value, T::from_f64);
//                                 gene2.value = narrow_keep_finite(c2_clamped, dna2[i].value, T::from_f64);
```
All operators that need it already carry a `'static` bound [VERIFIED: where-clauses in gaussian.rs, cauchy.rs, levy_flight.rs, uniform.rs, self_adaptive_gaussian.rs, polynomial.rs, non_uniform.rs, sbx.rs, arithmetic.rs, blend_alpha.rs, undx.rs, spx.rs, pcx.rs all list `'static`].

### Pattern 3: Compile-time-exhaustive coverage test (Claude's discretion → recommended)
`Mutation` and `Crossover` are plain `#[derive(Copy, Clone, Debug, PartialEq)] pub enum` with no `#[non_exhaustive]` [VERIFIED: src/operations.rs:142-144, Crossover]. A classification function with **no wildcard arm** fails to compile when a variant is added:
```rust
enum Kind { RealViaFactory, RealDirectCall, TypeAgnostic, NotReal(&'static str) }
fn mutation_kind(m: &Mutation) -> Kind {
    match m {
        Mutation::Value | Mutation::Creep(_) | Mutation::Gaussian(_) | Mutation::Polynomial(_)
        | Mutation::Cauchy(_) | Mutation::LevyFlight(_) | Mutation::Uniform
        | Mutation::SelfAdaptiveGaussian(_)            => Kind::RealViaFactory,   // mutation::factory(...)
        Mutation::NonUniform(_) | Mutation::Differential(_) => Kind::RealDirectCall, // factory returns Err by design
        Mutation::Swap | Mutation::Inversion | Mutation::Scramble => Kind::TypeAgnostic,
        Mutation::BitFlip | Mutation::PermutationInsert | Mutation::Insertion
        | Mutation::Deletion | Mutation::ListValue      => Kind::NotReal("binary/permutation/variable-length/list"),
    }
}
```
A runtime table `ALL_REAL_MUTATIONS` is then checked (via `std::mem::discriminant`) to contain every `RealViaFactory`/`RealDirectCall` variant, and each entry is executed for **f64 (baseline) and f32**. Same for `Crossover` (see inventory).

### Anti-Patterns to Avoid
- **Clamping after the cast** (`(x as f32).clamp(..)`) — clamp in f64 against the gene's own f32-exact bounds first (PITFALLS #12).
- **`f64::clamp` with possibly-NaN/inverted bounds** — panics. Use `max/min` after a finiteness check.
- **Putting the f32 guard into the generic body unconditionally** (`if !v.is_finite()` for all `T`) — would change f64 behaviour and violate D-02; also ints cast NaN to 0 (finite) so the check would be meaningless for them.
- **Touching engine files** to add clamping — would alter f64 results (f64 DE/CMA/Scatter currently leave the box; probe 3).
- **Reusing f64 tolerances** (`< 1e-10`) in f32 tests.
- **Generifying/rewriting f64 operator bodies** — changes RNG draw order risk; only append the guard call.

## Don't Hand-Roll

| Problem | Don't Build | Use Instead | Why |
|---------|-------------|-------------|-----|
| f32/f64 numeric abstraction | A `Float` trait / `num-traits` | Existing `*Convertible` + `RealGene` f64 widening | Locked: zero new deps; engines stay f64 |
| f32 serialization | custom JSON for f32 | `serde` derives on `Range<T>` already `T: Serialize` | f32 round-trips bitwise (probe 5) |
| Operator-missing detection | A string list of operator names | Exhaustive `match` (no wildcard) on `Mutation`/`Crossover` | Compile error on new variant |
| Seeded determinism | own RNG plumbing | `genetic_algorithms::rng::set_seed(Some(n))` + `make_rng()` | Thread-local seed + counter [CITED: src/rng.rs module doc] |

**Key insight:** the library already does the hard part (generic operators). The risk in this phase is *accidentally changing f64 behaviour* while "finishing" f32, so prefer appending narrow, f32-gated code over generic rewrites.

## Inventory: operator dispatch × f32 (current tree, before any change)

### Mutation (variants read at src/operations.rs `pub enum Mutation`)
Variants [VERIFIED: src/operations.rs:~342-430]: `Swap, Inversion, Scramble, Value, BitFlip, Creep(CreepParams), Gaussian(GaussianParams), Polynomial(PolynomialParams), NonUniform(NonUniformParams), PermutationInsert, Insertion, Deletion, ListValue, Differential(DifferentialParams), Cauchy(CauchyParams), LevyFlight(LevyFlightParams), Uniform, SelfAdaptiveGaussian(SelfAdaptiveGaussianParams)`.

| Variant | Entry point | Gene-type mechanism | f32 today | Gap |
|---------|-------------|---------------------|-----------|-----|
| Value | `ValueMutable::value_mutate` — separate `impl ... for RangeChromosome<f32>` in value.rs | `value_mutation<T: SampleUniform>` (samples in T) | works; in-bounds | Panics for bounds `(f32::MIN, f32::MAX)` (`random_range` non-finite range, probe 6) — edge; see Pitfall 7 |
| Creep | `creep_mutate(step as f32)` in f32 `ValueMutable` impl | `creep_mutation<T: SampleUniform + Add + Sub>` in T | works; in-bounds | none required (NaN current/step still produced finite values) |
| Gaussian | `ValueMutable::gaussian_mutate` | `GaussianConvertible` | works | NaN sigma → NaN gene (probe 6) |
| Polynomial | `RealValuedMutation::polynomial_mutation` | `PolynomialConvertible` | works | NaN eta → NaN gene |
| NonUniform | **direct call only** `non_uniform_mutation(&mut c, gen, max_gen, b)`; `factory` returns Err by design; no engine dispatch (grep: no call outside non_uniform.rs) | `NonUniformConvertible` | works | guard at final narrowing |
| Differential | `differential_mutation(&mut ind, &pop, idx, f)`; Ga calls it from `src/engines/ga/generation.rs:281,306` | `try_type!(f32)` in body (differential.rs:145) | works | guard (NaN `f`) |
| Cauchy | `RealValuedMutation::cauchy_mutation` | `GaussianConvertible` | works | NaN scale → NaN gene |
| LevyFlight | `RealValuedMutation::levy_flight_mutation` | `GaussianConvertible` | works | NaN alpha → NaN gene |
| Uniform | `RealValuedMutation::uniform_mutation` | `GaussianConvertible` | works | panics with infinite bounds (pre-existing, same for f64) |
| SelfAdaptiveGaussian | `RealValuedMutation::self_adaptive_gaussian_mutation` | `GaussianConvertible` + `SelfAdaptive` | works | guard |
| Swap/Inversion/Scramble | type-agnostic | none | works | smoke only |
| BitFlip, PermutationInsert, Insertion, Deletion, ListValue | not real-valued / need length config / list | — | N/A | classify `NotReal` |

`MultiRangeChromosome<T>` only overrides `gaussian_mutate` (via `multi_range_gaussian_mutation`, scales by `gene.mutation_rate`); `value_mutate`/`creep_mutate` fall back to swap and `RealValuedMutation` methods are the default error-returning ones [VERIFIED: src/types/chromosomes/multi_range.rs `impl ValueMutable` + empty `impl RealValuedMutation`]. f32 parity with f64 = Gaussian works; the rest behave as for f64. The coverage matrix (D-04: Range f32+f64) should add a small `MultiRangeChromosome<f32>` Gaussian + gene-swap-crossover check, but must NOT expect Sbx/Polynomial/Cauchy on MultiRange (they error for f64 too — crossover downcast is `RangeChromosome<$t>` only).

### Crossover (variants read at src/operations.rs:144-228)
`Cycle, MultiPoint, Uniform, SinglePoint, Order, Pmx, Sbx, BlendAlpha, Arithmetic, Clone, Rejuvenate, EdgeRecombination, VariableLength(AlignmentStrategy), MultiGroupPmx, MultiGroupOx, Undx{num_parents}, Spx{num_parents}, Pcx{num_parents}`.

| Variant | Entry | f32 today | Gap |
|---------|-------|-----------|-----|
| Sbx / BlendAlpha / Arithmetic | `crossover::factory(p1,p2,cfg)` → `try_sbx/try_blend_alpha/try_arithmetic` with `try_type!(f64); try_type!(f32); try_type!(i32); try_type!(i64);` [VERIFIED: src/operations/crossover.rs:79-82,115-118,158-161] | works; in-bounds | NaN eta/alpha → NaN genes (Sbx, Arithmetic; BlendAlpha masks NaN via `random_range` of clamped range) |
| Undx / Spx / Pcx | `crossover::factory_multi_parent_dispatch(&[&p1,&p2,&p3], cfg)` (≥3 parents); `try_undx/try_spx/try_pcx` include `try_type!(f32)` [VERIFIED: crossover.rs:330-333,373-376 and the pcx block] | works; in-bounds | guard at final narrowing |
| Uniform, SinglePoint, MultiPoint, Clone, Rejuvenate | generic gene swap | works | smoke only (MultiPoint needs `number_of_points`) |
| Cycle, Order, Pmx, EdgeRecombination, MultiGroup*, VariableLength | permutation / variable-length | N/A for Range<f32> | classify `NotReal` |

All six real-valued crossover bodies are generic over `SbxConvertible` / `ArithmeticConvertible` / `BlendConvertible` and clamp in f64 against `ranges[0]` when ranges are non-empty; when `ranges` is empty there is no clamp (value stays finite in f64 but could overflow f32 → guard handles it).

## Where engines bound on `RealGene` and how they write genes

| Engine | Reads | Writes | Clamps to bounds? |
|--------|-------|--------|-------------------|
| DE (`src/engines/de/{engine,mutation,crossover}.rs`) | `real_value()` | `with_real_value(base + F*(a-b))` | **No** |
| Scatter (`scatter/engine.rs:220-256`) | `real_value()` | `with_real_value(...)` in `combine` and `local_search_improve` (+ revert) | **No** |
| CMA-ES (`cma/engine.rs:760,804,871`) | `real_value()` (mean update + rank-μ from stored genes) | `with_real_value(x_k[j])` | **No** (only guards `new_mean` finite, :809) |
| PSO (`pso/engine.rs:110,421,441`) | `real_value()`, `bounds()` | `with_real_value(new_positions[d])` | Yes (absorbing, via `bounds()` = first range) |
| EDA (`eda/engine.rs:584,621-625`) | `real_value()`, `bounds()` | `with_real_value(v)` | Yes (via `bounds()`) |

Trait definition [VERIFIED: src/traits/real_gene.rs:30-47]:
```rust
pub trait RealGene: GeneT {
    fn real_value(&self) -> f64;
    fn with_real_value(&self, value: f64) -> Self;
    fn bounds(&self) -> Option<(f64, f64)> { None }
}
```
Existing f64 impls: `Range<f64>::bounds()` = `self.ranges.first().copied()`; `MultiRangeGenotype<f64>::bounds()` = `Some((self.lo, self.hi))` [VERIFIED: real_gene.rs:54-98].

## Golden tests: how they run, what could perturb them

- `tests/golden_tests.rs` has 4 tests: `golden_rastrigin`, `golden_nsga2_zdt1`, `golden_cma_es_rastrigin`, `golden_pso_rastrigin`. Each shells out to `cargo run --example <name> --release -- --seed 42` and compares one stdout line to `tests/golden/<name>.txt` (e.g. `Finished. Best fitness: 0.000153`) [VERIFIED: tests/golden_tests.rs:19-60,77-120; tests/golden/rastrigin.txt].
- They exercise **only f64** GA/NSGA-II/CMA-ES/PSO examples. **DE, Scatter, EDA and the Cauchy/Lévy/Uniform/SAG/UNDX/SPX/PCX/NonUniform/Differential operators have no golden coverage.** So "byte-identical f64" for those relies on not changing f64 behaviour, not on the golden suite.
- Seeding is thread-local: `rng::set_seed(Some(n))`, then each `make_rng()` is `SmallRng` from `n + counter` [CITED: src/rng.rs module doc]. Anything that adds/removes a `make_rng()` call or an `rng.random*` draw perturbs every downstream draw. The guard helper and f32 impls add none.
- Runtime: golden suite passed in 6.83 s warm; first run needs a release build of 4 examples (can be minutes).
- **Recommended extra guard (Wave 0, before editing):** a characterisation test that seeds (`rng::set_seed(Some(42))`) and applies each touched f64 operator N times and each f64 engine once, asserting exact `to_bits()` values captured from the **unmodified** tree. This catches accidental f64 changes the 4 goldens cannot see.

## Empirical Probe Results

Method: copied the repo to a scratch dir (outside the repo), appended the Pattern-1 impls to the copy's `real_gene.rs`, wrote probe tests, ran `cargo test` (test profile `opt-level = 1`). The real repo was not modified. [VERIFIED: scratch runs this session]

**1. Convergence, 5-D, bounds ±5 / ±5.12, 5 seeds, f32 genes (fitness in f64):**
| Engine | Benchmark | Result (best fitness) |
|--------|-----------|-----------------------|
| CMA-ES (600 gen) | sphere | 1e-42 … 2e-40 (f64 run: ~2e-41, identical class) |
| CMA-ES | Rastrigin | 1.99, 1.99, 14.9, 4.98, 3.98 (multimodal; same class as f64 — do NOT assert tight on Rastrigin) |
| PSO (300 gen, pop 30) | sphere | 6e-17 … 5e-15 |
| DE (300 gen, pop 30) | sphere | 1e-16 … 6e-14 |
| Scatter (100 it, pop 40, LS on) | sphere | 1.5e-12 … 8.4e-11 |
| EDA (200 gen, pop 50) | sphere | 5e-14 … 6.7e-5 (EDA std floor `1e-6` is in engine code, not f32) |
| DE / PSO | Rastrigin | 0.07…4.5 / 2.5e-6…1.0 (stochastic; don't assert tight) |

**2. Precision floor (optimum off the f32 grid):**
| Optimum | CMA-ES / PSO / DE f32 | f64 same engines | note |
|---------|-----------------------|------------------|------|
| 0.1 (not exactly representable) | `1.110e-17` (all 3 engines, all 3 seeds) | 1e-20…1e-34 | exactly `5·(0.1 − f32(0.1))²`; no stall/NaN |
| 1000.1 (bounds ±2000, σ0 scaled) | `2.980e-9` (all 3, all 3 seeds) | 1e-15…1e-26 | ≈ dim·(ulp/2)²; engines land on the grid point |
| Scatter at 1000.1 | 3.5e5 / 3.6e4 / 1.07e6 | **identical to f64** | Scatter limit is its fixed `local_search_step_size`, not f32 |
Conclusion: the quantisation floor is ≈ `dim · (ulp(x*)/2)²` in fitness, i.e. ~1e-7 *relative on genes* — far below `F32_TOL = 1e-4`. D-03's CMA/PSO/Scatter "re-read from quantised genes" concern did not produce stalls, NaNs or eigen panics. Express engine assertions on gene error (`|x − x*| ≤ F32_TOL·max(1,|x*|)`), or a fitness threshold like `< 1e-3` on a sphere with optimum 0 (observed ≤ 1.4e-4 worst case only for EDA).

**3. Bounds with the optimum outside the box (optimum 10, box ±5), max |gene| after run:**
| Engine | f32 (with clamp in `with_real_value`) | f64 (current code) |
|--------|--------------------------------------|--------------------|
| CMA-ES | 5 | **10.02** (leaves box) |
| DE | 5 | **10.03** |
| Scatter | 5 | **10.03** |
| PSO / EDA | 5 / 5 | (already clamp) |
This proves engines never enforce bounds and that clamping in the f32 `with_real_value` is both necessary and sufficient for F32-03 on engines.

**4. Operators on `Range<f32>` (current tree, 2000 iterations each, bounds ±3):** all 8 factory mutations, Sbx/BlendAlpha/Arithmetic, and UNDX/SPX/PCX stay finite and in-bounds. Extreme bounds (`(-0.0,1e-30)`, `(f32::MIN/2, f32::MAX/2)`, degenerate `(1.5,1.5)`, `(±1e-38)`): no failures for any operator; the single exception is `Mutation::Value` on `(f32::MIN, f32::MAX)` which panics in `value.rs:55`.
- NaN parameters (`sigma/scale/eta/alpha = NaN`): Gaussian, Cauchy, Polynomial, LevyFlight, Sbx, Arithmetic **write NaN into the f32 gene** → real D-01 work. Creep (NaN step) and BlendAlpha produce finite values. `scale = +inf` for Cauchy gives a finite clamped value.
- NaN *gene* input: gauss/poly/cauchy/levy/sag/sbx/arith keep NaN (their "previous" value is itself NaN — the guard cannot repair NaN inputs; tests for D-01 must inject non-finite **parameters** or use operators whose result is non-finite from finite genes).

**5. serde (feature `serde`):** `Ga<Range<f32>>` (SBX + Gaussian, pop 40, 30 gens) → `Checkpoint` → `save_checkpoint`/`load_checkpoint` → **bitwise-identical** gene `to_bits()` and `ranges`; resumed via `.with_checkpoint(path)` for 10 more gens with `stats.len() == 40` (30 + 10). A NaN f32 gene serialises as `null` and **fails to load** (`invalid type: null, expected f32`); a chromosome with default `fitness: NaN` fails the same way (existing test notes this: "so we don't have NaN fitness in the serialized output"). `serde_json::from_str::<f32>("1e39")` returns `Ok(inf)` (silent overflow on untrusted JSON).

**6. MultiRange:** `MultiRangeChromosome<f32>` ran under PSO (6e-9), CMA-ES (4e-16), DE (8e-12) and `Ga` with Gaussian mutation + Uniform crossover.

**7. Golden:** with the f32 impls added, `cargo test --test golden_tests` → 4 passed (6.83 s). `cargo check --target wasm32-unknown-unknown` could not be verified locally (see Environment Availability).

## Common Pitfalls

### Pitfall 1: f64 bit-changes sneak in through "shared" edits
**What goes wrong:** Editing generic operator bodies (even just inserting the guard) can reorder RNG draws or change f64 arithmetic by accident; goldens only cover 4 examples.
**How to avoid:** Append the guard call only at the final write; add no draws; capture f64 `to_bits()` fingerprints for every touched operator and DE/Scatter/EDA **before** the first edit; run goldens after each operator file.
**Warning signs:** any golden diff; fingerprint test mismatch.

### Pitfall 2: Engines never clamp — F32-03 silently fails for DE/CMA/Scatter
**What goes wrong:** A bounds-safety test that only checks operators passes while DE/CMA/Scatter genes leave the box.
**How to avoid:** Clamp inside f32 `with_real_value`; engine-level test with optimum outside the box asserting `max |gene| ≤ bound` for **each** of the five engines (probe 3 design).
**Do not** "fix" f64 engines.

### Pitfall 3: `f64::clamp` / `f64::max` NaN semantics
`f64::clamp(lo,hi)` panics when `lo > hi` or either bound is NaN; `f64::max/min` silently discard NaN (NaN → bound). Check `is_finite()` first (D-01: no NaN→bound), then `max(lo).min(hi)`.

### Pitfall 4: `as f32` overflows to ±inf (no saturation)
A finite f64 beyond `f32::MAX` (reachable when `ranges` is empty or bounds are huge) narrows to inf. Check the *narrowed* value, not just the f64 input.

### Pitfall 5: Tests that can't fail
Injecting a NaN **gene** into an operator that keeps NaN proves nothing about D-01 (previous value is NaN). Inject NaN/inf **parameters** (sigma, scale, eta, alpha, F), or call `with_real_value(f64::NAN)` on a finite gene and assert the old value is kept.

### Pitfall 6: Tolerances and benchmark choice
Use `F32_TOL = 1e-4` (relative) per test, stated explicitly. Optimum at exactly-representable values (e.g. 1.5, 0.0) hides the quantisation floor (probe 1 "shifted 1.5" gave exactly `0.0`); include an off-grid optimum such as 0.1 to exercise the floor. Don't assert tightly on Rastrigin for CMA/DE/PSO (multimodal; results vary 0…15 across seeds). Widen to f64 **inside** the user fitness before squaring/summing (PITFALLS #14); native-f32 summation also converged here (probe `sphere_native`) but is noisier.

### Pitfall 7: rand panics on degenerate/non-finite float ranges
`random_range(lo..=hi)` panics for non-finite spans; `lo..hi` (exclusive) panics when `lo == hi` (used by `range_random_initialization`, `range_initializer.rs:52` — a test fixture hazard for degenerate bounds, not an operator bug). Operators use inclusive ranges, so `(c,c)` is safe. `Mutation::Value` on `(f32::MIN, f32::MAX)` and `Mutation::Uniform`/`Value` with infinite bounds panic (pre-existing, f64 too). Recommendation: out of scope for D-01 (which concerns produced values); at most document, or sample in f64 inside the existing f32-only `ValueMutable` impl (value.rs) if cheap.

### Pitfall 8: D-01 can mask divergence
Because the f32 `with_real_value` keeps the previous value on NaN, a CMA-ES run with NaN `sigma` produces unchanged offspring instead of NaN genes, so CMA's own `new_mean` NaN guard (`cma/engine.rs:809`) no longer triggers. Acceptable (genes stay valid) but note in docs; do not rely on that guard for f32.

### Pitfall 9: Multi-range semantics
`Range<f32>::bounds()` returns only the first entry (D-05, mirrors f64) — PSO/EDA therefore clamp to range 0 only, while DE/CMA/Scatter via the f32 `with_real_value` clamp to the envelope (recommended) — document the difference.

### Pitfall 10: Test wiring
New test files must be added to the aggregator `mod` lists (`tests/test_operations.rs`, `tests/test_engines.rs`, `tests/test_traits.rs`, `tests/test_observe.rs`) or they silently don't run. serde-gated test file needs `#![cfg(feature = "serde")]`.

## Code Examples

### Engine f32 convergence test shape (verified shape from probes)
```rust
const F32_TOL: f64 = 1e-4; // relative, gene error
const OPT: f64 = 0.1;      // off the f32 grid on purpose
fn shifted32(dna: &[RangeGene<f32>]) -> f64 {
    dna.iter().map(|g| (g.value as f64 - OPT).powi(2)).sum()   // widen before squaring
}
fn pop32(n: usize, dim: usize, lo: f32, hi: f32, seed: u64) -> Vec<RangeChromosome<f32>> {
    rng::set_seed(Some(seed));
    let mut r = rng::make_rng();
    (0..n).map(|_| {
        let dna: Vec<RangeGene<f32>> = (0..dim)
            .map(|j| RangeGene::new(j as i32, vec![(lo, hi)], r.random::<f32>() * (hi - lo) + lo))
            .collect();
        let mut c = <RangeChromosome<f32> as Default>::default();
        c.set_dna(Cow::Owned(dna)); c
    }).collect()
}
// CMA: CmaEngine::new(CmaConfiguration::default_for_dim(5).with_max_generations(600)
//          .with_problem_solving(ProblemSolving::Minimization).with_sigma0(0.3), |n| pop32(n,5,-5.0,5.0,seed), shifted32).run()
// assert every gene: (g.value as f64 - OPT).abs() <= F32_TOL * OPT.abs().max(1.0)
```
Engine constructors (all verified in repo): `CmaEngine::new(config, init_fn, fitness_fn)` → `Result` (`.run().unwrap()`); `PsoEngine::new(...)` → `Result`; `DeEngine::new(...).run()` → result struct; `ScatterEngine::new(...).run()` → `ScatterResult{reference_set,best_fitness,..}`; `EdaRealEngine::new(...).run()` → `Result` [VERIFIED: tests/engines/*/*.rs usage + src/engines/{de,scatter,eda}/engine.rs `pub fn new`].

### Bounds-safety assertion
```rust
fn assert_f32_ok(c: &RangeChromosome<f32>) {
    for g in c.dna() { let (lo, hi) = g.ranges[0]; assert!(g.value.is_finite() && g.value >= lo && g.value <= hi); }
}
// 1000 iterations per operator on Range<f32> and MultiRangeChromosome<f32>;
// also bounds (-0.0,1e-30), (f32::MIN/2,f32::MAX/2), (c,c) per PITFALLS #12.
```

### D-01 unit test (`with_real_value`)
```rust
let g = RangeGene::new(0, vec![(0.0f32, 1.0f32)], 0.25f32);
for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] { assert_eq!(g.with_real_value(bad).value, 0.25); }
assert_eq!(g.with_real_value(5.0).value, 1.0);       // finite out-of-range clamps (not "keep previous")
assert_eq!(g.with_real_value(g.real_value()).value.to_bits(), g.value.to_bits()); // exact round trip
```

### Checkpoint round-trip + resume (mirror existing pattern)
Mirror `tests/engines/warm_starting/test_warm_starting.rs:280-360` (builds `Ga`, `run()`, builds `Checkpoint{population,configuration,generation,stats}`, `save_checkpoint`, builds second `Ga` with `.with_checkpoint(path)`, asserts `stats().len()`), swapping `Range<i32>` for `Range<f32>`; add a bitwise `to_bits()` comparison on genes after `load_checkpoint::<RangeChromosome<f32>>`. Ensure `population.best_chromosome`/fitness are not NaN before saving.

## State of the Art

| Old Approach | Current Approach | When Changed | Impact |
|--------------|------------------|--------------|--------|
| `RealGene` implemented only for f64 genes | f32 genes via the same f64-widening contract | this phase | non-breaking; engines untouched |

**Deprecated/outdated:** nothing relevant. (Compiler warnings `f64::EPSILON`/`f64::NEG_INFINITY` "deprecated" appear in this toolchain's output for pre-existing code; not in scope.)

## Assumptions Log

| # | Claim | Section | Risk if Wrong |
|---|-------|---------|---------------|
| A1 | The user accepts that f32 `with_real_value` clamps to gene bounds, creating an intentional asymmetry with f64 (f64 DE/CMA/Scatter leave bounds). It is the only way to meet F32-03 for engines without changing f64. | Pattern 1, Pitfall 2 | If rejected, engine bounds-safety for f32 needs engine edits (and would alter f64), contradicting D-02/F32-05 |
| A2 | For multi-range `Range<f32>`, `with_real_value` clamps to the **envelope** (min lo, max hi over all entries) while `bounds()` stays first-entry (D-05). Alternative: clamp to first entry for full consistency with PSO/EDA. | Pattern 1, Pitfall 9, Open Q1 | Envelope may allow values in gaps between disjoint ranges; first-entry may reject valid values from later ranges |
| A3 | A `dyn Any` downcast helper is preferable to adding defaulted methods to six public `*Convertible` traits | Pattern 2 | Style preference only; both satisfy D-02 |
| A4 | A pre-edit seeded f64 fingerprint (characterisation) test is worth adding because goldens don't cover DE/Scatter/EDA or most operators | Golden section | Extra work if the team considers goldens sufficient; low risk |
| A5 | Probe results (convergence floors) transfer to CI hardware/other seeds; thresholds in tests should still leave ≥10x margin | Empirical Results | Flaky tests if thresholds are set at observed worst-case |
| A6 | `Mutation::Value` panic on `(f32::MIN, f32::MAX)` is out of scope | Pitfall 7 | A hidden property test with full-range bounds would fail |
| A7 | Silent `1e39 → inf` on untrusted checkpoint JSON is out of scope for F32-04 (optional post-load finiteness validation) | Security | A tampered checkpoint can inject inf f32 genes |

## Open Questions

1. **Envelope vs first-entry clamp in f32 `with_real_value` for multi-range `Range<f32>` (A2).**
   - What we know: D-05 fixes `bounds()` = first entry; PSO/EDA clamp via `bounds()`; DE/CMA/Scatter need clamping inside `with_real_value`.
   - Unclear: which clamp the user prefers for disjoint multi-ranges.
   - Recommendation: envelope (never rejects a value valid in some range); document; confirm in discuss if desired. Empty `ranges` → finite check only.
2. **Is the f32-only clamp in `with_real_value` acceptable as documented asymmetry (A1)?** Recommendation: yes; document in `real_gene.rs` module doc and `docs/traits.md`.
3. **Should non-finite/degenerate *bounds* (inf, NaN) be guarded?** Pre-existing f64 panics (Value/Uniform). Recommendation: not in this phase; document.
4. **Does `docs/traits.md` get a brand-new `RealGene` section?** It currently has no RealGene text (grep: only `docs/engines.md`, `docs/pso.md`, `docs/cma.md`, `docs/eda.md` mention it, each as `RangeChromosome<f64>`). Recommendation: add section + update those four "Variable type" lines to mention f32.

## Environment Availability

| Dependency | Required By | Available | Version | Fallback |
|------------|------------|-----------|---------|----------|
| cargo / rustc | all tests | ✓ | cargo 1.100.1 (Homebrew), rustup stable 1.94.1 also present | — |
| `wasm32-unknown-unknown` check | CLAUDE.md WASM gate | ✗ (locally) | `rustup target list --installed` lists it but `cargo check --target wasm32-unknown-unknown` fails with `E0463 can't find crate for core` on both Homebrew cargo and `~/.cargo/bin/cargo +stable` | CI `.github/workflows/wasm-check.yml` enforces it (per CLAUDE.md); planner should schedule a human/CI confirmation checkpoint or `rustup target add wasm32-unknown-unknown --toolchain stable` |
| serde feature build | F32-04 | ✓ | `cargo test --features serde` ran | — |
| release build for goldens | F32-05 | ✓ | goldens passed (6.83 s warm) | — |

**Missing dependencies with no fallback:** none for planning. **With fallback:** local wasm32 check (use CI).

## Validation Architecture

### Test Framework
| Property | Value |
|----------|-------|
| Framework | Rust built-in harness (`cargo test`); integration tests aggregated per area |
| Config file | none; `Cargo.toml` `[profile.test] opt-level = 1` |
| Quick run command | `cargo test --test test_operations f32` / `cargo test --test test_engines f32` / `cargo test --test test_traits real_gene` / `cargo test --features serde --test test_observe f32` |
| Full suite command | `cargo test && cargo test --features serde && cargo clippy && cargo doc --no-deps` (plus `cargo test --test golden_tests`) |

### Phase Requirements → Test Map
| Req ID | Behavior | Test Type | Automated Command | File Exists? |
|--------|----------|-----------|-------------------|-------------|
| F32-01 | `RealGene` for `Range<f32>`/`MultiRangeGenotype<f32>`: round-trip `real_value`/`with_real_value`, `bounds()` first-entry, f64 API unchanged; each of 5 engines runs on f32 | unit + integration | `cargo test --test test_traits real_gene_f32` ; `cargo test --test test_engines f32` | ❌ Wave 0 |
| F32-02 | Operator × {f32,f64} coverage with exhaustive `match` on `Mutation`/`Crossover` (compile fails on new variant); every real variant executed for both types | integration | `cargo test --test test_operations f32_coverage` | ❌ Wave 0 |
| F32-03 | 1000-iteration bounds+finite property per operator on `Range<f32>` & `MultiRangeChromosome<f32>` incl. extreme bounds; NaN/inf **parameters** keep previous value; engines with optimum outside box keep `|gene| ≤ bound` for all 5 engines | integration | `cargo test --test test_operations f32_bounds` ; `cargo test --test test_engines f32_bounds` | ❌ Wave 0 |
| F32-04 | GA + 5 engines converge (gene error ≤ `F32_TOL·max(1,|x*|)` on off-grid optimum 0.1; sphere fitness `< 1e-3`); `Range<f32>` checkpoint save/load bitwise + resume | integration | `cargo test --test test_engines f32_converge` ; `cargo test --features serde --test test_observe f32` | ❌ Wave 0 |
| F32-05 | 4 golden tests byte-identical; pre-edit seeded f64 fingerprints unchanged | golden + characterisation | `cargo test --test golden_tests` ; `cargo test --test test_operations f64_fingerprint` | goldens ✅; fingerprints ❌ Wave 0 |

### Sampling Rate
- **Per task commit:** the area's quick command + `cargo test --test golden_tests` after any operator-file edit (locked phase gate).
- **Per wave merge:** `cargo test` and `cargo test --features serde`.
- **Phase gate:** full suite green + `cargo clippy` + `cargo doc --no-deps` (zero warnings) + wasm32 check (CI) before `/gsd-verify-work`.

### Wave 0 Gaps
- [ ] f64 fingerprint characterisation test captured **before** any source edit (`tests/operations/test_f64_fingerprint.rs`) — covers F32-05 beyond the 4 goldens.
- [ ] `tests/operations/test_f32_coverage.rs` (+ bounds in same or sibling file), registered in `tests/test_operations.rs`.
- [ ] `tests/traits/test_real_gene_f32.rs`, registered in `tests/test_traits.rs`.
- [ ] `tests/engines/test_f32_engines.rs`, registered in `tests/test_engines.rs` (covers CMA, PSO, DE, Scatter, EDA, Ga, MultiRange).
- [ ] `tests/observe/test_checkpoint_f32.rs`, registered in `tests/test_observe.rs`, `#![cfg(feature = "serde")]`.
- [ ] No framework install needed.

## Security Domain

`security_enforcement` config: `.planning/config.json` does not exist, so treated as enabled.

### Applicable ASVS Categories
| ASVS Category | Applies | Standard Control |
|---------------|---------|-----------------|
| V2 Authentication | no | — |
| V3 Session Management | no | — |
| V4 Access Control | no | — |
| V5 Input Validation | yes (numeric) | Reject non-finite narrowing results; clamp in f64 before `as f32`; no panics on bad parameters |
| V6 Cryptography | no | — |
| V8/V12 Data & File handling | marginal | Checkpoint JSON is untrusted input if shared |

### Known Threat Patterns for this stack
| Pattern | STRIDE | Standard Mitigation |
|---------|--------|---------------------|
| NaN/inf poisoning of population (sorting/selection undefined, JSON `null`) | Tampering / DoS | f32 guard keeps previous finite value (D-01) |
| Tampered checkpoint with out-of-range number (`1e39` deserialises to f32 `inf`; `null` fails) | Tampering | Optional post-load `is_finite` check; not required by F32-04 (A7) |
| `random_range` panic from degenerate/non-finite bounds | DoS | Pre-existing for f64; document or pre-validate bounds (Open Q3) |

## Sources

### Primary (HIGH confidence — read/run this session)
- `/Users/luis/PROYECTOS/genetic-algorithms/src/traits/real_gene.rs` (trait + f64 impls, full file)
- `src/operations.rs` (`Crossover` enum 142-228; `Mutation` enum and params), `src/operations/crossover.rs` (try_* dispatchers, factory, multi-parent), `src/operations/mutation.rs` (dispatch, `factory*`)
- `src/operations/mutation/{gaussian,cauchy,levy_flight,uniform,self_adaptive_gaussian,polynomial,non_uniform,differential,creep,value}.rs`, `src/operations/crossover/{sbx,arithmetic,blend_alpha}.rs` (+ grep of undx/spx/pcx bodies)
- `src/types/chromosomes/{range,multi_range}.rs`, `src/types/genotypes/{range,multi_range}.rs`
- `src/engines/{de/mutation.rs,de/crossover.rs,scatter/engine.rs,cma/engine.rs,pso/engine.rs,eda/engine.rs}` (gene read/write/clamp sites)
- `src/observe/checkpoint.rs`, `tests/engines/warm_starting/test_warm_starting.rs` (resume pattern), `tests/golden_tests.rs`, `tests/golden/*.txt`, `src/rng.rs` doc
- `tests/test_{operations,engines,traits,observe}.rs` (aggregator wiring), `Cargo.toml`, `.planning/research/PITFALLS.md` #12-#15
- Scratch-copy probes 1-8 (convergence, floor, bounds, operators, serde, multirange, goldens) — scratch dir only, repo untouched

### Secondary / Tertiary
- None (no web research needed; purely in-repo plus empirical verification).

## Metadata

**Confidence breakdown:**
- Standard stack: HIGH — zero new deps, locked.
- Architecture (choke-point design): HIGH — implemented and run in a scratch copy; goldens pass.
- Operator inventory & gaps: HIGH — read each file and ran every operator.
- Engine tolerances: HIGH for sphere/shifted-sphere (5 seeds, 3 optima); MEDIUM for Rastrigin-type multimodal assertions (stochastic, avoid).
- Pitfalls: HIGH (most reproduced).

**Research date:** 2026-12-10
**Valid until:** 30 days (stable code; invalidated if operators/engines are refactored upstream)
