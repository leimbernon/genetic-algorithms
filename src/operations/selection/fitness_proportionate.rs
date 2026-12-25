//! Fitness-proportionate selection operators.
//!
//! Provides two classic selection methods where an individual's probability of
//! being selected is proportional to its weight:
//!
//! - [`roulette_wheel_selection`] — each parent is chosen independently by
//!   spinning a roulette wheel weighted by fitness.
//! - [`stochastic_universal_sampling`] — evenly spaced pointers on a single
//!   spin of the wheel, producing a lower-variance set of parents.
//!
//! The weight is the fitness when no value is negative and the total is positive. In every
//! other case (a negative fitness, a total that is zero or infinite) the weight is the distance
//! to the worst individual, so any fitness works: the worst individual is never chosen and
//! equal values weigh the same. Only an empty population or a NaN fitness returns no groups.

use super::goal::scores_to_weights;
use crate::traits::ChromosomeT;
use rand::Rng;

/// The weight of each individual of the population.
///
/// The fitness values themselves when none is negative and their total is positive and
/// finite, so the populations that always worked choose the same parents as before. In every
/// other case the distance to the worst individual (see `scores_to_weights`). A NaN stays NaN,
/// and the caller returns no groups for it.
fn weights<U: ChromosomeT>(chromosomes: &[U]) -> Vec<f64> {
    let mut weights: Vec<f64> = chromosomes.iter().map(|ind| ind.fitness()).collect();
    let total: f64 = weights.iter().sum();
    if weights.iter().all(|&w| w >= 0.0) && total > 0.0 && total.is_finite() {
        return weights;
    }
    scores_to_weights(&mut weights);
    weights
}

/// Roulette-wheel selection (fitness-proportionate).
///
/// Each individual's selection probability equals its weight divided by the
/// total weight. The weight is the fitness when no value is negative and the
/// total is positive; otherwise it is the distance to the worst individual, so
/// any fitness works. Parents are selected independently by generating a random
/// spin in `[0, total_weight)` and walking the cumulative distribution.
///
/// Returns an empty vector for an empty population or when a fitness is NaN.
///
/// # Arguments
///
/// * `chromosomes` - Population to select from.
/// * `couples` - Number of parent groups to produce.
/// * `num_parents` - Number of parents per group (must be >= 2).
///
/// # Examples
///
/// ```rust,no_run
/// use genetic_algorithms::operations::selection::roulette_wheel_selection;
/// use genetic_algorithms::chromosomes::Binary;
/// let population: Vec<Binary> = vec![Binary::new(); 10];
/// let pairs = roulette_wheel_selection(&population, 5, 2);
/// ```
pub fn roulette_wheel_selection<U: ChromosomeT>(
    chromosomes: &[U],
    couples: usize,
    num_parents: usize,
) -> Vec<Vec<usize>> {
    let num_parents = num_parents.max(2);
    let mut mating = Vec::new();

    //1- Calculate the weights and their sum
    crate::log_debug!(target="selection_events", method="roulette_wheel_selection"; "Starting the roulette wheel selection");
    let weights = weights(chromosomes);
    let total_fitness: f64 = weights.iter().sum();

    let mut rng = crate::rng::make_rng();

    crate::log_trace!(target="selection_events", method="roulette_wheel_selection"; "Total weight: {}", total_fitness);

    // Only an empty population or a NaN fitness leaves no positive finite total
    if !(total_fitness > 0.0 && total_fitness.is_finite()) {
        crate::log_debug!(target="selection_events", method="roulette_wheel_selection"; "Roulette wheel selection finished");
        return mating;
    }

    //2- Build cumulative weight array
    let mut cumulative_fitness = Vec::with_capacity(chromosomes.len());
    let mut running_sum = 0.0;
    for weight in weights.iter() {
        running_sum += weight;
        cumulative_fitness.push(running_sum);
    }

    //3- Select couples * num_parents parents using the roulette wheel
    let num_selections = couples * num_parents;
    let mut selected = Vec::with_capacity(num_selections);

    for _ in 0..num_selections {
        let spin = rng.random_range(0.0..total_fitness);
        // Find the first chromosome whose cumulative fitness exceeds the spin value
        let chosen = cumulative_fitness.partition_point(|&cumulative| cumulative <= spin);
        // Clamp to valid index range in case of floating point edge cases
        let chosen = chosen.min(chromosomes.len() - 1);
        selected.push(chosen);
        crate::log_trace!(target="selection_events", method="roulette_wheel_selection"; "Selected chromosome {} with spin {}", chosen, spin);
    }

    //4- Group selected parents into N-ary groups
    for group in selected.chunks_exact(num_parents) {
        mating.push(group.to_vec());
    }

    crate::log_debug!(target="selection_events", method="roulette_wheel_selection"; "Roulette wheel selection finished");
    mating
}

/// Stochastic Universal Sampling (SUS).
///
/// A low-variance alternative to roulette-wheel selection. A single random
/// starting point is chosen, then equally spaced pointers are placed along
/// the cumulative fitness distribution to select `couples * num_parents` parents.
///
/// SUS guarantees that individuals with very high fitness are selected
/// roughly the expected number of times, reducing the sampling noise
/// inherent in independent roulette spins.
///
/// The weights are those of [`roulette_wheel_selection`]: the fitness when no value is
/// negative and the total is positive, otherwise the distance to the worst individual.
/// Returns an empty vector for an empty population, for no couples, or when a fitness is NaN.
///
/// # Arguments
///
/// * `chromosomes` - Population to select from.
/// * `couples` - Number of parent groups to produce.
/// * `num_parents` - Number of parents per group (must be >= 2).
///
/// # Examples
///
/// ```rust,no_run
/// use genetic_algorithms::operations::selection::stochastic_universal_sampling;
/// use genetic_algorithms::chromosomes::Binary;
/// let population: Vec<Binary> = vec![Binary::new(); 10];
/// let pairs = stochastic_universal_sampling(&population, 5, 2);
/// ```
pub fn stochastic_universal_sampling<U: ChromosomeT>(
    chromosomes: &[U],
    couples: usize,
    num_parents: usize,
) -> Vec<Vec<usize>> {
    let num_parents = num_parents.max(2);
    crate::log_debug!(target="selection_events", method="stochastic_universal_sampling"; "Starting the stochastic universal sampling selection");
    let mut mating = Vec::new();

    if chromosomes.is_empty() || couples == 0 {
        return mating;
    }

    let num_selections = couples * num_parents;
    crate::log_trace!(target="selection_events", method="stochastic_universal_sampling"; "Chromosome selections: {}", num_selections);

    //1- Calculate the total weight and build the cumulative weight array
    let weights = weights(chromosomes);
    let total: f64 = weights.iter().sum();
    crate::log_trace!(target="selection_events", method="stochastic_universal_sampling"; "Total weight: {}", total);

    // Only a NaN fitness leaves no positive finite total here
    if !(total > 0.0 && total.is_finite()) {
        return mating;
    }

    let mut cumulative_fitness = Vec::with_capacity(chromosomes.len());
    let mut cumulative = 0.0;
    for weight in weights.iter() {
        cumulative += weight;
        cumulative_fitness.push(cumulative);
        crate::log_trace!(target="selection_events", method="stochastic_universal_sampling"; "Selection probability {}", cumulative / total);
    }

    //2- Calculate the pointer distance and the starting point between 0 and the pointer distance
    let pointer_distance = total / num_selections as f64;
    let mut rng = crate::rng::make_rng();
    let starting_point = rng.random_range(0.0..pointer_distance);
    crate::log_trace!(target="selection_events", method="stochastic_universal_sampling"; "pointer distance {} - starting point {}", pointer_distance, starting_point);

    //3- Walk pointers and select individuals
    let mut selected = Vec::with_capacity(num_selections);
    let mut cumulative_idx = 0;

    for pointer_num in 0..num_selections {
        let pointer = starting_point + (pointer_num as f64) * pointer_distance;
        // Advance through the cumulative fitness array until we find the chromosome
        // that this pointer lands on
        while cumulative_idx < chromosomes.len() - 1 && cumulative_fitness[cumulative_idx] < pointer
        {
            cumulative_idx += 1;
        }
        selected.push(cumulative_idx);
    }

    //4- Group the selected indices into N-ary parent groups
    for group in selected.chunks(num_parents) {
        if group.len() == num_parents {
            mating.push(group.to_vec());
        }
    }

    crate::log_debug!(target="selection_events", method="stochastic_universal_sampling"; "Stochastic universal sampling finished");
    mating
}
