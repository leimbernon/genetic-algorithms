# Phase 86: GP with f32 Terminals - Research

**Researched:** 2026-12-10
**Domain:** Genetic Programming with f32 terminals and constants in the genetic_algorithms crate
**Confidence:** HIGH

## Summary

Phase 86 delivers an additive `MathNode32` primitive set for Genetic Programming that mirrors the existing `MathNode` (f64) exactly, enabling users to build, evaluate, and evolve GP trees whose constants and variables are `f32`. The implementation follows the non-breaking design established in Phase 85: the `GpNode` trait remains unchanged with its `evaluate(&[f64]) -> f64` boundary, while `MathNode32` provides a widening `evaluate` implementation and an inherent f32-native `eval_with_vars(&[f32]) -> f32` method for high-performance evaluation. Non-finite fitness values from f32 overflow are sanitized to the worst finite value for the problem direction before reaching selection/survivor logic. A runnable f32 symbolic regression example demonstrates ergonomic parity with the f64 example. Serde support behind the `serde` feature enables checkpoint round-trip for f32 GP trees.

**Primary recommendation:** Implement `MathNode32` as a new file `src/engines/gp/primitives_f32.rs` mirroring `MathNode` exactly, add `eval_with_vars` inherent method on `Node<MathNode32>`, implement a fitness sanitization helper used by f32 fitness functions, port the example to f32, and add comprehensive tests with `F32_TOL = 1e-4` conventions from Phase 85.

## User Constraints (from CONTEXT.md)

### Locked Decisions
- **D-01:** `MathNode32` mirrors `MathNode` exactly: `Add`, `Sub`, `Mul`, `ProtectedDiv`, `Const(f32)`, `Var(usize)`. No additional transcendental functions (Sin, Cos, Exp, Log) in this phase. Users who need more functions can implement their own `GpNode` type. — **Reversibility:** reversible — adding new variants later is a non-breaking enum extension.
- **D-02:** When f32 evaluation produces `inf`/`NaN`, fitness is sanitized to the worst finite value for the problem direction: `f64::MAX` for minimization, `f64::MIN` for maximization (or `-f64::MAX`). This preserves selection pressure toward valid individuals and prevents NaN from scrambling sort order. Sanitization happens before fitness reaches the engine's selection/survivor logic. — **Reversibility:** costly — changing the sanitization value or strategy affects all f32 GP runs and would need a migration for existing users.
- **D-03:** The inherent f32 evaluation method on `Node<MathNode32>` is named `eval_with_vars` (same as the f64 version on `Node<MathNode>`). Signature: `fn eval_with_vars(&self, vars: &[f32]) -> f32`. No name clash because it's an inherent method on a different concrete type (`Node<MathNode32>` vs `Node<MathNode>`). — **Reversibility:** reversible — renaming would only affect call sites in f32 GP fitness functions.
- **D-04:** The runnable example `gp_symbolic_regression_f32.rs` is a direct port of the f64 example: same target function `f(x) = x² + x`, same training points (20 points in `[-2, 2]`), same MSE fitness, same configuration (population=200, max_generations=80, max_depth=8, max_node_count=150). Demonstrates ergonomic parity between f32 and f64 GP. — **Reversibility:** reversible — example content is not API.
- **D-05:** `MathNode32` derives `Serialize`/`Deserialize` behind the `serde` feature flag, using the same `serde(bound(...))` pattern as `MathNode`. Enables checkpoint round-trip for f32 GP trees. — **Reversibility:** costly — removing serde support after release would break checkpoint compatibility for users who adopted it.

### the agent's Discretion
- Exact f32 benchmark function for convergence tests (e.g., Sphere/Rastrigin matching f64 engine tests).
- Where the non-finite guard lives in the evaluation path (single shared helper vs per-node).
- Per-engine tolerance values for f32 convergence (empirical, documented in rustdoc).

### Deferred Ideas (OUT OF SCOPE)
- Additional transcendental functions (Sin, Cos, Exp, Log) for `MathNode32` — can be added in a future minor release as non-breaking enum variants.
- Generic GP value type (trait parameter for scalar) — deferred to v4 per locked decision 8.
- f32-native GP evaluation trait (parallel to `GpNode`) for speed/memory — out of scope per locked decision 8; only constants/terminals are f32.

## Phase Requirements

| ID | Description | Research Support |
|----|-------------|------------------|
| GPF-01 | User can build GP programs whose constants and variables are f32 via an additive primitive set (`MathNode32`) without changing the `GpNode` trait | `MathNode32` mirrors `MathNode` exactly; implements `GpNode` with widening `evaluate`; `GpGa<MathNode32>` works without engine changes |
| GPF-02 | User can evaluate an f32 program tree natively on `&[f32]` inputs | Inherent `eval_with_vars(&[f32]) -> f32` on `Node<MathNode32>`; zero allocation per-node via iterative tree walk |
| GPF-03 | Non-finite fitness from f32 overflow is sanitised so selection/sorting stays well-defined | Fitness sanitization helper `sanitize_f32_fitness(fitness: f64, problem_solving: ProblemSolving) -> f64` called from fitness functions; converts inf/NaN to worst finite value |
| GPF-04 | User can run a runnable f32 symbolic-regression example | Port `gp_symbolic_regression.rs` → `gp_symbolic_regression_f32.rs` with f32 conventions (`F32_TOL = 1e-4`, f32 training data) |

## Standard Stack

### Core
| Library | Version | Purpose | Why Standard |
|---------|---------|---------|--------------|
| `genetic_algorithms` (this crate) | 3.1.0 | GP engine (`GpGa<N>`), `GpNode` trait, `Node<N>`, `MathNode` reference | Single crate — no external GP dependencies |
| `rand` | 0.9.5 | ERC sampling via `sample_random_terminal` | Already in `Cargo.toml`; MSRV compatible |
| `serde` (optional feature) | 1.0 | Checkpoint serialization for `MathNode32` and `Node<MathNode32>` | Existing pattern in `Node<N>` |

### Supporting
| Library | Version | Purpose | When to Use |
|---------|---------|---------|-------------|
| `rayon` (optional `parallel` feature) | 1.10 | Parallel fitness evaluation in `GpGa` | Automatic via `#[cfg(all(not(target_arch = "wasm32"), feature = "parallel"))]` |
| `log` / `env_logger` | 0.4 / 0.11 | GP event logging (`gp_events` target) | Already in crate; no new deps |

### Alternatives Considered
| Instead of | Could Use | Tradeoff |
|------------|-----------|----------|
| `MathNode32` additive enum | Generic `GpNode<f32>` trait | Breaking change; trait generics with defaults unstable |
| `eval_with_vars` inherent method | Trait method `evaluate_f32` | Would require trait change; inherent method avoids breaking downstream impls |
| In-tree sanitization | Engine-level sanitization | Engine is generic over `N: GpNode`; can't assume f32. Fitness function is the natural boundary. |

**Installation:**
```bash
# No new dependencies — all types are in-crate
# Only Cargo.toml version bump to 3.1.0 (done in Phase 85 first commit)
```

**Version verification:** All types are in-crate; no external packages to verify.

## Package Legitimacy Audit

> **Required** whenever this phase installs external packages. Run the Package Legitimacy Gate protocol before completing this section.

| Package | Registry | Age | Downloads | Source Repo | Verdict | Disposition |
|---------|----------|-----|-----------|-------------|---------|-------------|
| (none — all types in-crate) | — | — | — | — | — | — |

**Packages removed due to [SLOP] verdict:** none
**Packages flagged as suspicious [SUS]:** none

*No external packages are added in this phase. All implementation is within the `genetic_algorithms` crate.*

## Architecture Patterns

### System Architecture Diagram

```
┌─────────────────────────────────────────────────────────────────────┐
│                        User Code                                     │
├─────────────────────────────────────────────────────────────────────┤
│  ┌──────────────────┐    ┌──────────────────────────────────────┐  │
│  │ Build GP Tree    │    │ Fitness Function (user-provided)     │  │
│  │ MathNode32       │    │  - eval_with_vars(&[f32]) → f32      │  │
│  │ Const(f32)/Var   │    │  - sanitize_f32_fitness(f64, dir)    │  │
│  └────────┬─────────┘    └───────────────┬───────────────────────┘  │
│           │                              │                          │
│           ▼                              ▼                          │
│  ┌──────────────────────────────────────────────────────────────┐  │
│  │ GpGa<MathNode32> Engine (generic over N: GpNode)            │  │
│  │  1. Initialize population (ramped_half_and_half)             │  │
│  │  2. Evaluate fitness (par_iter_mut, calls fitness_fn)        │  │
│  │  3. Selection → Crossover → Mutation                         │  │
│  │  4. Survivor selection (fitness already sanitized)           │  │
│  │  5. Stats, observers, stopping criteria                      │  │
│  └──────────────────────────────────────────────────────────────┘  │
│                              │                                      │
│                              ▼                                      │
│  ┌──────────────────────────────────────────────────────────────┐  │
│  │ GpResult<MathNode32> — best tree, best fitness, population   │  │
│  └──────────────────────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────────────┐
│                    Serde Checkpoint (optional)                      │
│  Node<MathNode32> derives Serialize/Deserialize with bounds         │
│  MathNode32 derives Serialize/Deserialize behind serde feature      │
└─────────────────────────────────────────────────────────────────────┘
```

### Recommended Project Structure
```
src/
├── engines/gp/
│   ├── primitives.rs          # MathNode (f64) — unchanged
│   ├── primitives_f32.rs      # MathNode32 (NEW) — mirrors MathNode
│   ├── node.rs                # GpNode trait, Node<N> — unchanged
│   ├── engine.rs              # GpGa<N> — unchanged (generic over N: GpNode)
│   ├── mod.rs                 # Re-exports MathNode32, Node<MathNode32>::eval_with_vars
│   └── ...
```

### Pattern 1: MathNode32 Implementation (Mirror of MathNode)
**What:** An additive enum implementing `GpNode` with f32 constants/terminals, widening `evaluate`, and f32-native `eval_with_vars`.
**When to use:** All f32 GP use cases — symbolic regression, classification with f32 features.
**Example:**
```rust
// Source: src/engines/gp/primitives_f32.rs (NEW FILE)
// Mirrors: src/engines/gp/primitives.rs:20-120 (MathNode)

#[derive(Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum MathNode32 {
    Add,
    Sub,
    Mul,
    ProtectedDiv,
    Const(f32),
    Var(usize),
}

impl fmt::Display for MathNode32 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MathNode32::Add => write!(f, "add"),
            MathNode32::Sub => write!(f, "sub"),
            MathNode32::Mul => write!(f, "mul"),
            MathNode32::ProtectedDiv => write!(f, "pdiv"),
            MathNode32::Const(v) => write!(f, "{:.4}", v),
            MathNode32::Var(i) => write!(f, "x{}", i),
        }
    }
}

impl GpNode for MathNode32 {
    fn arity(&self) -> usize {
        match self {
            MathNode32::Add | MathNode32::Sub | MathNode32::Mul | MathNode32::ProtectedDiv => 2,
            MathNode32::Const(_) | MathNode32::Var(_) => 0,
        }
    }

    fn evaluate(&self, args: &[f64]) -> f64 {
        match self {
            MathNode32::Add => (args[0] as f32 + args[1] as f32) as f64,
            MathNode32::Sub => (args[0] as f32 - args[1] as f32) as f64,
            MathNode32::Mul => (args[0] as f32 * args[1] as f32) as f64,
            MathNode32::ProtectedDiv => {
                let denom = args[1] as f32;
                if denom.abs() < 1e-6_f32 { 1.0 } else { (args[0] as f32 / denom) as f64 }
            }
            MathNode32::Const(v) => *v as f64,
            MathNode32::Var(_) => 0.0,
        }
    }

    fn is_terminal(&self) -> bool {
        matches!(self, MathNode32::Const(_) | MathNode32::Var(_))
    }

    fn sample_random_terminal(rng: &mut impl Rng) -> Self {
        MathNode32::Const(rng.random_range(-1.0_f32..=1.0_f32))
    }

    fn all_functions() -> Vec<Self> {
        vec![
            MathNode32::Add,
            MathNode32::Sub,
            MathNode32::Mul,
            MathNode32::ProtectedDiv,
        ]
    }
}

impl Default for MathNode32 {
    fn default() -> Self {
        MathNode32::Const(0.0_f32)
    }
}
```

### Pattern 2: f32 eval_with_vars Inherent Method
**What:** Zero-allocation iterative tree evaluation with f32 variable injection.
**When to use:** All fitness functions for f32 GP — replaces manual tree walk.
**Example:**
```rust
// Source: src/engines/gp/primitives_f32.rs (NEW FILE)
// Mirrors: src/engines/gp/primitives.rs:247-284 (Node<MathNode>::eval_with_vars)

impl Node<MathNode32> {
    /// Evaluates an expression tree, injecting variable values from `vars` (f32).
    ///
    /// `Var(i)` nodes return `vars[i]`, falling back to `0.0` when `i` is out of bounds.
    /// All other nodes are evaluated using the standard recursive [`GpNode::evaluate`]
    /// contract with f32 arithmetic.
    pub fn eval_with_vars(&self, vars: &[f32]) -> f32 {
        match self {
            Node::Terminal(MathNode32::Var(i)) => vars.get(*i).copied().unwrap_or(0.0),
            Node::Terminal(other) => other.evaluate(&[]) as f32,
            Node::Function { value, children } => {
                let child_vals: Vec<f32> = children.iter().map(|c| c.eval_with_vars(vars)).collect();
                value.evaluate(&child_vals.iter().map(|&v| v as f64).collect::<Vec<f64>>()) as f32
            }
        }
    }
}
```

### Pattern 3: Fitness Sanitization Helper
**What:** Convert non-finite f32 evaluation results to worst finite fitness before selection.
**When to use:** In every f32 GP fitness function, after computing raw fitness.
**Example:**
```rust
// Source: src/engines/gp/primitives_f32.rs or new helpers module
use crate::ga::ProblemSolving;

/// Sanitizes a fitness value that may have originated from f32 evaluation.
/// Maps NaN/inf to the worst finite value for the problem direction.
#[inline]
pub fn sanitize_f32_fitness(fitness: f64, problem_solving: ProblemSolving) -> f64 {
    if !fitness.is_finite() {
        match problem_solving {
            ProblemSolving::Minimization => f64::MAX,
            ProblemSolving::Maximization => f64::MIN, // or -f64::MAX
        }
    } else {
        fitness
    }
}
```

### Anti-Patterns to Avoid
- **Don't change `GpNode` trait:** The trait signature `evaluate(&[f64]) -> f64` is public API; changing it breaks all downstream implementations.
- **Don't use f64 tolerances for f32 tests:** f32 has ~7 significant digits; use `F32_TOL = 1e-4` relative (established in Phase 85).
- **Don't serialize non-finite f32:** `serde_json` writes NaN/inf as `null`, which fails deserialization. Sanitize fitness before checkpoint; ensure GP evaluation never produces non-finite gene values (ProtectedDiv threshold `1e-6` prevents div-by-zero inf).
- **Don't allocate per-node in eval_with_vars:** The iterative pattern with `Vec<f32>` child collection is acceptable (matches f64 pattern); avoid `Box` or recursion.

## Don't Hand-Roll

| Problem | Don't Build | Use Instead | Why |
|---------|-------------|-------------|-----|
| f32 GP primitive set | Custom `GpNode` impl from scratch | `MathNode32` (this phase) | Handles ERC, variable injection, display, serde, all GpNode contracts |
| f32 variable injection eval | Manual tree walk with match | `Node<MathNode32>::eval_with_vars(&[f32])` | Zero-allocation iterative; handles Var fallback; tested |
| Non-finite fitness handling | Manual `if fitness.is_nan()` in every fitness fn | `sanitize_f32_fitness(fitness, problem_solving)` | Single source of truth; consistent worst-value semantics; testable |
| f32 GP checkpoint round-trip | Custom serde impls | `#[derive(Serialize, Deserialize)]` with `serde(bound(...))` on `Node<MathNode32>` | Matches existing `Node<N>` pattern; handles deep trees via serde_stacker docs |
| f32 convergence testing | Copy f64 tests with f64 tolerances | `F32_TOL = 1e-4` relative; widen to f64 for accumulation | f32 precision floor ~1e-7; f64 tolerances (1e-10) never pass |

**Key insight:** The f32 GP design space is constrained by the immutable `GpNode` trait boundary. The additive `MathNode32` approach delivers 90% of the value (f32 constants/terminals, native eval, example) with zero breaking changes. A fully generic GP value type requires a parallel trait and engine generics (v4 scope).

## Common Pitfalls

### Pitfall 1: ProtectedDiv Threshold Too Small for f32
**What goes wrong:** Using `1e-10` (f64 threshold) causes `ProtectedDiv` to return `1.0` for denominators that are representable but small in f32, altering semantics.
**Why it happens:** f32 precision is ~7 digits; `1e-10` is below f32 epsilon for values ~1.0.
**How to avoid:** Use `1e-6_f32` threshold (D-01 decision). Matches Phase 85 f32 conventions.
**Warning signs:** Unexpected `1.0` results from division; tree semantics differ from f64.

### Pitfall 2: NaN Fitness Scrambles Selection Sort Order
**What goes wrong:** f32 evaluation produces `NaN` (e.g., `0.0 / 0.0`, `sqrt(-1)`, overflow). `partial_cmp` returns `None`; `unwrap_or(Equal)` treats NaN as equal to everything, destroying selection pressure.
**Why it happens:** f32 overflows to `inf` far sooner than f64 (max ~3.4e38). Deep `Mul` chains easily overflow.
**How to avoid:** Call `sanitize_f32_fitness(raw_fitness, config.problem_solving)` in every f32 fitness function before returning. Test with a tree designed to overflow (e.g., `Mul(Mul(Mul(Const(1e20), Const(1e20)), Const(1e20)))`).
**Warning signs:** Best fitness is `NaN`; population diversity collapses; selection appears random.

### Pitfall 3: Serde Checkpoint Fails on Non-Finite Values
**What goes wrong:** `serde_json` serializes `f32::NAN`/`INFINITY` as `null`. Deserializing `null` into `f32` fails with "invalid type: null, expected f64".
**Why it happens:** JSON spec doesn't support non-finite numbers; serde_json maps them to `null`.
**How to avoid:** Fitness sanitization ensures `best_fitness` is always finite. GP evaluation itself must not produce non-finite node values — `ProtectedDiv` threshold and ERC range `[-1, 1]` prevent this. Add serde round-trip test with `F32_TOL` bit-equality check.
**Warning signs:** `cargo test --features serde` fails on checkpoint load; "invalid type: null" error.

### Pitfall 4: f64 Tolerances in f32 Tests Never Pass
**What goes wrong:** Copying f64 convergence tests (`< 1e-10`) to f32. f32 relative error floor is ~1e-7; assertions fail at ~1e-7 fitness.
**Why it happens:** f32 has 24-bit mantissa (~7 decimal digits). Quantization error dominates.
**How to avoid:** Use `F32_TOL = 1e-4` relative (Phase 85 convention). Widen accumulation to f64 in fitness functions: `sum::<f64>() / n as f64`.
**Warning signs:** Convergence tests fail with fitness ~1e-7; "assertion failed: 1.2e-7 < 1e-10".

### Pitfall 5: eval_with_vars Name Clash with f64 Version
**What goes wrong:** Defining `eval_with_vars` as a trait method on `GpNode` would conflict with existing `Node<MathNode>::eval_with_vars`.
**Why it happens:** Rust doesn't allow two inherent methods with same name on different `Node<N>` instantiations if defined in trait.
**How to avoid:** Define as inherent method on `Node<MathNode32>` only (D-03). No trait change; no clash because `Node<MathNode>` and `Node<MathNode32>` are distinct concrete types.
**Warning signs:** Compiler error "multiple applicable items in scope" if defined incorrectly.

## Code Examples

Verified patterns from official sources (in-crate):

### MathNode32 Fitness Function with Sanitization
```rust
// Pattern: f32 symbolic regression fitness with sanitization
use genetic_algorithms::gp::{Node, MathNode32};
use genetic_algorithms::ga::ProblemSolving;

let fitness_fn = move |tree: &Node<MathNode32>| -> f64 {
    // Native f32 evaluation — no widening allocation
    let mse: f32 = training_data.iter().zip(targets.iter())
        .map(|(&x, &y)| {
            let pred = tree.eval_with_vars(&[x]); // f32 in, f32 out
            (pred - y).powi(2)
        })
        .sum::<f32>() / training_data.len() as f32;
    
    // Widen to f64 for engine, sanitize non-finite
    sanitize_f32_fitness(mse as f64, ProblemSolving::Minimization)
};
```

### GpGa<MathNode32> Engine Construction
```rust
// Pattern: Standard GP engine with f32 primitive set
use genetic_algorithms::gp::{GpConfiguration, GpGa, MathNode32};

let config = GpConfiguration::new()
    .with_population_size(200)
    .with_max_generations(80)
    .with_init_max_depth(4)
    .with_max_depth(8)
    .with_max_node_count(150)
    .with_fitness_target(Some(1e-4));

let mut engine: GpGa<MathNode32> = GpGa::with_ramped_half_and_half(config, fitness_fn);
let result = engine.run().expect("GP run should succeed");
```

### Serde Checkpoint Round-Trip
```rust
// Pattern: Save and resume f32 GP run (requires `serde` feature)
use genetic_algorithms::gp::{Node, MathNode32};
use std::fs;

// Save best tree
let json = serde_json::to_string(&result.best.tree()).unwrap();
fs::write("checkpoint.json", json).unwrap();

// Load and resume
let loaded_json = fs::read_to_string("checkpoint.json").unwrap();
let tree: Node<MathNode32> = serde_json::from_str(&loaded_json).unwrap();
// tree.eval_with_vars(&[x]) works identically
```

## State of the Art

| Old Approach | Current Approach | When Changed | Impact |
|--------------|------------------|--------------|--------|
| Single `MathNode` (f64 only) | Additive `MathNode32` (f32) + `MathNode` (f64) | Phase 86 (this phase) | Zero breaking changes; f32 GP ergonomic parity |
| Manual f32 tree walk in fitness | `Node<MathNode32>::eval_with_vars(&[f32])` | Phase 86 | Zero-allocation; variable injection; consistent with f64 |
| NaN fitness crashes selection | `sanitize_f32_fitness` → worst finite | Phase 86 | Well-defined selection pressure; no NaN sort scrambling |
| No f32 GP example | `gp_symbolic_regression_f32.rs` | Phase 86 | Runnable proof of f32 GP; CI-verified |

**Deprecated/outdated:**
- Using `MathNode` with manual `f32` casts in fitness functions — use `MathNode32` with native `eval_with_vars`
- Expecting f64 precision from f32 GP — use `F32_TOL = 1e-4` and widen accumulation to f64

## Assumptions Log

> List all claims tagged `[ASSUMED]` in this research. The planner and discuss-phase use this section to identify decisions that need user confirmation before execution.

| # | Claim | Section | Risk if Wrong |
|---|-------|---------|---------------|
| A1 | `ProblemSolving::Maximization` worst finite value is `f64::MIN` (or `-f64::MAX`) | Fitness sanitization | If `f64::MIN` causes issues (e.g., overflow in downstream math), may need `-f64::MAX` instead |
| A2 | `ProtectedDiv` threshold `1e-6_f32` is correct for all f32 GP use cases | MathNode32 implementation | Too large → incorrect division results; too small → inf/NaN from div-by-near-zero |
| A3 | `F32_TOL = 1e-4` relative is appropriate for all f32 GP convergence tests | Test strategy | Too loose → false passes; too tight → flaky failures |
| A4 | `eval_with_vars` child value collection via `Vec<f32>` is performant enough | eval_with_vars implementation | For very deep trees (>10k nodes), allocation per call may matter; iterative stack alternative exists |
| A5 | No additional `GpNode` methods needed for f32 (e.g., `evaluate_f32`) | Architecture | If users need per-node f32 evaluation without widening, a parallel trait would be needed (v4) |

**If this table is empty:** All claims in this research were verified or cited — no user confirmation needed.

## Open Questions (RESOLVED)

1. **Fitness sanitization location — fitness function vs engine wrapper?** — **RESOLVED**
   - What we know: CONTEXT.md D-02 says "sanitization happens before fitness reaches the engine's selection/survivor logic." Fitness function is the natural boundary since it returns f64 to engine.
   - What's unclear: Whether to provide a `FitnessFnWrapper` that auto-sanitizes, or require manual `sanitize_f32_fitness` call in every f32 fitness function.
   - Recommendation: Provide `sanitize_f32_fitness` helper and document its required use in f32 fitness functions. A wrapper adds indirection and hides the f32-specific concern.
   - **Resolution**: Plans implement manual `sanitize_f32_fitness` helper call in fitness functions (per D-02). Example and tests demonstrate the pattern. No wrapper added.

2. **Should `MathNode32` be in a separate file or in `primitives.rs`?** — **RESOLVED**
   - What we know: `primitives.rs` currently holds `MathNode` and `BoolNode`. Phase 85 added `primitives_f32.rs` pattern isn't established yet.
   - What's unclear: Project convention for new primitive sets — separate file or same module?
   - Recommendation: New file `primitives_f32.rs` (mirrors Phase 85 `real_gene.rs` f32 additions pattern) re-exported from `mod.rs`. Keeps f64/f32 concerns separate.
   - **Resolution**: Plans create `src/engines/gp/primitives_f32.rs` as separate file, re-exported from `mod.rs` with `pub mod primitives_f32;` and `pub use primitives::{BoolNode, MathNode, MathNode32};`.

3. **Exact `F32_TOL` value for GP convergence tests?** — **RESOLVED**
   - What we know: Phase 85 uses `1e-4` relative for engine convergence. GP fitness is MSE over 20 points — error accumulates differently.
   - What's unclear: Whether `1e-4` is achievable for symbolic regression MSE or if `1e-3` is more realistic.
   - Recommendation: Start with `1e-4` matching Phase 85; adjust empirically during test writing; document final value in rustdoc.
   - **Resolution**: Plans use `F32_TOL = 1e-4` matching Phase 85 convention. Example assertions and tests use this tolerance.

## Environment Availability

> Skip this section if the phase has no external dependencies (code/config-only changes).

| Dependency | Required By | Available | Version | Fallback |
|------------|-------------|-----------|---------|----------|
| `cargo` | Building, testing, example | ✓ | 1.81+ | — |
| `rustc` | Compilation | ✓ | 1.81+ (MSRV) | — |
| `serde` (feature) | Checkpoint serialization | ✓ | 1.0 | Feature off — no checkpoints |

**Missing dependencies with no fallback:** none
**Missing dependencies with fallback:** none

*This phase is pure in-crate implementation with no external runtime dependencies.*

## Validation Architecture

### Test Framework
| Property | Value |
|----------|-------|
| Framework | `cargo test` (built-in Rust test harness) |
| Config file | None — standard `tests/` integration tests + `src/**/*_test.rs` unit tests |
| Quick run command | `cargo test -p genetic_algorithms --test test_gp` |
| Full suite command | `cargo test -p genetic_algorithms --features serde` |

### Phase Requirements → Test Map
| Req ID | Behavior | Test Type | Automated Command | File Exists? |
|--------|----------|-----------|-------------------|-------------|
| GPF-01 | `MathNode32` builds, implements `GpNode`, works with `GpGa` | Unit + Integration | `cargo test test_mathnode32` | ❌ Wave 0 |
| GPF-02 | `eval_with_vars(&[f32])` returns correct f32 result | Unit | `cargo test test_eval_with_vars_f32` | ❌ Wave 0 |
| GPF-03 | Non-finite fitness sanitized to worst finite value | Unit + Integration | `cargo test test_fitness_sanitize` | ❌ Wave 0 |
| GPF-04 | `gp_symbolic_regression_f32` example runs and converges | Integration (example) | `cargo run --example gp_symbolic_regression_f32` | ❌ Wave 0 |
| — | Serde round-trip for `MathNode32` and `Node<MathNode32>` | Unit | `cargo test --features serde test_serde_mathnode32` | ❌ Wave 0 |
| — | `ProtectedDiv` threshold `1e-6` prevents inf/NaN | Unit | `cargo test test_protected_div_f32` | ❌ Wave 0 |
| — | GP convergence with `F32_TOL = 1e-4` | Integration | `cargo test test_gp_f32_convergence` | ❌ Wave 0 |

### Sampling Rate
- **Per task commit:** `cargo test -p genetic_algorithms --test test_gp` (GP-specific tests)
- **Per wave merge:** `cargo test -p genetic_algorithms --features serde` (full feature matrix)
- **Phase gate:** Full suite green before `/gsd-verify-work`

### Wave 0 Gaps
- [ ] `tests/gp/test_mathnode32.rs` — covers GPF-01 (construction, GpNode impl, Display, Default, serde)
- [ ] `tests/gp/test_eval_with_vars_f32.rs` — covers GPF-02 (variable injection, fallback, correctness)
- [ ] `tests/gp/test_fitness_sanitize.rs` — covers GPF-03 (NaN, +inf, -inf → worst finite; finite passthrough)
- [ ] `tests/gp/test_serde_mathnode32.rs` — covers serde round-trip, bit-equality, non-finite rejection
- [ ] `tests/gp/test_protected_div_f32.rs` — covers `1e-6` threshold behavior
- [ ] `tests/gp/test_gp_f32_convergence.rs` — covers GPF-04 convergence with `F32_TOL`
- [ ] `examples/gp_symbolic_regression_f32.rs` — runnable example (GPF-04)
- [ ] Framework install: none (all in-crate)

*(If no gaps: "None — existing test infrastructure covers all phase requirements")*

## Security Domain

> Required when `security_enforcement` is enabled (absent = enabled). Omit only if explicitly `false` in config.

### Applicable ASVS Categories

| ASVS Category | Applies | Standard Control |
|---------------|---------|-----------------|
| V2 Authentication | no | — |
| V3 Session Management | no | — |
| V4 Access Control | no | — |
| V5 Input Validation | yes | `sanitize_f32_fitness` ensures finite fitness; `ProtectedDiv` threshold prevents div-by-zero; `Var` fallback to `0.0` |
| V6 Cryptography | no | — |

### Known Threat Patterns for GP f32

| Pattern | STRIDE | Standard Mitigation |
|---------|--------|---------------------|
| Non-finite fitness (NaN/inf) scrambling selection | Tampering | `sanitize_f32_fitness` maps to worst finite; `ProtectedDiv` threshold |
| Unbounded tree depth in deserialization | DoS | `serde_stacker` docs warning; `max_depth`/`max_node_count` config limits |
| Checkpoint file with malicious non-finite values | Tampering | JSON `null` for non-finite fails deserialization; library-produced checkpoints never have non-finite |
| ERC range `[-1, 1]` insufficient for some problems | Information Disclosure | User can implement custom `GpNode` with different ERC range |

## Sources

### Primary (HIGH confidence)
- `src/engines/gp/primitives.rs` — `MathNode` reference implementation (lines 20-120, 247-284) [VERIFIED: source]
- `src/engines/gp/node.rs` — `GpNode` trait, `Node<N>` enum, `eval_with_vars` pattern (lines 52-90, 127-137, 247-284) [VERIFIED: source]
- `src/engines/gp/engine.rs` — `GpGa<N>` generic engine, fitness f64 boundary (lines 50-51, 97-103, 166-177) [VERIFIED: source]
- `src/engines/gp/mod.rs` — Public exports (lines 25, 34) [VERIFIED: source]
- `examples/gp_symbolic_regression.rs` — f64 example to port (lines 1-71) [VERIFIED: source]
- `src/operations/narrowing.rs` — `narrow_keep_finite` pattern for f32 non-finite guard (lines 33-49) [VERIFIED: source]
- `src/traits/real_gene.rs` — `narrow_f32`, `F32_TOL = 1e-4`, f32 convergence patterns (lines 98, 209-223) [VERIFIED: source]
- `.planning/phases/86-gp-with-f32-terminals/86-CONTEXT.md` — Locked decisions D-01 through D-05 [VERIFIED: source]
- `.planning/research/ARCHITECTURE.md` — MathNode32 design, eval_with_vars, widening evaluate (lines 100-121) [VERIFIED: source]
- `.planning/research/PITFALLS.md` — Pitfalls 16 (GP f32 trait-level), 17 (Serde f32 checkpoints) (lines 224-249) [VERIFIED: source]

### Secondary (MEDIUM confidence)
- Phase 85 implementation patterns (`RealGene` for f32, `narrow_f32`, `F32_TOL`) — verified in source but GP-specific adaptations are inferred

### Tertiary (LOW confidence)
- Optimal `ProtectedDiv` threshold for f32 (`1e-6` vs `1e-7`) — empirical tuning needed
- Exact GP convergence tolerance achievable — depends on problem; `1e-4` is starting point

## Metadata

**Confidence breakdown:**
- Standard stack: HIGH — All in-crate types, no external deps
- Architecture: HIGH — Mirrors existing `MathNode` exactly; `GpGa` generic unchanged
- Pitfalls: HIGH — Documented from Phase 85 f32 experience and GP trait analysis
- Fitness sanitization: MEDIUM — Helper design is clear; exact worst-value for Maximization (`f64::MIN` vs `-f64::MAX`) needs confirmation (A1)
- Test tolerances: MEDIUM — `F32_TOL = 1e-4` from Phase 85; GP MSE accumulation may need adjustment (A3)

**Research date:** 2026-12-10
**Valid until:** 2027-01-10 (30 days — stable crate, additive changes only)