# Stack Research

**Domain:** Rust evolutionary-computation library, milestone v3.1.0 (f32 genes, pluggable local search, local-search observability, permutation local search)
**Researched:** 2026-12-10
**Confidence:** HIGH (verified against Cargo.toml, Cargo.lock, the vendored rand 0.9.5 source, the crates.io API, and the in-repo code)

## Bottom Line

**v3.1.0 needs zero new crates and zero Cargo.toml dependency changes.** Everything required already exists in the dependency graph or in `std`. The work is entirely in-crate trait and type work, plus one new `[[bench]]` entry and one new `[[example]]` entry (manifest metadata only).

| Concern | Decision |
|---------|----------|
| New dependencies | None |
| `rand` | Stay on `0.9.x` (locked 0.9.5). Do NOT move to 0.10. |
| `SmallRng` | Already available. `small_rng` is a default feature of rand 0.9 and `Cargo.toml` uses default features. Already used in `src/rng.rs`. |
| `num-traits` | Do NOT add. Extend the existing in-crate `*Convertible` widening pattern (`f32 <-> f64`). |
| `web-time` | Do NOT add. `Option<std::time::Instant>` compiles on wasm32; only `Instant::now()` panics, and it is never called there. |
| `metrics` / `tracing` | No version change. Stay on `metrics 0.24`, `tracing 0.1`. |
| Benchmarks | `divan 0.1.21` (already a dev-dep). Add a `[[bench]]` entry only. |
| MSRV | Stays `1.81.0`. Nothing proposed raises it. |

## Recommended Stack

### Core Technologies (all existing, unchanged)

| Technology | Version (locked) | Purpose in v3.1.0 | Why Recommended |
|------------|------------------|-------------------|-----------------|
| `rand` | 0.9.5 (`"0.9.2"` in manifest) | `SmallRng` in `LocalSearchContext`; `random_range` / `random::<f64>()` for SA acceptance and neighbour sampling | `SmallRng` is already the crate's RNG type (`rng::make_rng() -> SmallRng`). Putting `&mut SmallRng` in the public `LocalSearchContext` reuses it. It is concrete (not `dyn RngCore`), so the trait stays object-safe and generic-free. Verified `small_rng` is in rand 0.9's `default` feature list. |
| `std::time::Instant` | std | `LocalSearchContext::deadline: Option<Instant>` | The spec asks for `Option<Instant>`. The type exists on `wasm32-unknown-unknown`; only `now()` / `elapsed()` panic there. Existing code already uses the "un-gated type, gated instantiation" pattern. |
| `rayon` | 1.12.0 (optional, `parallel` feature) | Parallel local-search application across individuals | Existing, feature-gated with the combined `all(not(wasm32), feature = "parallel")` cfg. Reuse that gate. |
| `metrics` | 0.24.6 (optional, `observer-metrics`) | Emit local-search metrics from `MetricsObserver::on_local_search` | The facade is public API for downstream recorders. Bumping to 0.25 forces users to match recorder versions, which is wrong for a minor release. |
| `tracing` | 0.1.44 (optional, `observer-tracing`) | Emit a local-search event or span field from `TracingObserver::on_local_search` | Existing. |
| `serde` | 1.x (optional) | `LocalSearchStats` serialisation inside `GenerationStats` and checkpoints | Existing. Use `#[cfg_attr(feature = "serde", serde(default))]` on the new `GenerationStats` field, as the earlier added fields do, so old checkpoints still deserialise. |

### Supporting Libraries

None to add. If a later phase feels pressure to add one, the answer is no:

| Need | Satisfied by | Notes |
|------|--------------|-------|
| f32/f64 numeric abstraction | Existing in-crate traits (`SbxConvertible`, `GaussianConvertible`, `PolynomialConvertible`, `BlendConvertible`, `ArithmeticConvertible`, `NonUniformConvertible`), all of which already have `impl ... for f32` | All real-valued operators are already f32-capable; they widen to f64 internally. |
| Exp/ln for SA acceptance and cooling | `f64::exp`, `f64::powf`, `f64::ln` (std) | Works on wasm32 (compiler-builtins supplies them). No `libm` needed. |
| Per-call deterministic RNG | `rng::make_rng()` or `SmallRng::seed_from_u64` | See "Integration Points". |

### Development Tools

| Tool | Purpose | Notes |
|------|---------|-------|
| `divan 0.1.21` (dev-dep, existing) | Bench for permutation local search | Add `[[bench]] name = "local_search"` with `harness = false`. No `required-features`. Mirror the existing `benches/*.rs` style. Only `benches/de.rs` is feature-gated (`benchmarks`) and that is not needed here. |
| `cargo check --target wasm32-unknown-unknown --lib` | wasm gate | Already enforced by `.github/workflows/wasm-check.yml` (default, `serde`, `visualization`). Run locally per CLAUDE.md. |
| `[[example]] tsp_local_search` | TSP example | Add `required-features = ["logging"]`, consistent with the other examples. |

## Integration Points (stack-level, per feature)

### 1. f32 genes (#293): no dependency change, trait impls only

- **`RealGene` stays f64-typed (`real_value() -> f64`, `with_real_value(f64)`, `bounds() -> Option<(f64,f64)>`).** Add `impl RealGene for Range<f32>` and `impl RealGene for MultiRangeGenotype<f32>`. These are distinct concrete types from the f64 impls, so coherence is fine. Changing the trait to be generic over the scalar type would be a breaking change, and a `RealGene<F>`-style rewrite would touch DE, CMA-ES, PSO, EDA and Scatter. A widening adapter achieves the goal with no signature changes.
- Widening f32 to f64 is lossless. Narrowing `with_real_value(v as f32)` can round a value to just outside `[lo, hi]` (for example a clamped f64 bound that is not representable in f32), so **clamp after narrowing**, against the gene's own f32 bounds. `as f32` of an out-of-range f64 yields `±inf`, so also reject or clamp non-finite values.
- Operator side: `SbxConvertible`, `GaussianConvertible`, `PolynomialConvertible`, `BlendConvertible`, `ArithmeticConvertible` and `NonUniformConvertible` already have `f32` impls. `ValueMutable` is already implemented for `RangeChromosome<f32>`. The remaining work is a sweep of the sites that are f64-only: Cauchy, Lévy and Uniform go through `RealValuedMutation for Range<T>` bounded on the Convertible traits (check that bound resolves for `f32`), multi-parent crossover (UNDX/SPX/PCX), the engines that call `real_value()`, and the `niching` distance code, which uses `T: Into<f64>` (that is satisfied by `f32`).
- **Do not add `num-traits`.** It appears in `Cargo.lock` only transitively (it is not a direct dependency). Adding it as a public bound (`T: Float`) would also leak a third-party trait into the public API surface. The in-crate Convertible pattern is already the project convention.
- **GP (`GpGa`)**: `GpNode::evaluate(&self, args: &[f64]) -> f64` is f64-typed and `Node<MathNode>` uses `Const(f64)`. Changing the trait signature is breaking. Stack-neutral options, in order of preference:
  1. Keep `GpNode` as is, and ship an f32-terminal node type (for example `MathNodeF32 { Const(f32), ... }`) that stores f32 constants and widens in `evaluate`. Fitness stays f64 regardless. No new crate.
  2. A generic `MathNode<T>` would also work, but changing the existing `MathNode` to a generic type can break inference at call sites such as `MathNode::Const(1.0)`. If chosen, it must be a new name, not a retrofit.
  3. Do NOT change the `GpNode::evaluate` signature.

### 2. `ChromosomeLocalSearch<U>` + `LocalSearchContext` (#294): no dependency change

- `LocalSearchContext<'a> { rng: &'a mut SmallRng, generation: usize, deadline: Option<Instant> }`. Recommend `#[non_exhaustive]` plus a `LocalSearchContext::new(...)` constructor so fields can be added later without a major bump.
- **Object safety:** the trait method must take the context by value or `&mut`, with no generic methods, no `Self: Sized` returns, and `U` as the trait parameter, so it can be stored as `Arc<dyn ChromosomeLocalSearch<U> + Send + Sync>`. This mirrors the existing `Option<Arc<dyn LocalSearchOperator<U>>>` field style, and `Send + Sync` is required because it is used across rayon threads.
- **wasm:** `deadline` is `None` on wasm32. Compute it only inside `#[cfg(not(target_arch = "wasm32"))]`, and never call `Instant::now()` / `elapsed()` unconditionally. Document that deadline checks are no-ops on wasm.
- **Determinism:** `rng::make_rng()` bumps a global atomic counter, so calling it inside a rayon `par_iter` makes the seed-to-individual mapping depend on thread scheduling. To keep per-call determinism, draw one `u64` per individual from a single sequential RNG before the parallel section, then `SmallRng::seed_from_u64(s)` inside the closure. This needs no new dependency.
- Keep the new `with_local_search_operator` builder additive (new `Ga` field defaulting to `None`). The existing `LocalSearch` enum, `LocalSearchMode` and `LocalSearchApplicationStrategy` must stay untouched.

### 3. `LocalSearchStats` + `on_local_search` (#295): no dependency change

- Add `Option<LocalSearchStats>` to `GenerationStats` with `serde(default)` (it derives `Debug, Clone`, so give `LocalSearchStats` those derives plus `Default`, and serde derive under the feature).
- `GaObserver::on_local_search(&self, ...)` with an empty default body (the established forward-compat pattern). **Update `CompositeObserver` to forward the new hook**, otherwise fan-out silently drops it. `LogObserver` should also emit it.
- Zero-overhead rule: measure time and compute stats only when `self.observer.is_some()` or stats collection is on, with `Instant::now()` gated as `#[cfg(not(target_arch = "wasm32"))]`. The existing `let t_x: Option<Instant> = if self.observer.is_some() { ... }` template in `src/engines/ga/mod.rs` is the pattern to copy.
- `TracingObserver` (`tracing 0.1`) and `MetricsObserver` (`metrics 0.24`) just add a method. No API in either crate is needed beyond what the existing impls already use.
- `GenerationStats` has no `#[non_exhaustive]`, so a new public field is technically breaking for anyone building it with a struct literal. The project has done this before (earlier `serde(default)` fields), but check that `GenerationStats { .. }` literals are not used in tests, examples or docs, and mention it in CHANGELOG/MIGRATION. Prefer a constructor or `Default` going forward.

### 4. Permutation local search (#296): no dependency change

- `PermutationHillClimbing` (Swap / Insertion / TwoOpt / Mixed, First / BestImprovement) and `SimulatedAnnealing` (geometric cooling `T_k = T_0 * alpha^k`) implement the new `ChromosomeLocalSearch<UniqueChromosome<T>>`. They need only `rand::Rng` (`random_range`, `random::<f64>()` for the `exp(-delta/T)` acceptance test) and `f64::exp` / `powf`.
- Reuse existing performance conventions: in-place `dna_mut()` / `set_gene()`, no `dna().to_vec()` in the inner loop, and a pre-sized scratch buffer for Insertion/TwoOpt moves instead of reallocating per neighbour.
- SA needs no wall-clock. Terminate on iteration budget and on `ctx.deadline` when `Some`. This keeps it deterministic and wasm-safe.

## Installation

```bash
# No new dependencies for v3.1.0.
# Cargo.toml changes are limited to:
#   version = "3.1.0"                     (first commit on the milestone branch, per CLAUDE.md)
#   [[bench]]   name = "local_search"   harness = false
#   [[example]] name = "tsp_local_search"  required-features = ["logging"]
```

## Alternatives Considered

| Recommended | Alternative | When to Use Alternative |
|-------------|-------------|-------------------------|
| Stay on `rand 0.9` | Upgrade to `rand 0.10` (0.10.5 published 2026-12-09) | Only in a future major (v4.0). `SmallRng` is in the public `LocalSearchContext`, and rand types appear in public operator and `ChromosomeLocalSearch` signatures, so a rand major bump is a breaking change for downstream users. |
| Concrete `&mut SmallRng` in the context | `&mut dyn RngCore`, or a generic `R: Rng` | `dyn RngCore` is possible but loses `Rng` extension methods through the unsized type in some cases and diverges from the crate's `make_rng()` convention. A generic `R` breaks object safety. Choose `dyn RngCore` only if users need to inject their own RNG. The spec explicitly requires `SmallRng`. |
| Widening `*Convertible` pattern (existing) | `num-traits` (`Float`, `NumCast`, `ToPrimitive`) | If the crate ever wants a generic `RealGene<F: Float>` in a major version. Not worth a dependency and a public-API leak now. |
| `Option<std::time::Instant>` | `web-time 1.1.0` | If wasm callers actually need working deadlines in the browser. `web-time` also needs `wasm-bindgen`/`js-sys`, and its `Instant` is a different type on wasm than `std::time::Instant`, which would change the public `LocalSearchContext` type between targets. Defer unless there is demand, and then do it as a feature-gated addition. |
| New `MathNodeF32` or a generic `MathNode<T>` under a new name | Change `GpNode::evaluate` to a generic scalar | Only in a major version. |

## What NOT to Use

| Avoid | Why | Use Instead |
|-------|-----|-------------|
| `num-traits` as a direct dependency | New public bound and dependency for something the in-crate `Convertible` traits already do | Extend the `*Convertible` impls and the `RealGene` widening impls |
| `web-time` | Different `Instant` type on wasm vs native, extra `wasm-bindgen` surface, and the crate is stale (last release 2024-03) | `Option<std::time::Instant>`, with `None` on wasm |
| `rand 0.10`, `metrics 0.25`, `getrandom 0.4` bumps | Public-API-visible or ecosystem-visible, so semver-hostile in a minor release. The wasm `getrandom 0.3 + wasm_js` setup is correct for rand 0.9. | Keep current pins |
| `std::time::Instant::now()` in local-search / observer code without a `cfg` gate | Panics on `wasm32-unknown-unknown` | `#[cfg(not(target_arch = "wasm32"))]` around instantiation, as in `src/engines/ga/mod.rs` |
| Bare `par_iter()` or a `not(wasm32)`-only gate for rayon | Breaks the `parallel` feature toggle | `#[cfg(all(not(target_arch = "wasm32"), feature = "parallel"))]` + the `any(...)` sequential twin |
| `rng::make_rng()` inside a parallel closure when reproducibility matters | The atomic counter order depends on scheduling, so seeded runs diverge | Pre-draw per-individual seeds sequentially, then `SmallRng::seed_from_u64` |
| A new `observer-*` or `local-search` feature flag | The hook is a default no-op method, and the local search lives in the core crate with no optional deps. A flag adds CI matrix cost for nothing. | Always-on, zero overhead via the `Option::None` branch |
| Changing the `GpNode::evaluate` / `RealGene::real_value` signatures to generic | Breaking change (minor release) | Widening adapters and new node types |

## Stack Patterns by Variant

**If a feature is native-only (deadline, timing, parallelism):**
- Gate the instantiation, keep the type un-gated, and give a sequential or `None` fallback for wasm32.
- Because `wasm-check.yml` runs `cargo check --lib` only, tests, benches and examples are not compiled for wasm. Keep `Instant` use in benches and examples, not in `src/`.

**If seeded reproducibility is a requirement:**
- `SmallRng` is explicitly non-portable (rand docs: "non-portable, any future library version may replace the algorithm"). It is `Xoshiro256++` on 64-bit targets and `Xoshiro128++` on 32-bit targets, **so seeded runs on wasm32 differ from native for the same seed**. Document this. It is not a bug introduced by v3.1.0, but the `LocalSearchContext` makes `SmallRng` part of the public contract, so call it out in rustdoc.

## Version Compatibility

| Package | Compatible With | Notes |
|---------|-----------------|-------|
| `rand 0.9.5` | MSRV 1.63 (crate), project MSRV 1.81.0 | OK. `small_rng`, `std_rng`, `os_rng`, `thread_rng` are all default features. |
| `getrandom 0.3.x` + `wasm_js` | `rand 0.9` | Already wired under `[target.'cfg(target_arch = "wasm32")'.dependencies]`. Unchanged. |
| `rand_core 0.9.5` | `rand 0.9.5` | A `rand_core 0.10` also sits in the local registry cache, but only because rand 0.10 exists upstream. It is not in this project's lockfile. |
| `metrics 0.24.6` | `observer-metrics` feature | Latest is 0.25.1. Staying on 0.24 is deliberate. |
| `divan 0.1.21` | Latest 0.1.21 | Up to date. |

## Sources

- `/Users/luis/PROYECTOS/genetic-algorithms/Cargo.toml` and `Cargo.lock` (HIGH): rand 0.9.5, rand_core 0.9.5, getrandom 0.3.4, rayon 1.12.0, tracing 0.1.44, metrics 0.24.6, divan 0.1.21; `num-traits 0.2.19` present only transitively (`cargo tree -i num-traits` finds no direct dependent).
- Vendored `rand-0.9.5/Cargo.toml` and `src/rngs/small.rs` (HIGH): `default = [std, std_rng, os_rng, small_rng, thread_rng]`; `SmallRng` is Xoshiro128++ on 32-bit and Xoshiro256++ on 64-bit; documented as non-portable.
- crates.io API (HIGH, fetched 2026-12-10): rand 0.10.5 current stable; web-time 1.1.0 (last updated 2024-03-01); num-traits 0.2.19; metrics 0.25.1; divan 0.1.21; getrandom 0.4.4.
- `/Users/luis/PROYECTOS/genetic-algorithms/src/rng.rs`, `src/traits/real_gene.rs`, `src/engines/gp/node.rs`, `src/operations/crossover/sbx.rs`, `src/operations/mutation/*.rs`, `src/types/chromosomes/range.rs`, `src/stats.rs`, `src/engines/ga/mod.rs`, `.github/workflows/wasm-check.yml` (HIGH): the existing patterns cited above.
- Not independently verified (MEDIUM): that `Instant::now()` is the only `std::time::Instant` operation that panics on `wasm32-unknown-unknown`. This is well established, and the repo's existing wasm CI and gating pattern already depends on it.

---
*Stack research for: genetic_algorithms v3.1.0 (f32 support and pluggable local search)*
*Researched: 2026-12-10*
