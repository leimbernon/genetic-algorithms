//! MassDegeneration extension strategy.
//!
//! Applies multiple rounds of swap mutation to non-elite chromosomes,
//! then marks their fitness as NaN for re-evaluation.

use crate::configuration::{Goal, ProblemSolving};
use crate::operations::mutation::swap::swap;
use crate::traits::LinearChromosome;
/// Applies mass degeneration: protects elite chromosomes and applies
/// `mutation_rounds` of swap mutation to all others, resetting their fitness.
///
/// # Examples
///
/// ```rust,no_run
/// use genetic_algorithms::operations::extension::mass_degeneration::mass_degeneration;
/// use genetic_algorithms::chromosomes::Binary;
/// use genetic_algorithms::configuration::ProblemSolving;
/// let mut population: Vec<Binary> = vec![Binary::new(); 20];
/// mass_degeneration(&mut population, ProblemSolving::Maximization, 3, 2);
/// ```
pub fn mass_degeneration<U: LinearChromosome>(
    chromosomes: &mut [U],
    problem_solving: ProblemSolving,
    mutation_rounds: usize,
    elite_count: usize,
) {
    mass_degeneration_for(
        chromosomes,
        problem_solving.into(),
        mutation_rounds,
        elite_count,
    );
}

/// [`mass_degeneration`] for callers that know the fitness target.
pub(crate) fn mass_degeneration_for<U: LinearChromosome>(
    chromosomes: &mut [U],
    goal: Goal,
    mutation_rounds: usize,
    elite_count: usize,
) {
    if chromosomes.is_empty() {
        return;
    }

    let elite_count = elite_count.min(chromosomes.len());

    // Sort by fitness (best first)
    chromosomes.sort_by(|a, b| goal.rank(a.fitness(), b.fitness()));

    // Apply mutation rounds to non-elite chromosomes
    for chromosome in chromosomes.iter_mut().skip(elite_count) {
        for _ in 0..mutation_rounds {
            swap(chromosome);
        }
        // Mark fitness as NaN so it gets re-evaluated
        chromosome.set_fitness(f64::NAN);
    }

    crate::log_info!(
        target = "extension_events",
        method = "mass_degeneration";
        "MassDegeneration applied: {} mutation rounds on {} non-elite chromosomes",
        mutation_rounds,
        chromosomes.len().saturating_sub(elite_count)
    );
}
