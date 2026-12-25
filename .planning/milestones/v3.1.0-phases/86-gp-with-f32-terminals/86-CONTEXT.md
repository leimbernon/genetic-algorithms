# Phase 86: GP with f32 Terminals - Context

**Gathered:** 2026-12-10
**Status:** Ready for planning

<domain>
## Phase Boundary

Users can build, evaluate and evolve Genetic Programming trees whose constants and variables are `f32`, without any change to the existing `GpNode` trait or to f64 GP code. This phase delivers an additive `MathNode32` primitive set, native `&[f32]` evaluation via `eval_with_vars`, non-finite fitness sanitisation so selection/sorting stays well-defined, and a runnable f32 symbolic-regression example. Requirements GPF-01..GPF-04, GitHub #293 part 2 (closes the issue once verified). Fitness stays f64; generic GP value type deferred to v4.

</domain>

<decisions>
## Implementation Decisions

### MathNode32 function set
- **D-01:** `MathNode32` mirrors `MathNode` exactly: `Add`, `Sub`, `Mul`, `ProtectedDiv`, `Const(f32)`, `Var(usize)`. No additional transcendental functions (Sin, Cos, Exp, Log) in this phase. Users who need more functions can implement their own `GpNode` type. — **Reversibility:** reversible — adding new variants later is a non-breaking enum extension.

### Non-finite fitness sanitization
- **D-02:** When f32 evaluation produces `inf`/`NaN`, fitness is sanitized to the worst finite value for the problem direction: `f64::MAX` for minimization, `f64::MIN` for maximization (or `-f64::MAX`). This preserves selection pressure toward valid individuals and prevents NaN from scrambling sort order. Sanitization happens before fitness reaches the engine's selection/survivor logic. — **Reversibility:** costly — changing the sanitization value or strategy affects all f32 GP runs and would need a migration for existing users.

### f32 eval_with_vars naming
- **D-03:** The inherent f32 evaluation method on `Node<MathNode32>` is named `eval_with_vars` (same as the f64 version on `Node<MathNode>`). Signature: `fn eval_with_vars(&self, vars: &[f32]) -> f32`. No name clash because it's an inherent method on a different concrete type (`Node<MathNode32>` vs `Node<MathNode>`). — **Reversibility:** reversible — renaming would only affect call sites in f32 GP fitness functions.

### Example scope
- **D-04:** The runnable example `gp_symbolic_regression_f32.rs` is a direct port of the f64 example: same target function `f(x) = x² + x`, same training points (20 points in `[-2, 2]`), same MSE fitness, same configuration (population=200, max_generations=80, max_depth=8, max_node_count=150). Demonstrates ergonomic parity between f32 and f64 GP. — **Reversibility:** reversible — example content is not API.

### Serde support for MathNode32
- **D-05:** `MathNode32` derives `Serialize`/`Deserialize` behind the `serde` feature flag, using the same `serde(bound(...))` pattern as `MathNode`. Enables checkpoint round-trip for f32 GP trees. — **Reversibility:** costly — removing serde support after release would break checkpoint compatibility for users who adopted it.

### the agent's Discretion
- Exact f32 benchmark function for convergence tests (e.g., Sphere/Rastrigin matching f64 engine tests).
- Where the non-finite guard lives in the evaluation path (single shared helper vs per-node).
- Per-engine tolerance values for f32 convergence (empirical, documented in rustdoc).

</decisions>

<canonical_refs>
## Canonical References

**Downstream agents MUST read these before planning or implementing.**

### Milestone planning
- `.planning/ROADMAP.md` §"Phase 86" — goal, success criteria, notes, phase gate
- `.planning/REQUIREMENTS.md` — GPF-01..GPF-04
- `.planning/research/SUMMARY.md` — GP f32 scope, research flag on design spike
- `.planning/research/PITFALLS.md` — Pitfall 16: GP f32 is a trait-level problem, Pitfall 17: Serde of f32 and checkpoints
- `.planning/research/ARCHITECTURE.md` — MathNode32 design, eval_with_vars, widening evaluate

### Code
- `src/engines/gp/node.rs` — `GpNode` trait (unchanged), `Node<N>` recursive enum
- `src/engines/gp/primitives.rs` — `MathNode` (f64 reference implementation to mirror)
- `src/engines/gp/engine.rs` — `GpGa<N>` engine, fitness plumbing
- `src/engines/gp/mod.rs` — public re-exports
- `examples/gp_symbolic_regression.rs` — f64 example to port
- `docs/traits.md` — `RealGene` and `GpNode` docs to update for f32

</canonical_refs>

<code_context>
## Existing Code Insights

### Reusable Assets
- `MathNode` implementation in `src/engines/gp/primitives.rs:20-120` — exact pattern to mirror for `MathNode32`
- `Node<MathNode>::eval_with_vars(&[f64]) -> f64` in `src/engines/gp/primitives.rs:247-284` — pattern for f32 inherent method
- `GpGa<MathNode>` example in `examples/gp_symbolic_regression.rs` — example to port
- `GpNode` trait in `src/engines/gp/node.rs:52-90` — unchanged, f32 impls use widening `evaluate(&[f64]) -> f64`

### Established Patterns
- Primitive node enums derive `Clone, Debug`, implement `Display`, `Default` (`Const(0.0)`), and `GpNode`
- `ProtectedDiv` threshold: `1e-10` for f64, `1e-6` for f32 (adjust for precision)
- `Var(usize)` terminal returns `0.0` from `GpNode::evaluate` (fallback); actual values injected via `eval_with_vars`
- `Node<N>` has iterative `depth()`, `node_count()`, and custom iterative `Drop` — no changes needed for `N = MathNode32`

### Integration Points
- `GpGa<N: GpNode>` engine is generic — `GpGa<MathNode32>` works without engine changes
- Fitness function signature: `Fn(&Node<N>) -> f64` — stays f64; f32 evaluation happens inside fitness fn via `eval_with_vars(&[f32])`
- Non-finite fitness sanitization must happen before fitness reaches selection/survivor code
- Checkpoint/serde: `Node<N>` already derives `Serialize`/`Deserialize` with proper bounds

</code_context>

<specifics>
## Specific Ideas

- The f32 example should use `F32_TOL` (~1e-4 relative) for assertions, matching Phase 85 conventions.
- `MathNode32::ProtectedDiv` should use `1e-6_f32` threshold (f32-appropriate) rather than `1e-10`.
- Non-finite sanitization: implement as a helper `sanitize_f32_fitness(fitness: f64, problem_solving: ProblemSolving) -> f64` called from the fitness function wrapper or engine.
- The example should demonstrate both the f32 `eval_with_vars` path and confirm the best program prints correctly.

</specifics>

<deferred>
## Deferred Ideas

- Additional transcendental functions (Sin, Cos, Exp, Log) for `MathNode32` — can be added in a future minor release as non-breaking enum variants.
- Generic GP value type (trait parameter for scalar) — deferred to v4 per locked decision 8.
- f32-native GP evaluation trait (parallel to `GpNode`) for speed/memory — out of scope per locked decision 8; only constants/terminals are f32.

</deferred>

---

*Phase: 86-gp-with-f32-terminals*
*Context gathered: 2026-12-10*