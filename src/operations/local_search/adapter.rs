//! Adapters that put the generic [`LocalSearchOperator`] implementations behind the
//! object-safe [`ChromosomeLocalSearch`] contract.
//!
//! Each adapter is its own concrete impl. A blanket impl over every
//! `LocalSearchOperator` would overlap with them and could not be written.

use super::{
    HillClimbingConfig, LocalSearch, LocalSearchContext, PermutationHillClimbingConfig,
    SimulatedAnnealingConfig,
};
use crate::configuration::LocalSearchConfiguration;
use crate::error::GaError;
use crate::operations::narrowing::narrow_keep_finite;
use crate::traits::{ChromosomeLocalSearch, LinearChromosome, LocalSearchOperator};
use rand::Rng;
use std::any::Any;
use std::any::TypeId;

/// The built-in enum forwards to the context-aware implementation of each
/// variant: `HillClimbing` uses `HillClimbingConfig::default()`; the
/// permutation variants use their own config. This makes it deterministic
/// across thread counts when used through the `ChromosomeLocalSearch` trait.
impl<U: LinearChromosome> ChromosomeLocalSearch<U> for LocalSearch {
    fn improve(
        &self,
        individual: &mut U,
        fitness_fn: &(dyn Fn(&[U::Gene]) -> f64 + Sync),
        ctx: &mut LocalSearchContext<'_>,
    ) -> Result<usize, GaError> {
        match self {
            LocalSearch::HillClimbing => <HillClimbingConfig as ChromosomeLocalSearch<U>>::improve(
                &HillClimbingConfig::default(),
                individual,
                fitness_fn,
                ctx,
            ),
            LocalSearch::PermutationHillClimbing(config) => {
                <PermutationHillClimbingConfig as ChromosomeLocalSearch<U>>::improve(
                    config, individual, fitness_fn, ctx,
                )
            }
            LocalSearch::SimulatedAnnealing(config) => {
                <SimulatedAnnealingConfig as ChromosomeLocalSearch<U>>::improve(
                    config, individual, fitness_fn, ctx,
                )
            }
        }
    }

    fn requires_permutation(&self) -> bool {
        match self {
            LocalSearch::HillClimbing => false,
            LocalSearch::PermutationHillClimbing(_) | LocalSearch::SimulatedAnnealing(_) => true,
        }
    }
}

/// Hill climbing with context-aware RNG, direction handling, deadline, and
/// safe gene writes for `Range<f64>` and `Range<f32>`.
impl<U: LinearChromosome> ChromosomeLocalSearch<U> for HillClimbingConfig {
    fn improve(
        &self,
        individual: &mut U,
        fitness_fn: &(dyn Fn(&[U::Gene]) -> f64 + Sync),
        ctx: &mut LocalSearchContext<'_>,
    ) -> Result<usize, GaError> {
        // Determine the chromosome kind once via a safe Any check.
        let kind = {
            let a: &dyn Any = &*individual;
            if a.is::<crate::chromosomes::Range<f64>>() {
                HillClimbingKind::F64
            } else if a.is::<crate::chromosomes::Range<f32>>() {
                HillClimbingKind::F32
            } else {
                return Err(GaError::LocalSearchError(format!(
                    "HillClimbing local search supports {} chromosomes, got {}",
                    HILL_CLIMBING_TYPES,
                    std::any::type_name::<U>()
                )));
            }
        };

        let step = self.step_size;
        let max_iter = self.max_iterations;
        let mut improvements = 0usize;

        for iter in 0..max_iter {
            // Periodic deadline check (avoid calling expired() every iteration)
            if iter.is_multiple_of(8) && ctx.expired() {
                break;
            }

            let dim = individual.dna().len();
            if dim == 0 {
                break;
            }

            let j = ctx.rng.random_range(0..dim);
            let delta: f64 = (ctx.rng.random::<f64>() * 2.0 - 1.0) * step;

            // Mutate one gene via the concrete type, evaluate, and revert if not better.
            // Use a block to limit the scope of the mutable borrow.
            let improved = match kind {
                HillClimbingKind::F64 => {
                    let chromo = (individual as &mut dyn Any)
                        .downcast_mut::<crate::chromosomes::Range<f64>>()
                        .ok_or_else(|| {
                            GaError::LocalSearchError(
                                "internal: failed to downcast to Range<f64>".into(),
                            )
                        })?;
                    let gene = &mut chromo.dna_mut()[j];
                    let old = gene.value();
                    let new_val = old + delta;
                    if !gene.ranges.is_empty() {
                        let (lo, hi) = gene.ranges[0];
                        if lo <= hi {
                            gene.set_value(new_val.clamp(lo, hi));
                        } else {
                            gene.set_value(new_val);
                        }
                    } else {
                        gene.set_value(new_val);
                    }
                    // Limit chromo borrow scope before calling fitness_fn
                    let _ = chromo;

                    let new_fitness = fitness_fn(individual.dna());
                    if ctx.is_better(new_fitness, individual.fitness()) {
                        individual.set_fitness(new_fitness);
                        true
                    } else {
                        // Revert - need to re-borrow mutably
                        let chromo = (individual as &mut dyn Any)
                            .downcast_mut::<crate::chromosomes::Range<f64>>()
                            .ok_or_else(|| {
                                GaError::LocalSearchError(
                                    "internal: failed to downcast to Range<f64> on revert".into(),
                                )
                            })?;
                        chromo.dna_mut()[j].set_value(old);
                        false
                    }
                }
                HillClimbingKind::F32 => {
                    let chromo = (individual as &mut dyn Any)
                        .downcast_mut::<crate::chromosomes::Range<f32>>()
                        .ok_or_else(|| {
                            GaError::LocalSearchError(
                                "internal: failed to downcast to Range<f32>".into(),
                            )
                        })?;
                    let gene = &mut chromo.dna_mut()[j];
                    let old = gene.value();
                    let new_f64 = old as f64 + delta;
                    // Clamp in f64, then narrow through narrow_keep_finite
                    let clamped = if !gene.ranges.is_empty() {
                        let (lo, hi) = gene.ranges[0];
                        if (lo as f64) <= (hi as f64) {
                            new_f64.clamp(lo as f64, hi as f64)
                        } else {
                            new_f64
                        }
                    } else {
                        new_f64
                    };
                    let new_val = narrow_keep_finite(clamped, old, |x| x as f32);
                    gene.set_value(new_val);
                    // Limit chromo borrow scope before calling fitness_fn
                    let _ = chromo;

                    let new_fitness = fitness_fn(individual.dna());
                    if ctx.is_better(new_fitness, individual.fitness()) {
                        individual.set_fitness(new_fitness);
                        true
                    } else {
                        // Revert - need to re-borrow mutably
                        let chromo = (individual as &mut dyn Any)
                            .downcast_mut::<crate::chromosomes::Range<f32>>()
                            .ok_or_else(|| {
                                GaError::LocalSearchError(
                                    "internal: failed to downcast to Range<f32> on revert".into(),
                                )
                            })?;
                        chromo.dna_mut()[j].set_value(old);
                        false
                    }
                }
            };

            if improved {
                improvements += 1;
            }
        }

        Ok(improvements)
    }
}

enum HillClimbingKind {
    F64,
    F32,
}

impl HillClimbingConfig {
    /// Returns `true` when hill climbing can run on chromosome type `U`.
    ///
    /// This is the single place that knows the supported types, so `build()`
    /// never accepts a type that then fails at run time.
    pub(crate) fn supports<U: 'static>() -> bool {
        TypeId::of::<U>() == TypeId::of::<crate::chromosomes::Range<f64>>()
            || TypeId::of::<U>() == TypeId::of::<crate::chromosomes::Range<f32>>()
    }
}

/// Names the chromosome types [`HillClimbingConfig::supports`] accepts, for messages.
pub(crate) const HILL_CLIMBING_TYPES: &str = "Range<f64> and Range<f32>";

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
        match &self.method {
            LocalSearch::HillClimbing => &self.hill_climbing,
            LocalSearch::PermutationHillClimbing(config) => config,
            LocalSearch::SimulatedAnnealing(config) => config,
        }
    }
}
