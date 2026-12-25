//! Per-call context handed to a [`ChromosomeLocalSearch`](crate::traits::ChromosomeLocalSearch) operator.

use crate::configuration::{Goal, ProblemSolving};
use rand::rngs::SmallRng;
use std::time::Instant;

/// Everything a local search operator needs besides the individual and the
/// fitness function.
///
/// The context is built by the engine for each call, so an operator never
/// shares its RNG with another individual. It can also be built by hand to
/// unit-test an operator without a `Ga`.
///
/// The struct is `#[non_exhaustive]`: construct it with [`LocalSearchContext::new`],
/// so later releases can add fields without breaking operators.
///
/// # Examples
///
/// ```rust
/// use genetic_algorithms::configuration::ProblemSolving;
/// use genetic_algorithms::operations::LocalSearchContext;
/// use genetic_algorithms::rng;
///
/// let mut rng = rng::make_rng();
/// let ctx = LocalSearchContext::new(&mut rng, 0, None, ProblemSolving::Minimization);
/// assert!(ctx.is_better(1.0, 2.0));
/// assert!(!ctx.is_better(2.0, 2.0));
/// assert!(!ctx.penalties_active());
/// ```
#[derive(Debug)]
#[non_exhaustive]
pub struct LocalSearchContext<'a> {
    /// Random source for this call. Operators must draw all randomness from it.
    pub rng: &'a mut SmallRng,
    /// Absolute generation index of the call.
    pub generation: usize,
    /// Wall-clock limit for the whole run, if one is configured.
    pub deadline: Option<Instant>,
    /// Optimisation direction, used by [`LocalSearchContext::is_better`].
    pub problem_solving: ProblemSolving,
    /// `true` when the fitness function handed to the operator is penalised.
    penalties_active: bool,
    /// Number of delta-evaluation hook calls that returned a value.
    delta_evaluations: u64,
    /// Target value of a `FixedFitness` problem.
    fitness_target: Option<f64>,
}

impl<'a> LocalSearchContext<'a> {
    /// Builds a context from its parts.
    pub fn new(
        rng: &'a mut SmallRng,
        generation: usize,
        deadline: Option<Instant>,
        problem_solving: ProblemSolving,
    ) -> Self {
        Self {
            rng,
            generation,
            deadline,
            problem_solving,
            penalties_active: false,
            delta_evaluations: 0,
            fitness_target: None,
        }
    }

    /// Sets whether the fitness function handed to the operator is penalised.
    ///
    /// The engine calls this with `true` when constraint functions and a
    /// `PenaltyStrategy` other than `None` are configured. Tests that build a
    /// context by hand can use it to exercise an operator's penalised path.
    pub fn with_penalties_active(mut self, active: bool) -> Self {
        self.penalties_active = active;
        self
    }

    /// Sets the value a `FixedFitness` problem looks for.
    ///
    /// The engine calls this with the configured fitness target.
    pub fn with_fitness_target(mut self, target: f64) -> Self {
        self.fitness_target = Some(target);
        self
    }

    pub(crate) fn goal(&self) -> Goal {
        Goal {
            problem_solving: self.problem_solving,
            target: self.fitness_target,
        }
    }

    /// Returns `true` when constraint functions and a `PenaltyStrategy` other
    /// than `None` are configured.
    ///
    /// The fitness function handed to the operator is then penalised, so a
    /// user delta-evaluation hook (which knows only the raw objective) is not
    /// valid: operators must fall back to full evaluation.
    pub fn penalties_active(&self) -> bool {
        self.penalties_active
    }

    /// Records `n` calls to a delta-evaluation hook that returned a value.
    ///
    /// The total is reported as `LocalSearchStats::delta_evaluations`. It is
    /// separate from `LocalSearchStats::evaluations`, which counts full
    /// fitness calls only. The addition saturates.
    pub fn count_delta_evaluations(&mut self, n: u64) {
        self.delta_evaluations = self.delta_evaluations.saturating_add(n);
    }

    /// Returns the number of delta-evaluation hook calls recorded so far.
    pub fn delta_evaluations(&self) -> u64 {
        self.delta_evaluations
    }

    /// Returns `true` when `candidate` is strictly better than `current`.
    ///
    /// `Minimization` prefers lower values and `Maximization` higher ones.
    /// `FixedFitness` prefers the value closest to the target, or the lower one
    /// when the context has no target. If either value is NaN the result is
    /// `false`.
    pub fn is_better(&self, candidate: f64, current: f64) -> bool {
        self.goal().is_better(candidate, current)
    }

    /// Returns `true` once the deadline has passed.
    ///
    /// Always `false` when no deadline is set, and `false` on `wasm32`, where
    /// `std::time::Instant` is unavailable. The clock is read only when a
    /// deadline exists. Long-running operators should poll this between steps.
    pub fn expired(&self) -> bool {
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.deadline.is_some_and(|d| Instant::now() >= d)
        }
        #[cfg(target_arch = "wasm32")]
        {
            false
        }
    }
}
