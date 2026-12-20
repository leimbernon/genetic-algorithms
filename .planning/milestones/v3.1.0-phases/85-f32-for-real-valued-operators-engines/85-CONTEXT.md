# Phase 85: f32 for Real-Valued Operators & Engines - Context

**Gathered:** 2026-12-10
**Status:** Ready for planning

<domain>
## Phase Boundary

Users can run every real-valued mutation/crossover operator and every `RealGene` engine (DE, Scatter Search, CMA-ES, PSO, EDA) on `Range<f32>` / `MultiRangeGenotype<f32>` genes with the same ergonomics as f64. All existing f64 behaviour stays byte-identical (golden tests). Requirements F32-01..F32-05, GitHub #293 part 1 (do not close #293 — Phase 86 finishes it). GP f32 is Phase 86, not here.

</domain>

<decisions>
## Implementation Decisions

### Carried forward (locked at roadmap creation — do not re-open)
- `RealGene` keeps its f64 API (`real_value() -> f64`, `with_real_value(f64)`, `bounds() -> Option<(f64, f64)>`); f32 impls added via macro beside the f64 impls.
- Engine internal state (CMA-ES covariance, PSO velocity, EDA model, DE state) stays f64.
- Clamp in f64, then narrow to f32.
- f32 code paths are added beside f64 code so golden-test RNG draw order is untouched.
- Tests use f32 tolerances (`F32_TOL`, ~1e-4 relative), never f64 tolerances.
- Zero new dependencies (no `num-traits`); reuse the existing `*Convertible` pattern.
- Phase gate: run `cargo test --test golden_tests` after every operator change.

### Non-finite handling
- **D-01:** When an operator or engine step produces a NaN/±inf value for an f32 gene, the value is rejected and the gene **keeps its previous valid value**. No panic, no `GaError`, no clamping of NaN to a bound. Finite out-of-range values are still clamped (in f64, then narrowed).
- **D-02:** The keep-old-value guard applies to the **f32 path only**. f64 paths are not changed (byte-identical golden tests take priority over symmetry).

### Engine precision floor
- **D-03:** If CMA-ES / PSO / Scatter Search cannot converge within `F32_TOL` on the f32 benchmark (because they re-read state from f32-quantised genes), **loosen the tolerance for that engine**, tuned from test results, and document the precision floor in the engine's/`RealGene` rustdoc. **No f64 shadow state in this phase.** A shadow state is a future follow-up.

### Coverage test scope
- **D-04:** The operator × gene-type coverage test covers **f32 and f64 only** (f64 baseline, f32 new). Integer `Range` types are out of scope for this matrix.

### Multi-range bounds
- **D-05:** `RealGene::bounds()` for `Range<f32>` **mirrors f64**: it returns the first `(lo, hi)` entry, widened to f64. The limitation is documented, as it is for f64. No envelope across multiple entries.

### Claude's Discretion
- How the coverage test fails when an operator is missing (e.g. an exhaustive `match` on the `Mutation`/`Crossover` enums that fails to compile when a variant is added, or an enumerated list checked at test time). Prefer the compile-time option if it is cheap.
- Exact per-engine tolerance values (empirical).
- Choice of f32 benchmark function (e.g. Sphere/Rastrigin, matching the f64 engine tests).
- Where the non-finite guard lives: one shared helper in the narrowing step, or per operator.

</decisions>

<canonical_refs>
## Canonical References

**Downstream agents MUST read these before planning or implementing.**

### Milestone planning
- `.planning/ROADMAP.md` §"Phase 85" — goal, success criteria, notes, phase gate
- `.planning/REQUIREMENTS.md` — F32-01..F32-05
- `.planning/research/SUMMARY.md` — f32 track summary, research flag on engine tolerances
- `.planning/research/PITFALLS.md` — f32 traps (clamp before `as f32`, non-finite, serde_json non-finite f32, rand empty-range panic)
- `.planning/research/ARCHITECTURE.md` — `RealGene` widening pattern, integration points
- `.planning/research/STACK.md` — zero-new-deps constraint

### Code
- `src/traits/real_gene.rs` — trait + f64 impls; the f32 macro impls go here; module doc to update
- `docs/traits.md` — docs to update for f32 `RealGene`
- `tests/golden_tests.rs`, `tests/golden/` — byte-identical f64 guard

</canonical_refs>

<code_context>
## Existing Code Insights

### Reusable Assets
- `*Convertible` traits plus `try_type!(f32)`, already used by the operators: `src/operations/mutation/{cauchy,non_uniform,gaussian,polynomial,levy_flight,differential,uniform,self_adaptive_gaussian}.rs` and `src/operations/crossover/{sbx,arithmetic,spx,blend_alpha,undx,pcx}.rs`.
- `src/operations/mutation/creep.rs` (generic `creep_mutation<T>`) and `src/operations/mutation/value.rs` (`creep_mutate(step: f64)` impls) need checking for an f32 impl.
- `tests/operations/test_mutation_differential.rs` already has `make_f32_population` and an f32 differential test, a template for the f32 fixtures.

### Established Patterns
- `RealGene` impls for `Range<f64>` / `MultiRangeGenotype<f64>` (`src/traits/real_gene.rs:54,79`). The f32 versions are the same with `as f64` / `as f32` conversions.
- CMA-ES already guards its mean against NaN/Inf (`src/engines/cma/engine.rs:808`) and clamps (`:892`).
- WASM: every change must pass `cargo check --target wasm32-unknown-unknown`.

### Integration Points
- Engines: `src/engines/{de,scatter,cma,pso,eda}/engine.rs`, all generic over `RealGene` genes.
- Checkpoint round-trip (`serde` feature): `src/observe/checkpoint.rs`.

</code_context>

<specifics>
## Specific Ideas

No specific requirements. Open to standard approaches within the decisions above.

</specifics>

<deferred>
## Deferred Ideas

- f64 shadow state for CMA-ES/PSO/Scatter on f32 genes, only if the documented precision floor proves insufficient (future milestone).
- Integer `Range` types in the operator coverage matrix.

</deferred>

---

*Phase: 85-f32-for-real-valued-operators-engines*
*Context gathered: 2026-12-10*
