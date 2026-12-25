//! Rejuvenate crossover implementation.

use crate::error::GaError;
use crate::traits::LinearChromosome;
use std::borrow::Cow;

/// # Examples
///
/// ```rust,no_run
/// use genetic_algorithms::operations::crossover::rejuvenate;
/// use genetic_algorithms::chromosomes::Binary;
/// let parent1 = Binary::new();
/// let parent2 = Binary::new();
/// let _ = rejuvenate(&parent1, &parent2);
/// ```
///
/// Rejuvenate crossover: clones parents as offspring and resets their ages to zero.
///
/// Given parents `P1` and `P2`, produces children that are exact clones with age reset:
/// - child_1 = clone of P1 with age set to 0
/// - child_2 = clone of P2 with age set to 0
///
/// A parent with groups (`group_ranges()` not empty, as in `MultiUniqueChromosome`) is
/// cloned as a whole, so its child keeps the groups; the child also gets NaN fitness
/// and age 0. For every other chromosome the child is a new chromosome that takes only
/// the DNA of its parent, as before.
///
/// # Use cases
///
/// - Combating population aging: refreshes the age of top-performing individuals so
///   they are not eliminated by age-based survivor selection.
/// - Restarting evolution with best-known solutions while treating them as "new" individuals.
///
/// # Errors
///
/// Returns `Err(GaError::CrossoverError)` if parents have different DNA lengths.
pub fn rejuvenate<U: LinearChromosome>(parent_1: &U, parent_2: &U) -> Result<Vec<U>, GaError> {
    if parent_1.dna().len() != parent_2.dna().len() {
        return Err(GaError::CrossoverError(format!(
            "Parents must have the same DNA length. Parent 1: {}, Parent 2: {}",
            parent_1.dna().len(),
            parent_2.dna().len()
        )));
    }

    crate::log_debug!(target="crossover_events", method="rejuvenate"; "Starting rejuvenate crossover");

    // A chromosome with groups keeps them only if the child is a clone of the parent. Other
    // types keep the construction below: a clone would also carry fields such as
    // self-adaptive step sizes and change their results.
    let (child_1, child_2) = if parent_1.group_ranges().is_empty() {
        let mut child_1 = U::new();
        let mut child_2 = U::new();
        child_1.set_dna(Cow::Borrowed(parent_1.dna()));
        child_2.set_dna(Cow::Borrowed(parent_2.dna()));
        (child_1, child_2)
    } else {
        let mut child_1 = parent_1.clone();
        let mut child_2 = parent_2.clone();
        child_1.set_fitness(f64::NAN);
        child_2.set_fitness(f64::NAN);
        child_1.set_age(0);
        child_2.set_age(0);
        (child_1, child_2)
    };

    crate::log_debug!(target="crossover_events", method="rejuvenate"; "Rejuvenate crossover finished");
    Ok(vec![child_1, child_2])
}
