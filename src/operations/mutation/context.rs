//! Mutation with the engine state that some operators need.

use super::{differential, length_mutation, non_uniform, ValueMutable};
use crate::chromosomes::ChromosomeLength;
use crate::error::GaError;
use crate::operations::{DifferentialParams, Mutation, NonUniformParams};
use crate::traits::{LinearChromosome, MutationOperator, RealValuedMutation};

/// What an engine knows about the individual it is about to mutate.
pub(crate) struct MutationContext<'a, U> {
    /// Number of individuals `individual_at` can return.
    pub(crate) population_size: usize,
    /// The population the parents came from, by index.
    pub(crate) individual_at: &'a dyn Fn(usize) -> &'a U,
    /// Index of the parent of the mutated individual: never a differential donor.
    pub(crate) parent: usize,
    pub(crate) generation: usize,
    pub(crate) max_generations: usize,
    pub(crate) chromosome_length: ChromosomeLength,
}

/// Applies `mutation`, including the operators that `MutationOperator::mutate` rejects
/// because they need the population, the generation or the length limits.
pub(crate) fn mutate_in_context<U>(
    mutation: &Mutation,
    individual: &mut U,
    context: &MutationContext<'_, U>,
) -> Result<(), GaError>
where
    U: LinearChromosome + ValueMutable + RealValuedMutation + 'static,
{
    match mutation {
        Mutation::Differential(DifferentialParams { f }) => differential::differential_from(
            individual,
            context.population_size,
            context.individual_at,
            context.parent,
            f.unwrap_or(0.5),
        ),
        Mutation::NonUniform(NonUniformParams { b }) => non_uniform::non_uniform_any(
            individual,
            context.generation,
            context.max_generations,
            b.unwrap_or(2.0),
        ),
        Mutation::Insertion => {
            length_mutation::length_insertion_mutation(individual, context.chromosome_length)
        }
        Mutation::Deletion => {
            length_mutation::length_deletion_mutation(individual, context.chromosome_length)
        }
        other => other.mutate(individual, other),
    }
}
