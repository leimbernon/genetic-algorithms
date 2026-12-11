//! Adapters that put the generic [`LocalSearchOperator`] implementations behind the
//! object-safe [`ChromosomeLocalSearch`] contract.
//!
//! Each adapter is its own concrete impl. A blanket impl over every
//! `LocalSearchOperator` would overlap with them and could not be written.

use super::{HillClimbingConfig, LocalSearch, LocalSearchContext};
use crate::configuration::LocalSearchConfiguration;
use crate::error::GaError;
use crate::traits::{ChromosomeLocalSearch, LinearChromosome, LocalSearchOperator};
use std::any::TypeId;

/// The built-in enum runs its legacy hill-climbing implementation unchanged. It
/// ignores the context and draws from the global RNG, exactly as before.
impl<U: LinearChromosome> ChromosomeLocalSearch<U> for LocalSearch {
    fn improve(
        &self,
        individual: &mut U,
        fitness_fn: &(dyn Fn(&[U::Gene]) -> f64 + Sync),
        _ctx: &mut LocalSearchContext<'_>,
    ) -> Result<usize, GaError> {
        <LocalSearch as LocalSearchOperator>::improve(self, individual, fitness_fn)
    }
}

/// Hill climbing with its own parameters, forwarded to the legacy implementation.
/// Like [`LocalSearch`], it ignores the context.
impl<U: LinearChromosome> ChromosomeLocalSearch<U> for HillClimbingConfig {
    fn improve(
        &self,
        individual: &mut U,
        fitness_fn: &(dyn Fn(&[U::Gene]) -> f64 + Sync),
        _ctx: &mut LocalSearchContext<'_>,
    ) -> Result<usize, GaError> {
        <HillClimbingConfig as LocalSearchOperator>::improve(self, individual, fitness_fn)
    }
}

impl HillClimbingConfig {
    /// Returns `true` when hill climbing can run on chromosome type `U`.
    ///
    /// This is the single place that knows the supported types, so `build()`
    /// never accepts a type that then fails at run time.
    pub(crate) fn supports<U: 'static>() -> bool {
        TypeId::of::<U>() == TypeId::of::<crate::chromosomes::Range<f64>>()
    }
}

/// Names the chromosome types [`HillClimbingConfig::supports`] accepts, for messages.
pub(crate) const HILL_CLIMBING_TYPES: &str = "Range<f64>";

/// Wraps an operator written against the older generic [`LocalSearchOperator`]
/// trait so it can be used where a [`ChromosomeLocalSearch`] is expected.
///
/// The wrapped operator is called as before and receives no context: it has no
/// deterministic RNG stream, no deadline and no problem direction.
#[derive(Debug, Clone, Copy, Default)]
pub struct LegacyLocalSearch<T>(
    /// The wrapped operator.
    pub T,
);

impl<U, T> ChromosomeLocalSearch<U> for LegacyLocalSearch<T>
where
    U: LinearChromosome,
    T: LocalSearchOperator + Send + Sync,
{
    fn improve(
        &self,
        individual: &mut U,
        fitness_fn: &(dyn Fn(&[U::Gene]) -> f64 + Sync),
        _ctx: &mut LocalSearchContext<'_>,
    ) -> Result<usize, GaError> {
        self.0.improve(individual, fitness_fn)
    }
}

impl LocalSearchConfiguration {
    /// Resolves the serialisable `method` selector to an operator.
    pub(crate) fn built_in_operator<U: LinearChromosome>(&self) -> &dyn ChromosomeLocalSearch<U> {
        &self.method
    }
}
