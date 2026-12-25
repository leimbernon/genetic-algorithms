//! Deterministic Crowding survivor selection.
//!
//! Implements a niching strategy where each offspring competes only against the
//! parent it most closely resembles (by genotype), rather than against the entire
//! population. This preserves multiple fitness peaks naturally.
//!
//! **Algorithm:**
//! 1. Partition the population into offspring (`age() == 0`) and parents (`age() > 0`).
//! 2. For each offspring, find the most similar available parent: the one at the smallest
//!    Euclidean distance for numeric genes (`Range`, `MultiRangeGenotype`), or with the fewest
//!    differing genes otherwise.
//! 3. Keep the fitter of the (offspring, most-similar-parent) pair; discard the other.
//! 4. Offspring that have no available parent to pair with survive unconditionally.

use crate::configuration::{Goal, ProblemSolving};
use crate::niching::genotype::dna_distance;
use crate::traits::LinearChromosome;
/// Deterministic Crowding survivor selection.
///
/// Each offspring competes against its most similar parent: by Euclidean distance for numeric
/// genes, by the number of differing genes otherwise.
/// The fitter individual of the pair survives; the other is removed. Offspring
/// with no available parent survive unconditionally.
///
/// The population is modified in place, and its final size reflects the outcome of the
/// crowding competition. This function has no `ProblemSolving`: the higher fitness wins.
/// [`factory`](super::factory) follows the one in its `LimitConfiguration`.
///
/// # Arguments
///
/// * `chromosomes` - Combined parents + offspring (modified in place).
///
/// # Examples
///
/// ```rust,no_run
/// use genetic_algorithms::operations::survivor::deterministic_crowding;
/// use genetic_algorithms::chromosomes::Binary;
/// let mut population: Vec<Binary> = vec![Binary::new(); 20];
/// deterministic_crowding(&mut population);
/// ```
pub fn deterministic_crowding<U: LinearChromosome>(chromosomes: &mut Vec<U>) {
    crowding_for(chromosomes, ProblemSolving::Maximization.into());
}

/// [`deterministic_crowding`] in the direction of `goal`.
pub(crate) fn crowding_for<U: LinearChromosome>(chromosomes: &mut Vec<U>, goal: Goal) {
    crate::log_debug!(target="survivor_events", method="deterministic_crowding"; "Starting deterministic crowding survivor");

    // Partition indices into offspring (age==0) and parents (age>0).
    let mut offspring_indices: Vec<usize> = Vec::new();
    let mut parent_indices: Vec<usize> = Vec::new();

    for (i, c) in chromosomes.iter().enumerate() {
        if c.age() == 0 {
            offspring_indices.push(i);
        } else {
            parent_indices.push(i);
        }
    }

    crate::log_trace!(target="survivor_events", method="deterministic_crowding";
        "Offspring: {} | Parents: {}", offspring_indices.len(), parent_indices.len());

    // Track which indices survive.
    // Start with all parents surviving; we'll update as crowding pairs are resolved.
    let total = chromosomes.len();
    let mut survive = vec![true; total];

    // Track which parent indices are still available for pairing.
    let mut available_parents: Vec<usize> = parent_indices.clone();

    for &off_idx in &offspring_indices {
        if available_parents.is_empty() {
            // No parent available — offspring survives unconditionally (D-06).
            crate::log_trace!(target="survivor_events", method="deterministic_crowding";
                "Offspring {} has no available parent; survives unconditionally", off_idx);
            continue;
        }

        // Find the most similar available parent (minimum distance).
        let (best_pos, best_parent_idx, _) = available_parents
            .iter()
            .enumerate()
            .map(|(pos, &par_idx)| {
                let dist = dna_distance(chromosomes[off_idx].dna(), chromosomes[par_idx].dna());
                (pos, par_idx, dist)
            })
            .min_by(|a, b| a.2.total_cmp(&b.2))
            .expect("available_parents is non-empty");

        // Keep the fitter individual; remove the other.
        // Use partial_cmp so that NaN is treated as -infinity: a NaN chromosome
        // always loses, preventing silent wrong-winner selection on either side.
        let off_fitness = chromosomes[off_idx].fitness();
        let par_fitness = chromosomes[best_parent_idx].fitness();
        let off_wins = goal
            .score(off_fitness)
            .partial_cmp(&goal.score(par_fitness))
            .map(|ord| ord != std::cmp::Ordering::Less)
            .unwrap_or(false); // NaN on either side -> offspring loses

        if off_wins {
            // Offspring wins — remove parent.
            survive[best_parent_idx] = false;
            crate::log_trace!(target="survivor_events", method="deterministic_crowding";
                "Offspring {} (fit={}) beats parent {} (fit={})", off_idx, off_fitness, best_parent_idx, par_fitness);
        } else {
            // Parent wins — remove offspring.
            survive[off_idx] = false;
            crate::log_trace!(target="survivor_events", method="deterministic_crowding";
                "Parent {} (fit={}) beats offspring {} (fit={})", best_parent_idx, par_fitness, off_idx, off_fitness);
        }

        // Remove the matched parent from the available pool regardless of winner.
        available_parents.swap_remove(best_pos);
    }

    // Retain only survivors, preserving original order.
    let mut i = 0;
    chromosomes.retain(|_| {
        let keep = survive[i];
        i += 1;
        keep
    });

    crate::log_debug!(target="survivor_events", method="deterministic_crowding";
        "Deterministic crowding finished: {} survivors", chromosomes.len());
}
