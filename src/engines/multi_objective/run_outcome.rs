//! Result of a multi-objective run that reports how it ended.
//!
//! [`RunOutcome`] is what the NSGA-II engines' `run_with_callback` returns: the
//! front plus the number of generations fully executed and the reason the run
//! stopped. The engines have only public fields, so the outcome cannot be stored on
//! them without breaking struct-literal construction; it travels with the return
//! value instead.

use crate::ga::TerminationCause;

/// The result of an NSGA-II `run_with_callback`: the Pareto front and how the run ended.
///
/// `Nsga2Ga::run` and `IslandNsga2Ga::run` return only the front; their
/// `run_with_callback` returns this type, so a caller can tell a run that used its
/// whole generation budget from one stopped by a time limit or by the callback.
///
/// `F` is the front type of the engine that produced the outcome: the two NSGA-II
/// engines each have their own `ParetoFront`. The fields are private, so values are
/// only built by the engines and more fields can be added later without a breaking
/// change.
///
/// [`generations_evolved`](Self::generations_evolved) counts generations fully
/// executed. [`termination_cause`](Self::termination_cause) is one of
/// [`TerminationCause::GenerationLimitReached`] (the configured number of generations
/// ran), [`TerminationCause::TimeLimitReached`] (`max_duration_secs` elapsed) or
/// [`TerminationCause::CallbackRequested`] (the callback returned
/// `ControlFlow::Break(())`).
///
/// # Examples
///
/// ```rust,no_run
/// use std::ops::ControlFlow;
/// use genetic_algorithms::chromosomes::Range as RangeChromosome;
/// use genetic_algorithms::configuration::GaConfiguration;
/// use genetic_algorithms::ga::TerminationCause;
/// use genetic_algorithms::multi_objective::pareto::ParetoIndividual;
/// use genetic_algorithms::nsga2::configuration::Nsga2Configuration;
/// use genetic_algorithms::nsga2::Nsga2Ga;
///
/// let mut engine = Nsga2Ga::<RangeChromosome<f64>>::new(
///     Nsga2Configuration::new().with_num_objectives(2),
///     GaConfiguration::default(),
/// );
///
/// // Stop after 10 generations, looking at the front every generation.
/// let outcome = engine
///     .run_with_callback(
///         Some(|generation: &usize, _front: &[ParetoIndividual<RangeChromosome<f64>>]| {
///             if *generation >= 9 {
///                 ControlFlow::Break(())
///             } else {
///                 ControlFlow::Continue(())
///             }
///         }),
///         1,
///     )
///     .unwrap();
/// assert_eq!(outcome.termination_cause(), TerminationCause::CallbackRequested);
/// println!("{} generations, {} solutions", outcome.generations_evolved(), outcome.front().individuals.len());
/// ```
#[derive(Debug, Clone)]
pub struct RunOutcome<F> {
    front: F,
    generations_evolved: usize,
    termination_cause: TerminationCause,
}

impl<F> RunOutcome<F> {
    /// Builds an outcome; only the engines construct one.
    pub(crate) fn new(
        front: F,
        generations_evolved: usize,
        termination_cause: TerminationCause,
    ) -> Self {
        RunOutcome {
            front,
            generations_evolved,
            termination_cause,
        }
    }

    /// The Pareto front the run returned.
    pub fn front(&self) -> &F {
        &self.front
    }

    /// Consumes the outcome and returns the Pareto front, the value `run()` returns.
    pub fn into_front(self) -> F {
        self.front
    }

    /// The number of generations fully executed in the run.
    pub fn generations_evolved(&self) -> usize {
        self.generations_evolved
    }

    /// The reason the run stopped.
    pub fn termination_cause(&self) -> TerminationCause {
        self.termination_cause
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accessors_return_what_new_received() {
        let outcome = RunOutcome::new(vec![1, 2, 3], 7, TerminationCause::TimeLimitReached);
        assert_eq!(outcome.front(), &vec![1, 2, 3]);
        assert_eq!(outcome.generations_evolved(), 7);
        assert_eq!(
            outcome.termination_cause(),
            TerminationCause::TimeLimitReached
        );
        assert_eq!(outcome.clone().into_front(), vec![1, 2, 3]);
        assert_eq!(outcome.into_front(), vec![1, 2, 3]);
    }
}
