//! Inversion mutation operator.
//!
//! Reverses the order of genes between two randomly chosen positions in the
//! chromosome. Inversion mutation is especially useful for permutation
//! encodings (e.g., TSP) because it preserves the set of alleles while
//! changing their relative order. On a chromosome with groups (such as
//! `MultiUniqueChromosome`) the reversed sub-sequence lies inside one group, so no
//! gene crosses a group boundary.

pub(crate) use crate::traits::LinearChromosome;
use rand::Rng;

/// Inversion mutation: reverses the sub-sequence of genes between two
/// randomly selected positions.
///
/// Two indices are chosen at random; the genes in the inclusive range
/// `[lower, upper]` are then reversed in place. If the DNA has fewer than
/// 2 genes the function is a no-op.
///
/// On a chromosome with groups (`group_ranges()` not empty) the first index picks
/// the group, so a group is chosen in proportion to its size, and the second index
/// is drawn inside that group: the reversed range never leaves the group. A group
/// of one gene stays as it is. Chromosomes without groups draw both indices over the
/// whole DNA, exactly as before. A group that ends beyond the DNA is cut at the last
/// gene, and a gene beyond every group does not move.
///
/// # Examples
///
/// ```rust,no_run
/// use genetic_algorithms::operations::mutation::inversion;
/// use genetic_algorithms::chromosomes::Binary;
/// let mut chromosome = Binary::new();
/// inversion(&mut chromosome);
/// ```
pub fn inversion<U: LinearChromosome>(individual: &mut U) {
    // Starting the inversion mutation and obtaining two random indices
    crate::log_debug!(target="mutation_events", method="inversion"; "Starting the inversion mutation");
    if individual.dna().len() < 2 {
        return;
    }
    let mut rng = crate::rng::make_rng();
    let len = individual.dna().len();

    // Select two random indices; the second one stays inside the group of the first.
    let index_1 = rng.random_range(0..len);
    // Empty for every type without groups: no allocation and the same draws as before.
    let ranges = individual.group_ranges();
    let index_2 = match ranges
        .iter()
        .find(|(start, end)| (*start..=*end).contains(&index_1))
    {
        // A group that ends beyond the DNA is cut at the last gene.
        Some(&(start, end)) => rng.random_range(start..=end.min(len - 1)),
        None if ranges.is_empty() => rng.random_range(0..len),
        // A gene beyond every group stays where it is.
        None => index_1,
    };
    let (lower_index, higher_index) = if index_1 < index_2 {
        (index_1, index_2)
    } else {
        (index_2, index_1)
    };

    crate::log_trace!(target="mutation_events", method="inversion"; "Mutation lower index: {}, mutation higher index: {}", lower_index, higher_index);

    // Reverse the sub-sequence in-place
    individual.dna_mut()[lower_index..=higher_index].reverse();

    crate::log_debug!(target="mutation_events", method="inversion"; "Inversion mutation finished");
}
