//! Multi-group OX (Order Crossover) for `MultiUniqueChromosome<T>`.
//!
//! Applies OX independently within each permutation group defined by
//! `parent.group_ranges()` (a default method on `LinearChromosome` that
//! `MultiUniqueChromosome<T>` overrides). No gene ever crosses a group boundary
//! in the produced children — each group's permutation is recombined in isolation.
//! The children keep the groups of their parents.
//!
//! # Semantics
//!
//! Both parents must share the same group structure (equal `group_ranges()` results).
//! If the groups are empty, an error is returned (no silent no-op — RESEARCH Pitfall 7).
//! The DNA of both parents must have exactly as many genes as their groups cover.
//!
//! Random crossover point pairs are sampled independently per group — ensuring
//! each group-level OX gets a locally valid pair of positions.

use crate::error::GaError;
use crate::operations::crossover::order::ox_build_child;
use crate::traits::LinearChromosome;
use rand::Rng;

/// Multi-group Order Crossover (OX).
///
/// Applies `ox_build_child` independently to each group slice defined by
/// `parent_1.group_ranges()`. For each group, two random crossover positions
/// within the group's length are selected. Returns two children whose DNA is
/// the concatenation of group-local OX results — no gene migrates across group
/// boundaries. Each child starts as a clone of its parent, so it keeps the groups,
/// with NaN fitness and age 0.
///
/// # Errors
///
/// - `GaError::ConfigurationError` — if `parent_1.group_ranges()` is empty (chromosome
///   has no groups), if the two parents have different group structures, or if the DNA
///   of a parent does not have as many genes as its groups cover.
///
/// # Group size handling
///
/// - Groups of size 1: no crossover performed (single element copied from parent).
/// - Groups of size 2: positions (0, 1) are used (full segment crossover).
/// - Groups of size >= 3: two distinct positions are sampled randomly.
///
/// # Examples
///
/// ```rust,no_run
/// use genetic_algorithms::operations::crossover::multi_group_ox::multi_group_ox;
/// use genetic_algorithms::chromosomes::Binary;
/// let parent1 = Binary::new();
/// let parent2 = Binary::new();
/// let _ = multi_group_ox(&parent1, &parent2);
/// ```
///
/// # Errors
///
/// `ox_build_child` returns `Err(GaError::CrossoverError)` if gene IDs are not
/// unique within a group slice; this error is propagated to the caller.
pub fn multi_group_ox<U: LinearChromosome>(parent_1: &U, parent_2: &U) -> Result<Vec<U>, GaError> {
    let groups = parent_1.group_ranges();

    if groups.is_empty() {
        return Err(GaError::ConfigurationError(
            "MultiGroupOx needs chromosomes with groups, but this chromosome has none. \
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
            "MultiGroupOx: parents have different group structures. \
             Parent 1 groups: {:?}, Parent 2 groups: {:?}. \
             Ga::with_chromosome_template gives the same groups to every individual; \
             the other engines do not support chromosomes with groups.",
            groups, p2_groups
        )));
    }

    let p1_dna = parent_1.dna();
    let p2_dna = parent_2.dna();

    // The groups cover DNA[0..=end of the last group]; a shorter or longer DNA would
    // make the slices below fail (T-98-05).
    let covered = groups.last().map_or(0, |&(_, end)| end + 1);
    if p1_dna.len() != covered || p2_dna.len() != covered {
        return Err(GaError::ConfigurationError(format!(
            "MultiGroupOx: the groups cover {} genes, but parent 1 has {} and parent 2 has {}. \
             The initialization function must return one permutation per group, concatenated.",
            covered,
            p1_dna.len(),
            p2_dna.len()
        )));
    }

    // Each child starts as a clone of its parent, so it keeps the groups.
    let mut child_1 = parent_1.clone();
    let mut child_2 = parent_2.clone();

    let mut rng = crate::rng::make_rng();

    for (start, end) in &groups {
        let group_len = end - start + 1;

        // For groups of size 1, just copy from parent 1 (nothing to crossover).
        if group_len == 1 {
            // No crossover possible for a single element; parent 1 segment is used as-is.
            // child_dna_1 and child_dna_2 already contain the parent DNA, so no action needed.
            continue;
        }

        // For groups of size 2, the only valid position pair is (0, 1): full segment.
        // For groups of size >= 3, sample two distinct positions randomly.
        let (p1_pos, p2_pos) = if group_len == 2 {
            (0, 1)
        } else {
            let mut pos1 = rng.random_range(0..group_len);
            let mut pos2 = rng.random_range(0..group_len);
            while pos1 == pos2 {
                pos2 = rng.random_range(0..group_len);
            }
            if pos1 > pos2 {
                std::mem::swap(&mut pos1, &mut pos2);
            }
            (pos1, pos2)
        };

        // Apply OX within each group slice; reuse ox_build_child (pub(crate) since 48-01).
        // Returns Err(GaError::CrossoverError) if gene IDs are not unique within the group.
        let slice_1 = ox_build_child(
            &p1_dna[*start..=*end],
            &p2_dna[*start..=*end],
            p1_pos,
            p2_pos,
        )?;
        let slice_2 = ox_build_child(
            &p2_dna[*start..=*end],
            &p1_dna[*start..=*end],
            p1_pos,
            p2_pos,
        )?;
        child_1.dna_mut()[*start..=*end].clone_from_slice(&slice_1);
        child_2.dna_mut()[*start..=*end].clone_from_slice(&slice_2);
    }

    child_1.set_fitness(f64::NAN);
    child_2.set_fitness(f64::NAN);
    child_1.set_age(0);
    child_2.set_age(0);

    Ok(vec![child_1, child_2])
}
