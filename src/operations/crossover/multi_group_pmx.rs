//! Multi-group PMX (Partially Mapped Crossover) for `MultiUniqueChromosome<T>`.
//!
//! Builds each child group by group, using `parent.group_ranges()` (a default method
//! on `LinearChromosome` that `MultiUniqueChromosome<T>` overrides). No gene ever
//! crosses a group boundary in the produced children, and the children keep the
//! groups of their parents.
//!
//! # Semantics
//!
//! Both parents must share the same group structure (equal `group_ranges()` results).
//! If the groups are empty, an error is returned (no silent no-op — RESEARCH Pitfall 7).
//! The DNA of both parents must have exactly as many genes as their groups cover.
//!
//! # Known limit
//!
//! The cut points of each group span the whole group, so the segment that PMX copies
//! is the entire group of one parent: each child group equals the same group of its
//! parent. [`multi_group_ox`](super::multi_group_ox::multi_group_ox) is the crossover
//! that mixes the genes of the two parents inside a group.

use crate::error::GaError;
use crate::operations::crossover::pmx::pmx_build_child;
use crate::traits::{GeneT, LinearChromosome};

/// Multi-group Partially Mapped Crossover (PMX).
///
/// Applies `pmx_build_child` independently to each group slice defined by
/// `parent_1.group_ranges()`. Returns two children whose DNA is the concatenation
/// of group-local PMX results — no gene migrates across group boundaries. Each child
/// starts as a clone of its parent, so it keeps the groups, with NaN fitness and age 0.
///
/// # Errors
///
/// - `GaError::ConfigurationError` — if `parent_1.group_ranges()` is empty (chromosome
///   has no groups), if the two parents have different group structures, or if the DNA
///   of a parent does not have as many genes as its groups cover.
/// - `GaError::CrossoverError` — if a group does not hold the same gene IDs in both
///   parents (parents must be permutations within each group).
///
/// # Examples
///
/// ```rust,no_run
/// use genetic_algorithms::operations::crossover::multi_group_pmx::multi_group_pmx;
/// use genetic_algorithms::chromosomes::Binary;
/// let parent1 = Binary::new();
/// let parent2 = Binary::new();
/// let _ = multi_group_pmx(&parent1, &parent2);
/// ```
pub fn multi_group_pmx<U: LinearChromosome>(parent_1: &U, parent_2: &U) -> Result<Vec<U>, GaError> {
    let groups = parent_1.group_ranges();

    if groups.is_empty() {
        return Err(GaError::ConfigurationError(
            "MultiGroupPmx needs chromosomes with groups, but this chromosome has none. \
             Call Ga::with_chromosome_template(MultiUniqueChromosome::new(groups)) so that \
             every individual gets its groups. Only Ga supports chromosomes with groups; \
             the other engines do not."
                .to_string(),
        ));
    }

    // Defensive: both parents must have the same group structure (T-48-11).
    let p2_groups = parent_2.group_ranges();
    if groups != p2_groups {
        return Err(GaError::ConfigurationError(format!(
            "MultiGroupPmx: parents have different group structures. \
             Parent 1 groups: {:?}, Parent 2 groups: {:?}. \
             Ga::with_chromosome_template gives the same groups to every individual; \
             the other engines do not support chromosomes with groups.",
            groups, p2_groups
        )));
    }

    // The groups cover DNA[0..=end of the last group]; a shorter or longer DNA would
    // make the slices below fail (T-98-01).
    let covered = groups.last().map_or(0, |&(_, end)| end + 1);
    let p1_len = parent_1.dna().len();
    let p2_len = parent_2.dna().len();
    if p1_len != covered || p2_len != covered {
        return Err(GaError::ConfigurationError(format!(
            "MultiGroupPmx: the groups cover {} genes, but parent 1 has {} and parent 2 has {}. \
             The initialization function must return one permutation per group, concatenated.",
            covered, p1_len, p2_len
        )));
    }

    // `pmx_build_child` panics or never ends when an ID is missing in one of the parents.
    let sorted_ids = |parent: &U, start: usize, end: usize| {
        let mut ids: Vec<i32> = parent.dna()[start..=end].iter().map(|g| g.id()).collect();
        ids.sort_unstable();
        ids.dedup();
        ids
    };
    for &(start, end) in &groups {
        if sorted_ids(parent_1, start, end) != sorted_ids(parent_2, start, end) {
            return Err(GaError::CrossoverError(format!(
                "MultiGroupPmx: the group at genes {}..={} does not hold the same gene IDs in \
                 both parents. The initialization function must return one permutation per group.",
                start, end
            )));
        }
    }

    // Each child starts as a clone of its parent, so it keeps the groups.
    let mut child_1 = parent_1.clone();
    let mut child_2 = parent_2.clone();

    for (start, end) in &groups {
        let group_len = end - start;
        // Apply PMX within each group slice; reuse pmx_build_child (pub(crate) since 48-01)
        let slice_1 = pmx_build_child(
            &parent_1.dna()[*start..=*end],
            &parent_2.dna()[*start..=*end],
            0,
            group_len,
        );
        let slice_2 = pmx_build_child(
            &parent_2.dna()[*start..=*end],
            &parent_1.dna()[*start..=*end],
            0,
            group_len,
        );
        child_1.dna_mut()[*start..=*end].clone_from_slice(&slice_1);
        child_2.dna_mut()[*start..=*end].clone_from_slice(&slice_2);
    }

    child_1.set_fitness(f64::NAN);
    child_2.set_fitness(f64::NAN);
    child_1.set_age(0);
    child_2.set_age(0);

    Ok(vec![child_1, child_2])
}
