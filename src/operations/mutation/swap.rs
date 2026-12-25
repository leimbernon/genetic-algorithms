//! Swap mutation operator.
//!
//! Selects two random positions in a chromosome's DNA and exchanges their
//! genes. This is one of the simplest mutation operators and works with any
//! chromosome type. On a chromosome with groups (such as `MultiUniqueChromosome`)
//! both positions lie inside one group, so no gene crosses a group boundary.

use crate::traits::LinearChromosome;
pub(crate) use rand::Rng;

/// Swap mutation: randomly selects two positions in the chromosome and
/// exchanges their genes.
///
/// This operator preserves all alleles (no values are created or destroyed),
/// making it suitable for both value-encoded and permutation-encoded
/// chromosomes. If the DNA has fewer than 2 genes the function is a no-op.
///
/// On a chromosome with groups (`group_ranges()` not empty) the first position
/// picks the group, so a group is chosen in proportion to its size, and the second
/// position is drawn inside that group: a gene never leaves its group. A group of
/// one gene stays as it is. Chromosomes without groups draw both positions over the
/// whole DNA, exactly as before. A group that ends beyond the DNA is cut at the last
/// gene, and a gene beyond every group does not move.
///
/// # Examples
///
/// ```rust,no_run
/// use genetic_algorithms::operations::mutation::swap;
/// use genetic_algorithms::chromosomes::Binary;
/// let mut chromosome = Binary::new();
/// swap(&mut chromosome);
/// ```
pub fn swap<U: LinearChromosome>(chromosome: &mut U) {
    //Getting two random genes from the dna of the chromosome
    crate::log_debug!(target="mutation_events", method="swap"; "Starting the swap mutation");
    if chromosome.dna().len() < 2 {
        return;
    }
    let mut rng = crate::rng::make_rng();
    let len = chromosome.dna().len();
    let index_1 = rng.random_range(0..len);
    // Empty for every type without groups: no allocation and the same draws as before.
    let ranges = chromosome.group_ranges();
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
    crate::log_trace!(target="mutation_events", method="swap"; "Mutation index 1: {}, mutation index 2: {}", index_1, index_2);

    //Swapping both genes in-place
    chromosome.dna_mut().swap(index_1, index_2);
    crate::log_debug!(target="mutation_events", method="swap"; "Swap mutation finished");
}
