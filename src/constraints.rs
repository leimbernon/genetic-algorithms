//! Constraints — penalty-based constraint handling for single-objective GA.
//!
//! This module defines the strategy types and helper functions used by
//! [`Ga`](crate::ga::Ga) to handle constrained optimization problems.
//! Three penalty strategies (static, dynamic, adaptive) make fitness worse in
//! proportion to constraint violation severity: the penalty is added when
//! minimising and subtracted when maximising. Deb's feasibility rules compare solutions
//! by feasibility first, then fitness, and are applied to the whole population
//! in every generation. [`Ga::with_repair_operator`](crate::ga::Ga::with_repair_operator)
//! fixes infeasible chromosomes.
//!
//! # Key items
//!
//! | Item | Description |
//! |------|-------------|
//! | [`ConstraintHandling`] | Master configuration struct for constraint enforcement |
//! | [`PenaltyStrategy`] | Enum: Static, Dynamic, or Adaptive penalty scaling |
//! | [`Ga::with_repair_operator`](crate::ga::Ga::with_repair_operator) | Builder method that repairs infeasible chromosomes |
//!
//! # When to use
//! Enable constraint handling when your optimization problem has constraints
//! that cannot be handled by bounding genes alone (e.g., inequality constraints,
//! non-linear constraints). Pass a [`ConstraintHandling`] instance to the
//! engine builder via `with_constraint_handling()`.

use crate::configuration::ProblemSolving;
use crate::error::GaError;

/// Strategy for applying penalty to infeasible solutions.
///
/// The penalty is computed per-generation based on constraint violations.
/// `Minimization` and `FixedFitness` add the penalty to the raw fitness and
/// `Maximization` subtracts it, so a violation always makes fitness worse.
/// The formulas below show the minimisation form.
///
/// # Examples
///
/// ```rust,no_run
/// use genetic_algorithms::constraints::PenaltyStrategy;
/// let strategy = PenaltyStrategy::Static { coefficient: 10.0 };
/// ```
#[derive(Clone, Debug, Default, PartialEq)]
pub enum PenaltyStrategy {
    /// No penalty applied (default).
    #[default]
    None,
    /// Fixed penalty coefficient: `fitness_penalized = fitness + R * sum(violations)`
    Static {
        /// Fixed penalty coefficient R.
        coefficient: f64,
    },
    /// Joines & Houck (1994) dynamic penalty:
    /// `fitness_penalized = fitness + (C * gen)^alpha * sum(violations^beta)`
    ///
    /// An individual keeps the penalty of the generation in which it was
    /// scored; lexicase parents are scored again every generation. The count
    /// restarts in every run, so individuals loaded from a checkpoint are
    /// priced as in generation 1.
    Dynamic {
        /// Scale factor C.
        c: f64,
        /// Exponent for generation number.
        alpha: f64,
        /// Exponent for violation magnitude.
        beta: f64,
    },
    /// Bean & Hadj-Alouane (1997) adaptive penalty.
    ///
    /// The feasibility of the best individual of each generation (the lowest
    /// fitness when minimising, the highest when maximising) is observed in
    /// every generation. After each window of `window_size` generations the
    /// coefficient is multiplied by 1.1 if the best was infeasible for the
    /// whole window, divided by 1.1 if it was feasible for the whole window,
    /// and left alone if the window was mixed. The coefficient stays between
    /// 0.001 and 1e12 (a coefficient outside that range is never moved the
    /// wrong way).
    ///
    /// When the coefficient changes, all current individuals and the best so
    /// far are re-priced on the new coefficient without calling the fitness
    /// function, so the reported best fitness may move at a window boundary.
    /// Baldwinian local search stores the refined raw objective plus the penalty
    /// of the individual's own DNA, which keeps that re-pricing consistent.
    /// The coefficient stays at its initial value while
    /// [`ConstraintHandling::FeasibilityRules`] is on. A run resumed from a
    /// checkpoint starts again at the initial coefficient, and the loaded
    /// individuals and the best so far are priced on it; a second `run()` of
    /// the same engine continues on the coefficient reached so far.
    Adaptive {
        /// Initial penalty coefficient.
        initial_coefficient: f64,
        /// Number of generations to observe before adjusting.
        window_size: usize,
    },
}

/// Constraint handling method for comparisons in selection, survivor, and elite operations.
///
/// # Examples
///
/// ```rust
/// use genetic_algorithms::constraints::ConstraintHandling;
///
/// let handling = ConstraintHandling::FeasibilityRules;
/// assert_eq!(handling, ConstraintHandling::FeasibilityRules);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ConstraintHandling {
    /// Deb's feasibility rules (Deb, 2000):
    /// 1. Between two feasible individuals: the one with better fitness wins.
    /// 2. Feasible always beats infeasible.
    /// 3. Between two infeasible individuals: the one with lower total violation wins.
    FeasibilityRules,
}

/// Computes the total constraint violation from the per-constraint violations.
///
/// Each constraint violation should be >= 0 (0 means the constraint is satisfied).
/// Returns the sum of all violations.
///
/// # Examples
///
/// ```rust
/// use genetic_algorithms::constraints::total_violation;
///
/// assert_eq!(total_violation(&[0.5, 1.5, 0.0]), 2.0);
/// assert_eq!(total_violation(&[]), 0.0);
/// ```
pub fn total_violation(violations: &[f64]) -> f64 {
    violations.iter().sum()
}

/// Applies a static penalty to the raw fitness value.
///
/// `fitness_penalized = fitness + R * total_violation`
///
/// This is the minimisation form; the engine subtracts the same amount when
/// maximising.
///
/// # Examples
///
/// ```rust
/// use genetic_algorithms::constraints::apply_static_penalty;
///
/// let penalized = apply_static_penalty(10.0, 2.0, 5.0);
/// assert_eq!(penalized, 20.0);
/// ```
pub fn apply_static_penalty(fitness: f64, total_violation: f64, coefficient: f64) -> f64 {
    fitness + coefficient * total_violation
}

/// Applies the Joines & Houck (1994) dynamic penalty.
///
/// `fitness_penalized = fitness + (C * generation)^alpha * total_violation^beta`
///
/// This is the minimisation form; the engine subtracts the same amount when
/// maximising.
///
/// # Examples
///
/// ```rust
/// use genetic_algorithms::constraints::apply_dynamic_penalty;
///
/// let penalized = apply_dynamic_penalty(5.0, 5.0, 5, 1.0, 1.0, 1.0);
/// assert!((penalized - 30.0).abs() < 1e-9);
/// ```
pub fn apply_dynamic_penalty(
    fitness: f64,
    total_violation: f64,
    generation: usize,
    c: f64,
    alpha: f64,
    beta: f64,
) -> f64 {
    let gen_factor = (c * generation as f64).powf(alpha);
    let violation_factor = total_violation.powf(beta);
    fitness + gen_factor * violation_factor
}

/// Applies the configured penalty to `fitness`, in the direction that makes a
/// violation worse.
///
/// Used by every engine site that penalises: the initial population, the
/// offspring and the fitness function handed to local search operators.
/// Minimization and FixedFitness add the penalty, Maximization subtracts it.
/// `fitness` is returned unchanged for `PenaltyStrategy::None` and unless
/// `total_violation > 0.0` (so also for NaN). `adaptive_coefficient` is the
/// engine's current Adaptive coefficient; while it is still 0.0 the strategy's
/// initial coefficient is used instead.
pub(crate) fn penalize(
    fitness: f64,
    total_violation: f64,
    strategy: &PenaltyStrategy,
    generation: usize,
    adaptive_coefficient: f64,
    problem_solving: ProblemSolving,
) -> f64 {
    if total_violation.is_nan() || total_violation <= 0.0 {
        return fitness;
    }
    let amount = match *strategy {
        PenaltyStrategy::None => return fitness,
        PenaltyStrategy::Static { coefficient } => coefficient * total_violation,
        PenaltyStrategy::Dynamic { c, alpha, beta } => {
            apply_dynamic_penalty(0.0, total_violation, generation, c, alpha, beta)
        }
        PenaltyStrategy::Adaptive {
            initial_coefficient,
            ..
        } => {
            let coefficient = if adaptive_coefficient == 0.0 {
                initial_coefficient
            } else {
                adaptive_coefficient
            };
            coefficient * total_violation
        }
    };
    match problem_solving {
        ProblemSolving::Maximization => fitness - amount,
        ProblemSolving::Minimization | ProblemSolving::FixedFitness => fitness + amount,
    }
}

/// Validates a penalty strategy configuration.
///
/// Returns `Ok(())` if valid, or `Err(GaError::InvalidConstraintConfiguration)` with
/// a descriptive message.
///
/// # Examples
///
/// ```rust
/// use genetic_algorithms::constraints::{PenaltyStrategy, validate_penalty_strategy};
///
/// assert!(validate_penalty_strategy(&PenaltyStrategy::None).is_ok());
/// assert!(validate_penalty_strategy(&PenaltyStrategy::Static { coefficient: 5.0 }).is_ok());
/// assert!(validate_penalty_strategy(&PenaltyStrategy::Static { coefficient: -1.0 }).is_err());
/// ```
pub fn validate_penalty_strategy(strategy: &PenaltyStrategy) -> Result<(), GaError> {
    match strategy {
        PenaltyStrategy::None => Ok(()),
        PenaltyStrategy::Static { coefficient } => {
            if *coefficient < 0.0 {
                return Err(GaError::InvalidConstraintConfiguration(format!(
                    "Static penalty coefficient must be non-negative, got {}",
                    coefficient
                )));
            }
            Ok(())
        }
        PenaltyStrategy::Dynamic { c, alpha, beta } => {
            if *c < 0.0 {
                return Err(GaError::InvalidConstraintConfiguration(format!(
                    "Dynamic penalty C must be non-negative, got {}",
                    c
                )));
            }
            if *alpha < 0.0 {
                return Err(GaError::InvalidConstraintConfiguration(format!(
                    "Dynamic penalty alpha must be non-negative, got {}",
                    alpha
                )));
            }
            if *beta < 0.0 {
                return Err(GaError::InvalidConstraintConfiguration(format!(
                    "Dynamic penalty beta must be non-negative, got {}",
                    beta
                )));
            }
            Ok(())
        }
        PenaltyStrategy::Adaptive {
            initial_coefficient,
            window_size,
        } => {
            if *initial_coefficient < 0.0 {
                return Err(GaError::InvalidConstraintConfiguration(format!(
                    "Adaptive penalty initial_coefficient must be non-negative, got {}",
                    initial_coefficient
                )));
            }
            if *window_size == 0 {
                return Err(GaError::InvalidConstraintConfiguration(
                    "Adaptive penalty window_size must be > 0".to_string(),
                ));
            }
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const STATIC: PenaltyStrategy = PenaltyStrategy::Static { coefficient: 3.5 };
    const DYNAMIC: PenaltyStrategy = PenaltyStrategy::Dynamic {
        c: 0.5,
        alpha: 2.0,
        beta: 1.5,
    };
    const ADAPTIVE: PenaltyStrategy = PenaltyStrategy::Adaptive {
        initial_coefficient: 7.0,
        window_size: 4,
    };

    #[test]
    fn penalize_minimization_matches_the_old_formulas_bit_for_bit() {
        let (fitness, violation, generation) = (1.0 / 3.0, 0.7_f64.sqrt(), 6);
        let min = ProblemSolving::Minimization;

        assert_eq!(
            penalize(fitness, violation, &STATIC, generation, 0.0, min).to_bits(),
            (fitness + 3.5 * violation).to_bits()
        );
        assert_eq!(
            penalize(fitness, violation, &DYNAMIC, generation, 0.0, min).to_bits(),
            apply_dynamic_penalty(fitness, violation, generation, 0.5, 2.0, 1.5).to_bits()
        );
        assert_eq!(
            penalize(fitness, violation, &ADAPTIVE, generation, 2.25, min).to_bits(),
            (fitness + 2.25 * violation).to_bits()
        );
    }

    #[test]
    fn penalize_maximization_subtracts() {
        let max = ProblemSolving::Maximization;
        assert_eq!(penalize(10.0, 2.0, &STATIC, 1, 0.0, max), 3.0);
        assert_eq!(penalize(10.0, 2.0, &ADAPTIVE, 1, 1.5, max), 7.0);
        let dynamic = penalize(10.0, 2.0, &DYNAMIC, 4, 0.0, max);
        let amount = apply_dynamic_penalty(0.0, 2.0, 4, 0.5, 2.0, 1.5);
        assert!(amount > 0.0);
        assert_eq!(dynamic, 10.0 - amount);
    }

    #[test]
    fn penalize_fixed_fitness_adds() {
        assert_eq!(
            penalize(10.0, 2.0, &STATIC, 1, 0.0, ProblemSolving::FixedFitness),
            17.0
        );
    }

    #[test]
    fn penalize_ignores_zero_negative_and_nan_violation() {
        for problem_solving in [
            ProblemSolving::Minimization,
            ProblemSolving::Maximization,
            ProblemSolving::FixedFitness,
        ] {
            for violation in [0.0, -1.0, f64::NAN] {
                for strategy in [STATIC, DYNAMIC, ADAPTIVE] {
                    let result = penalize(4.0, violation, &strategy, 3, 1.0, problem_solving);
                    assert_eq!(result.to_bits(), 4.0_f64.to_bits());
                }
            }
        }
    }

    #[test]
    fn penalize_none_strategy_leaves_fitness() {
        for problem_solving in [ProblemSolving::Minimization, ProblemSolving::Maximization] {
            assert_eq!(
                penalize(4.0, 9.0, &PenaltyStrategy::None, 3, 1.0, problem_solving),
                4.0
            );
        }
    }

    #[test]
    fn penalize_adaptive_bootstraps_from_initial_coefficient() {
        let min = ProblemSolving::Minimization;
        assert_eq!(penalize(1.0, 2.0, &ADAPTIVE, 1, 0.0, min), 15.0);
        assert_eq!(penalize(1.0, 2.0, &ADAPTIVE, 1, 3.0, min), 7.0);
    }
}
