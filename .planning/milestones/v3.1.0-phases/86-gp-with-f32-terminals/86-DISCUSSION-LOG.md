# Phase 86: GP with f32 Terminals - Discussion Log

> **Audit trail only.** Do not use as input to planning, research, or execution agents.
> Decisions are captured in CONTEXT.md — this log preserves the alternatives considered.

**Date:** 2026-12-10
**Phase:** 86-gp-with-f32-terminals
**Areas discussed:** MathNode32 function set, Non-finite fitness sanitization, f32 eval_with_vars naming, Example scope, Serde support for MathNode32

---

## MathNode32 function set

| Option | Description | Selected |
|--------|-------------|----------|
| Mirror MathNode exactly (Recommended) | Add, Sub, Mul, ProtectedDiv, Const(f32), Var(usize) only — exact parallel to MathNode. Keeps API surface minimal and maintenance simple. | ✓ |
| Mirror MathNode + transcendental functions | Add Sin, Cos, Exp, Log (and maybe Pow, Sqrt) as additional f32-native variants. More expressive for symbolic regression but increases maintenance burden. | |
| Minimal core only | Just Add, Sub, Mul, ProtectedDiv, Const(f32) — no Var. Users add Var via their own node type. Simplest but less ergonomic. | |

**User's choice:** Mirror MathNode exactly (Recommended)
**Notes:** The research recommends mirroring MathNode to keep the f32 path additive and parallel. Adding more functions would require maintaining two separate primitive sets. The GpNode trait is unchanged, so users can always implement their own f32 nodes if needed.

---

## Non-finite fitness sanitization

| Option | Description | Selected |
|--------|-------------|----------|
| Worst finite per ProblemSolving (Recommended) | Minimization → f64::MAX, Maximization → f64::MIN (or -f64::MAX). Clear semantics, preserves selection pressure toward valid individuals. | ✓ |
| Fixed large finite value | Map all non-finite to a single large value (e.g., 1e30 for min, -1e30 for max). Simpler but doesn't distinguish min vs max direction naturally. | |
| Skip individual entirely | Don't add non-finite individuals to the population at all. Cleanest population but may reduce diversity and is a behavior change from f64 GP. | |

**User's choice:** Worst finite per ProblemSolving (Recommended)
**Notes:** f32 overflows to ±inf and NaN much sooner than f64 (max ~3.4e38). A Mul chain in a deep tree can easily overflow. NaN fitness reaches survivor/selection code that sorts with partial_cmp().unwrap_or(Equal), which silently scrambles order. The research recommends mapping to the worst finite value for the problem direction.

---

## f32 eval_with_vars naming

| Option | Description | Selected |
|--------|-------------|----------|
| Same name: eval_with_vars (Recommended) | Node<MathNode32>::eval_with_vars(&[f32]) -> f32 — consistent API, users don't need to remember different method names. No clash because it's a different concrete type. | ✓ |
| Distinct name: eval_with_vars_f32 | Explicitly named to avoid any confusion with the f64 version. More verbose but unambiguous. | |

**User's choice:** Same name: eval_with_vars (Recommended)
**Notes:** The f64 version is Node<MathNode>::eval_with_vars(&[f64]) -> f64. Since MathNode32 is a different concrete type, Node<MathNode32>::eval_with_vars(&[f32]) -> f32 would be an inherent method on a different type — no name clash. The research uses the same name for consistency.

---

## Example scope

| Option | Description | Selected |
|--------|-------------|----------|
| Direct port of f64 example (Recommended) | Same target function f(x)=x²+x, same training points, same config. Demonstrates that f32 GP works identically to f64 GP from the user's perspective. | ✓ |
| f32-specific demonstration | Show something unique to f32 — e.g., precision limits, overflow handling, or a problem where f32 is naturally sufficient (like embedded/ML contexts). More interesting but less of a parity test. | |
| Both | Keep the direct port as the main example, add a second example showing f32-specific behavior. More comprehensive but more maintenance. | |

**User's choice:** Direct port of f64 example (Recommended)
**Notes:** The f64 example rediscover f(x)=x²+x with MSE fitness. A direct port shows ergonomic parity and serves as a smoke test. An f32-specific example could show precision effects or demonstrate the f32 eval path. Research suggests direct port for parity.

---

## Serde support for MathNode32

| Option | Description | Selected |
|--------|-------------|----------|
| Yes, mirror MathNode serde (Recommended) | Add #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))] with the same serde(bound(...)) pattern. Enables checkpoint round-trip for f32 GP trees. | ✓ |
| No serde for now | Skip serde support initially. Can be added later if users request checkpointing f32 GP trees. Reduces initial scope. | |

**User's choice:** Yes, mirror MathNode serde (Recommended)
**Notes:** MathNode derives Serialize/Deserialize when the serde feature is enabled. This allows GP trees to be checkpointed and resumed. MathNode32 should have the same capability for f32 GP trees. The serde bounds would be the same pattern as MathNode.

---

## the agent's Discretion

- Exact f32 benchmark function for convergence tests (e.g., Sphere/Rastrigin matching f64 engine tests).
- Where the non-finite guard lives in the evaluation path (single shared helper vs per-node).
- Per-engine tolerance values for f32 convergence (empirical, documented in rustdoc).

## Deferred Ideas

- Additional transcendental functions (Sin, Cos, Exp, Log) for MathNode32 — can be added in a future minor release as non-breaking enum variants.
- Generic GP value type (trait parameter for scalar) — deferred to v4 per locked decision 8.
- f32-native GP evaluation trait (parallel to GpNode) for speed/memory — out of scope per locked decision 8; only constants/terminals are f32.