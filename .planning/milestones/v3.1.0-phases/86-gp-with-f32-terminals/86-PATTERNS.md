# Phase 86: GP with f32 Terminals - Pattern Map

**Mapped:** 2026-12-10
**Files analyzed:** 5 (new/modified)
**Analogs found:** 5 / 5

## File Classification

| New/Modified File | Role | Data Flow | Closest Analog | Match Quality |
|-------------------|------|-----------|----------------|---------------|
| `src/engines/gp/primitives_f32.rs` | module/primitive-set | request-response | `src/engines/gp/primitives.rs` (MathNode) | exact |
| `src/engines/gp/mod.rs` | config/re-export | request-response | `src/engines/gp/mod.rs` (existing) | exact (modify in place) |
| `examples/gp_symbolic_regression_f32.rs` | example | request-response | `examples/gp_symbolic_regression.rs` | exact |
| `tests/gp.rs` (new tests) | test | request-response | `tests/gp.rs` (existing MathNode tests) | exact |
| `src/engines/gp/primitives.rs` (add helper) | utility | transform | `src/traits/real_gene.rs` (`narrow_f32`) | role-match |

## Pattern Assignments

### `src/engines/gp/primitives_f32.rs` (module, request-response)

**Analog:** `src/engines/gp/primitives.rs` (lines 19-120, 247-284)

**Imports pattern** (lines 1-15 of primitives.rs):
```rust
use super::node::{GpNode, Node};
use rand::Rng;
use std::fmt;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
```

**MathNode32 enum definition** (mirrors MathNode lines 20-49, with f32):
```rust
/// Arithmetic primitive set for symbolic regression (f32 precision).
///
/// | Variant | Arity | Description |
/// |---------|-------|-------------|
/// | `Add` | 2 | `args[0] + args[1]` |
/// | `Sub` | 2 | `args[0] - args[1]` |
/// | `Mul` | 2 | `args[0] * args[1]` |
/// | `ProtectedDiv` | 2 | `args[0] / args[1]`; returns `1.0` when `args[1].abs() < 1e-6` |
/// | `Const(f32)` | 0 | constant value (ERC) |
/// | `Var(usize)` | 0 | variable placeholder; actual value injected by fitness fn |
#[derive(Clone, Debug)]
#[cfg_attr(
    feature = "serde",
    derive(Serialize, Deserialize),
    serde(bound(
        serialize = "MathNode32: Serialize",
        deserialize = "MathNode32: for<'de> Deserialize<'de>"
    ))
)]
pub enum MathNode32 {
    /// Binary addition.
    Add,
    /// Binary subtraction.
    Sub,
    /// Binary multiplication.
    Mul,
    /// Protected division — returns 1.0 when the denominator is near zero.
    ProtectedDiv,
    /// Ephemeral random constant (ERC).
    Const(f32),
    /// Variable placeholder. Index selects which input variable to use.
    ///
    /// **Variable injection:** Call [`Node::<MathNode32>::eval_with_vars`] instead of
    /// the standard recursive `evaluate` path. `eval_with_vars(&vars)` substitutes
    /// `vars[i]` for every `Var(i)` node automatically. Calling the plain `evaluate`
    /// on a `Var` node returns `0.0` (fallback — no args are passed to a terminal).
    Var(usize),
}
```

**Display impl** (mirrors lines 51-62):
```rust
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
```

**GpNode impl** (mirrors lines 64-109, with f32 math and 1e-6 threshold):
```rust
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
                let a = args[0] as f32;
                let b = args[1] as f32;
                if b.abs() < 1e-6_f32 {
                    1.0
                } else {
                    (a / b) as f64
                }
            }
            MathNode32::Const(v) => *v as f64,
            // Var(i) is a terminal (arity 0) — args is always empty when called via
            // the standard recursive evaluate path. Use Node::<MathNode32>::eval_with_vars
            // to evaluate trees that contain Var nodes with runtime variable values.
            MathNode32::Var(_) => 0.0,
        }
    }

    fn is_terminal(&self) -> bool {
        matches!(self, MathNode32::Const(_) | MathNode32::Var(_))
    }

    /// Returns a fresh ephemeral random constant sampled from [-1.0, 1.0] (f32).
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
```

**Default impl** (mirrors lines 111-120):
```rust
impl Default for MathNode32 {
    fn default() -> Self {
        MathNode32::Const(0.0_f32)
    }
}
```

**eval_with_vars inherent method** (mirrors lines 247-284, with f32):
```rust
impl Node<MathNode32> {
    /// Evaluates an expression tree, injecting variable values from `vars`.
    ///
    /// `Var(i)` nodes return `vars[i]`, falling back to `0.0` when `i` is out of
    /// bounds. All other nodes are evaluated using the standard recursive
    /// [`GpNode::evaluate`] contract (which widens to f64 and narrows back).
    ///
    /// Use this method (rather than a manual tree walk) whenever trees may contain
    /// `Var` terminals.
    ///
    /// # Example
    ///
    /// ```rust,no_run
    /// // no_run: eval_with_vars example — illustrative API usage
    /// use genetic_algorithms::gp::{Node, MathNode32};
    ///
    /// // Tree represents "x0 + x1"
    /// let tree: Node<MathNode32> = Node::Function {
    ///     value: MathNode32::Add,
    ///     children: vec![
    ///         Box::new(Node::Terminal(MathNode32::Var(0))),
    ///         Box::new(Node::Terminal(MathNode32::Var(1))),
    ///     ],
    /// };
    /// let result = tree.eval_with_vars(&[3.0_f32, 5.0_f32]);
    /// assert!((result - 8.0_f32).abs() < 1e-6);
    /// ```
    pub fn eval_with_vars(&self, vars: &[f32]) -> f32 {
        match self {
            Node::Terminal(MathNode32::Var(i)) => vars.get(*i).copied().unwrap_or(0.0_f32),
            Node::Terminal(other) => other.evaluate(&[]) as f32,
            Node::Function { value, children } => {
                let child_vals: Vec<f32> =
                    children.iter().map(|c| c.eval_with_vars(vars)).collect();
                // Widen to f64 for GpNode::evaluate, then narrow result
                let args_f64: Vec<f64> = child_vals.iter().map(|&v| v as f64).collect();
                value.evaluate(&args_f64) as f32
            }
        }
    }
}
```

---

### `src/engines/gp/mod.rs` (config/re-export, request-response)

**Analog:** `src/engines/gp/mod.rs` (lines 1-34, existing file to modify)

**Add re-export** (after line 33 `pub use primitives::{BoolNode, MathNode};`):
```rust
pub use primitives::{BoolNode, MathNode, MathNode32};
```

**Add module declaration** (after line 25 `pub mod primitives;`):
```rust
pub mod primitives_f32;
```

---

### `examples/gp_symbolic_regression_f32.rs` (example, request-response)

**Analog:** `examples/gp_symbolic_regression.rs` (lines 1-71)

**Full example pattern** (direct port with f32 types):
```rust
/*!
# Genetic Programming: Symbolic Regression (f32)

GP symbolic regression using `GpGa<MathNode32>` to rediscover the function
`f(x) = x² + x`. The fitness function is mean squared error over 20 training
points in `[-2, 2]`. Lower MSE is better (minimization).

Expression trees use `MathNode32` built-ins: `Add`, `Sub`, `Mul`, `ProtectedDiv`,
`Const(f32)` (ERC), and `Var(0)` (the input variable `x`). Variable values are
injected at evaluation time via `Node::<MathNode32>::eval_with_vars`.

Run with:
```sh
cargo run --example gp_symbolic_regression_f32
```
*/

use genetic_algorithms::gp::{GpConfiguration, GpGa, MathNode32, Node};
use genetic_algorithms::rng;

/// Target function: f(x) = x² + x
fn target(x: f32) -> f32 {
    x * x + x
}

fn main() {
    let _ = env_logger::try_init();
    rng::set_seed(Some(42));

    // 20 evenly-spaced training points in [-2, 2]
    let training: Vec<f32> = (0..20).map(|i| -2.0_f32 + i as f32 * (4.0_f32 / 19.0)).collect();
    let targets: Vec<f32> = training.iter().map(|&x| target(x)).collect();

    let fitness_fn = move |tree: &Node<MathNode32>| -> f64 {
        let mse: f32 = training
            .iter()
            .zip(targets.iter())
            .map(|(&x, &y)| {
                let pred = tree.eval_with_vars(&[x]);
                (pred - y).powi(2)
            })
            .sum::<f32>()
            / training.len() as f32;
        // Sanitize non-finite fitness before returning f64
        if !mse.is_finite() {
            f64::MAX // minimization -> worst finite value
        } else {
            mse as f64
        }
    };

    let config = GpConfiguration::new()
        .with_population_size(200)
        .with_max_generations(80)
        .with_init_max_depth(4)
        .with_max_depth(8)
        .with_max_node_count(150)
        .with_fitness_target(Some(1e-4));

    let mut engine: GpGa<MathNode32> = GpGa::with_ramped_half_and_half(config, fitness_fn);

    println!("== GP Symbolic Regression (f32): f(x) = x² + x ==");
    println!("population=200, max_generations=80, target_mse=1e-4");
    println!("------------------------------------------------");

    let result = engine.run().expect("GP engine run should succeed");

    println!("Generations: {}", result.generations);
    println!("Best MSE:    {:.8}", result.best_fitness);
    println!("Best expr:   {}", result.best);
    assert!(
        result.best_fitness.is_finite(),
        "best_fitness must be finite"
    );
    assert!(result.best_fitness >= 0.0, "MSE must be non-negative");
}
```

---

### `tests/gp.rs` (test, request-response) — new tests to add

**Analog:** `tests/gp.rs` (lines 156-190 `test_math_node_gp_node_impl`, lines 529-575 `test_serde_deep_tree`)

**MathNode32 GpNode impl tests** (add after `test_bool_node_gp_node_impl`):
```rust
#[test]
fn test_math_node32_gp_node_impl() {
    let mut rng = SmallRng::seed_from_u64(42);

    // Function nodes
    assert_eq!(MathNode32::Add.arity(), 2);
    assert!(!MathNode32::Add.is_terminal());

    // Terminal nodes
    assert_eq!(MathNode32::Const(7.0_f32).arity(), 0);
    assert!(MathNode32::Const(7.0_f32).is_terminal());
    assert_eq!(MathNode32::Var(0).arity(), 0);
    assert!(MathNode32::Var(0).is_terminal());

    // all_functions returns exactly 4 variants
    let fns = MathNode32::all_functions();
    assert_eq!(fns.len(), 4);

    // sample_random_terminal produces a terminal
    let t = MathNode32::sample_random_terminal(&mut rng);
    assert!(
        t.is_terminal(),
        "sample_random_terminal must return a terminal"
    );

    // ProtectedDiv returns 1.0 on near-zero denominator (f32 threshold 1e-6)
    assert_eq!(MathNode32::ProtectedDiv.evaluate(&[5.0, 0.0]), 1.0);
    assert!((MathNode32::ProtectedDiv.evaluate(&[6.0, 2.0]) - 3.0).abs() < 1e-10);

    // evaluate — math is f32 internally, widened to f64 at trait boundary
    assert_eq!(MathNode32::Add.evaluate(&[1.0, 2.0]), 3.0);
    assert_eq!(MathNode32::Sub.evaluate(&[5.0, 3.0]), 2.0);
    assert_eq!(MathNode32::Mul.evaluate(&[3.0, 4.0]), 12.0);
    assert_eq!(MathNode32::Const(7.0_f32).evaluate(&[]), 7.0);
}
```

**eval_with_vars tests** (add new test):
```rust
#[test]
fn test_math_node32_eval_with_vars() {
    // Tree represents "x0 + x1"
    let tree: Node<MathNode32> = Node::Function {
        value: MathNode32::Add,
        children: vec![
            Box::new(Node::Terminal(MathNode32::Var(0))),
            Box::new(Node::Terminal(MathNode32::Var(1))),
        ],
    };
    let result = tree.eval_with_vars(&[3.0_f32, 5.0_f32]);
    assert!((result - 8.0_f32).abs() < 1e-6);

    // Out-of-bounds index returns 0.0
    let result_oob = tree.eval_with_vars(&[3.0_f32]);
    assert!((result_oob - 3.0_f32).abs() < 1e-6); // x0=3, x1=0 (OOB)

    // Nested: (x0 * x1) + 2.0
    let tree2: Node<MathNode32> = Node::Function {
        value: MathNode32::Add,
        children: vec![
            Box::new(Node::Function {
                value: MathNode32::Mul,
                children: vec![
                    Box::new(Node::Terminal(MathNode32::Var(0))),
                    Box::new(Node::Terminal(MathNode32::Var(1))),
                ],
            }),
            Box::new(Node::Terminal(MathNode32::Const(2.0_f32))),
        ],
    };
    let result2 = tree2.eval_with_vars(&[3.0_f32, 4.0_f32]);
    assert!((result2 - 14.0_f32).abs() < 1e-6); // 3*4 + 2 = 14
}
```

**Serde round-trip test for MathNode32** (mirrors `test_serde_deep_tree` lines 529-575):
```rust
#[cfg(feature = "serde")]
#[test]
fn test_math_node32_serde_round_trip() {
    // Build a tree: (add (mul x0 2.0) x1)
    let tree: Node<MathNode32> = Node::Function {
        value: MathNode32::Add,
        children: vec![
            Box::new(Node::Function {
                value: MathNode32::Mul,
                children: vec![
                    Box::new(Node::Terminal(MathNode32::Var(0))),
                    Box::new(Node::Terminal(MathNode32::Const(2.0_f32))),
                ],
            }),
            Box::new(Node::Terminal(MathNode32::Var(1))),
        ],
    };
    let chr = GpChromosome::<MathNode32>::with_root(Box::new(tree));

    // Serialize with serde_stacker
    let mut out = Vec::<u8>::new();
    {
        let mut json_ser = serde_json::Serializer::new(&mut out);
        let stacker_ser = serde_stacker::Serializer::new(&mut json_ser);
        use serde::Serialize as _;
        chr.serialize(stacker_ser).expect("serialize must not overflow");
    }
    let json = String::from_utf8(out).expect("output must be valid UTF-8");

    // Deserialize with serde_stacker
    let restored: GpChromosome<MathNode32> = {
        let mut json_de = serde_json::Deserializer::from_str(&json);
        json_de.disable_recursion_limit();
        let stacker_de = serde_stacker::Deserializer::new(&mut json_de);
        use serde::Deserialize as _;
        GpChromosome::<MathNode32>::deserialize(stacker_de).expect("deserialize must not overflow")
    };

    // Verify structure preserved
    assert_eq!(restored.depth(), chr.depth());
    assert_eq!(restored.node_count(), chr.node_count());
    assert_eq!(restored.to_string(), chr.to_string());
}
```

**GpGa<MathNode32> integration test** (add after `test_gpga_run_symbolic_regression`):
```rust
#[test]
fn test_gpga_run_math_node32() {
    let config = GpConfiguration::new()
        .with_population_size(20)
        .with_max_generations(5)
        .with_init_max_depth(3)
        .with_max_depth(6)
        .with_max_node_count(50);

    let mut engine = GpGa::<MathNode32>::with_ramped_half_and_half(config, |tree| {
        // Fitness: evaluate at x=2.0, target = 2^2 + 2 = 6.0
        let pred = tree.eval_with_vars(&[2.0_f32]);
        let target = 6.0_f32;
        let mse = (pred - target).powi(2) as f64;
        if !mse.is_finite() { f64::MAX } else { mse }
    });

    let result = engine.run();
    assert!(result.is_ok(), "GpGa<MathNode32>::run() returned Err: {:?}", result.err());

    let result = result.unwrap();
    assert!(!result.best_fitness.is_nan(), "best_fitness should not be NaN");
    assert_eq!(result.generations, 5);
    assert_eq!(result.population.len(), 20);
}
```

---

### `src/engines/gp/primitives.rs` (utility, transform) — add non-finite fitness sanitization helper

**Analog:** `src/traits/real_gene.rs` (lines 194-223 `narrow_f32`)

**Add helper function** (at end of file, after `eval_with_vars` impl):
```rust
// ---------------------------------------------------------------------------
// Fitness sanitization for f32 GP evaluation
// ---------------------------------------------------------------------------

/// Sanitizes a fitness value computed from f32 evaluation, replacing non-finite
/// values with the worst finite value for the given optimization direction.
///
/// For minimization problems, returns `f64::MAX` (worst possible).
/// For maximization problems, returns `f64::MIN` (worst possible, i.e., -infinity equivalent).
///
/// # Arguments
///
/// * `fitness` - The raw fitness value from f32 evaluation (may be NaN or ±inf)
/// * `is_maximization` - `true` for maximization, `false` for minimization
///
/// # Returns
///
/// A guaranteed-finite `f64` fitness value suitable for selection/survivor logic.
#[inline]
pub fn sanitize_f32_fitness(fitness: f64, is_maximization: bool) -> f64 {
    if fitness.is_finite() {
        fitness
    } else if is_maximization {
        f64::MIN // worst for maximization
    } else {
        f64::MAX // worst for minimization
    }
}
```

**Usage in fitness function** (pattern for examples and tests):
```rust
let fitness_fn = move |tree: &Node<MathNode32>| -> f64 {
    let mse_f32: f32 = training
        .iter()
        .zip(targets.iter())
        .map(|(&x, &y)| {
            let pred = tree.eval_with_vars(&[x]);
            (pred - y).powi(2)
        })
        .sum::<f32>()
        / training.len() as f32;
    // Sanitize before returning f64
    sanitize_f32_fitness(mse_f32 as f64, false /* minimization */)
};
```

---

## Shared Patterns

### Primitive Node Enum Pattern
**Source:** `src/engines/gp/primitives.rs` (lines 20-120)
**Apply to:** `MathNode32` in `primitives_f32.rs`

```rust
#[derive(Clone, Debug)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize), serde(bound(...)))]
pub enum MathNode32 { Add, Sub, Mul, ProtectedDiv, Const(f32), Var(usize) }

impl fmt::Display for MathNode32 { ... }
impl GpNode for MathNode32 { ... }
impl Default for MathNode32 { fn default() -> Self { MathNode32::Const(0.0_f32) } }
```

### f32 ProtectedDiv Threshold
**Source:** CONTEXT.md D-01, ARCHITECTURE.md line 113
**Apply to:** `MathNode32::ProtectedDiv` in `GpNode::evaluate`

```rust
// f64 MathNode uses 1e-10
// f32 MathNode32 uses 1e-6 (adjusted for f32 precision)
if b.abs() < 1e-6_f32 { 1.0 } else { (a / b) as f64 }
```

### GpNode Trait Boundary (f64 widening)
**Source:** `src/engines/gp/node.rs` (line 62), ARCHITECTURE.md lines 108-115
**Apply to:** `MathNode32::evaluate` and `Node<MathNode32>::eval_with_vars`

```rust
// Trait requires f64 -> f64
fn evaluate(&self, args: &[f64]) -> f64 {
    // Internal math in f32, widen result
    (args[0] as f32 + args[1] as f32) as f64
}

// Inherent method uses native f32
pub fn eval_with_vars(&self, vars: &[f32]) -> f32 { ... }
```

### Serde with Bounds for Node<N>
**Source:** `src/engines/gp/node.rs` (lines 119-126), `src/engines/gp/chromosome.rs` (lines 89-95)
**Apply to:** `MathNode32` enum and automatic for `Node<MathNode32>`, `GpChromosome<MathNode32>`

```rust
#[cfg_attr(
    feature = "serde",
    derive(Serialize, Deserialize),
    serde(bound(
        serialize = "N: Serialize",
        deserialize = "N: for<'de> Deserialize<'de>"
    ))
)]
```

### Non-finite Fitness Sanitization
**Source:** `src/traits/real_gene.rs` (lines 194-223 `narrow_f32`), CONTEXT.md D-02
**Apply to:** All f32 GP fitness functions

```rust
// In fitness function, before returning f64:
if !mse_f32.is_finite() {
    f64::MAX // or sanitize_f32_fitness(mse_f32 as f64, false)
} else {
    mse_f32 as f64
}
```

### Example Structure Pattern
**Source:** `examples/gp_symbolic_regression.rs`
**Apply to:** `examples/gp_symbolic_regression_f32.rs`

```rust
// 1. Target function (f32)
// 2. Training data generation (f32 Vec)
// 3. Fitness fn using eval_with_vars(&[f32]) -> f32, sanitize, return f64
// 4. GpConfiguration with same params
// 5. GpGa<MathNode32>::with_ramped_half_and_half
// 6. Run, print, assert finite fitness
```

### Test Patterns
**Source:** `tests/gp.rs` (lines 156-190, 529-575)
**Apply to:** New tests for MathNode32

- Test each `GpNode` method: `arity`, `is_terminal`, `all_functions`, `sample_random_terminal`, `evaluate`
- Test `eval_with_vars` with in-bounds and out-of-bounds indices
- Test serde round-trip with `serde_stacker`
- Test `GpGa<MathNode32>` integration run

---

## No Analog Found

| File | Role | Data Flow | Reason |
|------|------|-----------|--------|
| (none) | | | All required files have clear analogs in existing GP codebase |

---

## Metadata

**Analog search scope:** `src/engines/gp/`, `examples/`, `tests/`
**Files scanned:** 12
**Pattern extraction date:** 2026-12-10

### Key Patterns Identified

1. **Primitive node enums** follow exact template: `Clone, Debug, Display, Default, GpNode`, optional `serde` with bounds
2. **GpNode trait boundary is always f64** — f32 implementations widen args to f64 internally, narrow result
3. **Inherent `eval_with_vars`** provides native-type evaluation (`&[f32]` -> `f32` for MathNode32)
4. **ProtectedDiv threshold** adjusted for precision: `1e-10` (f64) vs `1e-6` (f32)
5. **Non-finite fitness sanitization** happens in fitness function before returning f64 to engine
6. **Serde for Node<N>** uses `serde(bound(...))` with `N: Serialize/Deserialize` — automatic for `Node<MathNode32>` once `MathNode32` derives it
7. **GpGa<N> is fully generic** — `GpGa<MathNode32>` works without engine changes
8. **Examples** mirror each other exactly with type substitutions

### Ready for Planning

Pattern mapping complete. Planner can now reference analog patterns in PLAN.md files.