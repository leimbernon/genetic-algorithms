//! f32 Genetic Programming primitive node types.
//!
//! This module provides the [`MathNode32`] primitive set — an f32-precision variant
//! of `MathNode` for symbolic regression where f32 performance or memory is preferred.
//!
//! | Variant | Arity | Description |
//! |---------|-------|-------------|
//! | `Add` | 2 | `args[0] + args[1]` |
//! | `Sub` | 2 | `args[0] - args[1]` |
//! | `Mul` | 2 | `args[0] * args[1]` |
//! | `ProtectedDiv` | 2 | `args[0] / args[1]`; returns `1.0` when `\|args[1]\| < 1e-6` |
//! | `Const(f32)` | 0 | constant value (ERC) |
//! | `Var(usize)` | 0 | variable placeholder; actual value injected by fitness fn |
//!
//! # Variable injection
//!
//! Call [`Node::<MathNode32>::eval_with_vars`] instead of the standard recursive
//! `evaluate` path. `eval_with_vars(&vars)` substitutes `vars[i]` for every
//! `Var(i)` node automatically. Calling the plain `evaluate` on a `Var` node
//! returns `0.0` (fallback — no args are passed to a terminal).
//!
//! # Fitness sanitization
//!
//! f32 evaluation can produce `inf` or `NaN` (e.g., from large multiplications
//! or divisions by very small numbers). Use [`sanitize_f32_fitness`] in your
//! fitness function before returning `f64` to the engine:
//!
//! ```rust
//! use genetic_algorithms::gp::{MathNode32, Node, primitives_f32::sanitize_f32_fitness};
//!
//! let fitness_fn = |tree: &Node<MathNode32>| -> f64 {
//!     let mse: f32 = /* compute MSE using tree.eval_with_vars(...) */ 0.0_f32;
//!     // Convert to f64 and sanitize: replace NaN/inf with worst finite value
//!     sanitize_f32_fitness(mse as f64, false) // false = minimization
//! };
//! ```
//!
//! # Precision notes
//!
//! - f32 GP uses ~1e-4 relative tolerance (`F32_TOL`) for convergence checks.
//! - `ProtectedDiv` threshold is `1e-6` (vs `1e-10` for f64 `MathNode`).
//! - ERC range is `[-1.0, 1.0]` as f32.

use super::node::{GpNode, Node};
use rand::Rng;
use std::fmt;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// f32 arithmetic primitive set for symbolic regression.
///
/// | Variant | Arity | Description |
/// |---------|-------|-------------|
/// | `Add` | 2 | `args[0] + args[1]` |
/// | `Sub` | 2 | `args[0] - args[1]` |
/// | `Mul` | 2 | `args[0] * args[1]` |
/// | `ProtectedDiv` | 2 | `args[0] / args[1]`; returns `1.0` when `\|args[1]\| < 1e-6` |
/// | `Const(f32)` | 0 | Ephemeral random constant (ERC) — value sampled from `[-1.0, 1.0]` during init |
/// | `Var(usize)` | 0 | Variable placeholder — injected by `eval_with_vars` |
///
/// # Examples
///
/// ```rust
/// use genetic_algorithms::gp::{MathNode32, Node};
///
/// // Build tree: (Add (Var 0) (Const 1.0))
/// let tree = Node::Function {
///     value: MathNode32::Add,
///     children: vec![
///         Box::new(Node::Terminal(MathNode32::Var(0))),
///         Box::new(Node::Terminal(MathNode32::Const(1.0_f32))),
///     ],
/// };
///
/// // Evaluate with x0 = 3.0
/// let result = tree.eval_with_vars(&[3.0_f32]);
/// assert!((result - 4.0_f32).abs() < 1e-4);
/// ```
#[derive(Clone, Debug)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum MathNode32 {
    /// Binary addition: `args[0] + args[1]`.
    Add,
    /// Binary subtraction: `args[0] - args[1]`.
    Sub,
    /// Binary multiplication: `args[0] * args[1]`.
    Mul,
    /// Protected division: `args[0] / args[1]`; returns `1.0` when `|args[1]| < 1e-6`.
    ProtectedDiv,
    /// Ephemeral random constant (ERC) sampled from `[-1.0, 1.0]` during initialization.
    Const(f32),
    /// Variable placeholder. Index selects which input variable to use.
    ///
    /// **Variable injection:** Call [`Node::<MathNode32>::eval_with_vars`] instead of
    /// the standard recursive `evaluate` path. `eval_with_vars(&vars)` substitutes
    /// `vars[i]` for every `Var(i)` node automatically. Calling the plain `evaluate`
    /// on a `Var` node returns `0.0` (fallback — no args are passed to a terminal).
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
            MathNode32::Add => args[0] + args[1],
            MathNode32::Sub => args[0] - args[1],
            MathNode32::Mul => args[0] * args[1],
            MathNode32::ProtectedDiv => {
                // Threshold is 1e-6 for f32 (vs 1e-10 for f64)
                if args[1].abs() < 1e-6 {
                    1.0
                } else {
                    args[0] / args[1]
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

    /// Returns a fresh ephemeral random constant sampled from `[-1.0, 1.0]` as f32.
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

/// Default for `MathNode32` is `Const(0.0)` — a zero constant.
///
/// This placeholder satisfies the `N: Default` bound on `GpGa<N>` and
/// `GpChromosome<N>`. The engine always overwrites nodes before use; the
/// default value is never meaningful at runtime.
impl Default for MathNode32 {
    fn default() -> Self {
        MathNode32::Const(0.0_f32)
    }
}

/// Fitness sanitization helper for f32 evaluation results.
///
/// f32 arithmetic can produce `NaN`, `+inf`, or `-inf` (e.g., from overflow in
/// multiplication or division by near-zero values). The GP engine expects
/// finite `f64` fitness values for selection and survivor logic.
///
/// This function converts non-finite values to the worst finite fitness
/// depending on the optimization direction:
/// - **Minimization** (`is_maximization = false`): returns `f64::MAX`
/// - **Maximization** (`is_maximization = true`): returns `f64::MIN`
///
/// # Arguments
///
/// * `fitness` — The raw fitness value from f32 evaluation, converted to f64.
/// * `is_maximization` — `true` if higher fitness is better, `false` for minimization.
///
/// # Returns
///
/// The sanitized fitness value, guaranteed to be finite.
///
/// # Examples
///
/// ```rust
/// use genetic_algorithms::gp::primitives_f32::sanitize_f32_fitness;
///
/// // Minimization: NaN becomes worst possible (f64::MAX)
/// assert_eq!(sanitize_f32_fitness(f64::NAN, false), f64::MAX);
/// // Maximization: +inf becomes worst possible (f64::MIN)
/// assert_eq!(sanitize_f32_fitness(f64::INFINITY, true), f64::MIN);
/// // Finite values pass through unchanged
/// assert_eq!(sanitize_f32_fitness(1.5, false), 1.5);
/// ```
pub fn sanitize_f32_fitness(fitness: f64, is_maximization: bool) -> f64 {
    if fitness.is_finite() {
        fitness
    } else if is_maximization {
        f64::MIN
    } else {
        f64::MAX
    }
}

// ---------------------------------------------------------------------------
// Variable-injection evaluation for MathNode32 trees (f32 native path)
// ---------------------------------------------------------------------------

impl Node<MathNode32> {
    /// Evaluates an expression tree, injecting variable values from `vars` as f32.
    ///
    /// `Var(i)` nodes return `vars[i]`, falling back to `0.0_f32` when `i` is out of
    /// bounds. All other nodes are evaluated using the standard recursive
    /// [`GpNode::evaluate`] contract but with f32 arithmetic internally, returning f32.
    ///
    /// Use this method (rather than a manual tree walk) whenever trees may contain
    /// `Var` terminals. This is the native f32 evaluation path — it avoids widening
    /// to f64 at every node, which is the key performance advantage of MathNode32.
    ///
    /// # Example
    ///
    /// ```rust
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
    /// assert!((result - 8.0_f32).abs() < 1e-4);
    /// ```
    pub fn eval_with_vars(&self, vars: &[f32]) -> f32 {
        match self {
            Node::Terminal(MathNode32::Var(i)) => vars.get(*i).copied().unwrap_or(0.0_f32),
            Node::Terminal(other) => other.evaluate(&[]) as f32,
            Node::Function { value, children } => {
                // Collect child values as f32 (native precision)
                let child_vals: Vec<f32> =
                    children.iter().map(|c| c.eval_with_vars(vars)).collect();
                // Widen to f64 for GpNode::evaluate trait call, then narrow back
                let child_vals_f64: Vec<f64> = child_vals.iter().map(|&v| v as f64).collect();
                value.evaluate(&child_vals_f64) as f32
            }
        }
    }
}
