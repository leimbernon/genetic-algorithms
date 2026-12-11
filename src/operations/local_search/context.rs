//! Per-call context handed to a [`ChromosomeLocalSearch`](crate::traits::ChromosomeLocalSearch) operator.

use crate::configuration::ProblemSolving;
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
        }
    }

    /// Returns `true` when `candidate` is strictly better than `current`.
    ///
    /// `Minimization` prefers lower values and `Maximization` higher ones.
    /// `FixedFitness` is treated as minimisation, because the context carries
    /// no target value to measure a distance against. If either value is NaN
    /// the result is `false`.
    pub fn is_better(&self, candidate: f64, current: f64) -> bool {
        match self.problem_solving {
            ProblemSolving::Minimization | ProblemSolving::FixedFitness => candidate < current,
            ProblemSolving::Maximization => candidate > current,
        }
    }
}
