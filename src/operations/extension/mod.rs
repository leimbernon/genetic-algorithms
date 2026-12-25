//! Extension operators for population diversity control.
//!
//! This module provides the [`factory`] dispatch function and individual
//! extension strategies. The correct strategy is selected at runtime based on
//! the [`Extension`] variant in the configuration.

pub mod mass_deduplication;
pub mod mass_degeneration;
pub mod mass_extinction;
pub mod mass_genesis;

use crate::configuration::{Goal, ProblemSolving};
use crate::error::GaError;
use crate::extension::configuration::ExtensionConfiguration;
use crate::traits::{ExtensionOperator, LinearChromosome};

use super::Extension;

/// Applies `method`, ranking the individuals by `goal`.
pub(crate) fn apply_for<U: LinearChromosome>(
    method: Extension,
    chromosomes: &mut Vec<U>,
    population_size: usize,
    goal: Goal,
    config: &ExtensionConfiguration,
) {
    match method {
        Extension::Noop => {}
        Extension::MassExtinction => {
            mass_extinction::mass_extinction_for(
                chromosomes,
                population_size,
                goal,
                config.survival_rate,
                config.elite_count,
            );
        }
        Extension::MassGenesis => {
            mass_genesis::mass_genesis_for(chromosomes, goal);
        }
        Extension::MassDegeneration => {
            mass_degeneration::mass_degeneration_for(
                chromosomes,
                goal,
                config.mutation_rounds,
                config.elite_count,
            );
        }
        Extension::MassDeduplication => {
            mass_deduplication::mass_deduplication_for(chromosomes, goal);
        }
    }
}

impl ExtensionOperator for Extension {
    fn apply_extension<U: LinearChromosome>(
        &self,
        chromosomes: &mut Vec<U>,
        population_size: usize,
        problem_solving: ProblemSolving,
        config: &ExtensionConfiguration,
    ) -> Result<(), GaError> {
        apply_for(
            *self,
            chromosomes,
            population_size,
            problem_solving.into(),
            config,
        );
        Ok(())
    }
}

/// Dispatches extension according to the configured method.
///
/// # Returns
///
/// `Ok(())` after applying the extension, or `Err(GaError)` on failure.
pub fn factory<U: LinearChromosome>(
    method: Extension,
    chromosomes: &mut Vec<U>,
    population_size: usize,
    problem_solving: ProblemSolving,
    config: &ExtensionConfiguration,
) -> Result<(), GaError> {
    method.apply_extension(chromosomes, population_size, problem_solving, config)
}
