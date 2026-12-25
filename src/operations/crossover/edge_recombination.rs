//! Edge Recombination Crossover (ERX) implementation.

use crate::error::GaError;
use crate::traits::{GeneT, LinearChromosome};
use rand::Rng;
use std::borrow::Cow;
use std::collections::{HashMap, HashSet};

/// Edge Recombination Crossover (Whitley 1989). Permutation operator that
/// preserves adjacency relationships from both parents. Produces 2 children.
///
/// Algorithm:
/// 1. Build a union adjacency map where each gene ID maps to the set of its
///    neighbours in either parent (circular: first and last genes are adjacent).
/// 2. Starting from a chosen gene, iteratively select the next gene as the
///    unvisited neighbour with the fewest remaining unvisited neighbours.
/// 3. A tie between neighbours with equally short lists goes to the smallest gene
///    id (D-10). An exhausted neighbour list falls back to a random unvisited gene
///    (D-06).
///
/// # Examples
///
/// ```rust,no_run
/// use genetic_algorithms::operations::crossover::erx;
/// use genetic_algorithms::chromosomes::Binary;
/// let parent1 = Binary::new();
/// let parent2 = Binary::new();
/// let _ = erx(&parent1, &parent2);
/// ```
///
/// # Errors
/// - [`GaError::CrossoverError`] if parent lengths differ.
/// - [`GaError::CrossoverError`] if length < 2 (D-07).
/// - [`GaError::CrossoverError`] if either parent has duplicate gene IDs, or if
///   both parents do not contain the same gene set (D-08).
pub fn erx<U: LinearChromosome>(parent_1: &U, parent_2: &U) -> Result<Vec<U>, GaError> {
    let len = parent_1.dna().len();
    if len != parent_2.dna().len() {
        return Err(GaError::CrossoverError(format!(
            "Parents must have the same DNA length. Parent 1: {}, Parent 2: {}",
            len,
            parent_2.dna().len()
        )));
    }
    if len < 2 {
        return Err(GaError::CrossoverError(
            "EdgeRecombination crossover requires DNA of length >= 2".to_string(),
        ));
    }

    // D-08: gene uniqueness on both parents
    let ids_p1: HashSet<i32> = parent_1.dna().iter().map(|g| g.id()).collect();
    if ids_p1.len() != len {
        return Err(GaError::CrossoverError(
            "EdgeRecombination crossover requires unique gene IDs in parent_1 (permutation chromosomes only)".to_string(),
        ));
    }
    let ids_p2: HashSet<i32> = parent_2.dna().iter().map(|g| g.id()).collect();
    if ids_p2.len() != len {
        return Err(GaError::CrossoverError(
            "EdgeRecombination crossover requires unique gene IDs in parent_2 (permutation chromosomes only)".to_string(),
        ));
    }
    if ids_p1 != ids_p2 {
        return Err(GaError::CrossoverError(
            "EdgeRecombination crossover requires both parents to be permutations of the same gene set".to_string(),
        ));
    }

    crate::log_debug!(target="crossover_events", method="edge_recombination"; "Starting ERX crossover");
    let mut rng = crate::rng::make_rng();

    // Build adjacency map (circular: index wraps at boundaries)
    let mut adj: HashMap<i32, HashSet<i32>> = HashMap::with_capacity(len);
    for g in parent_1.dna() {
        adj.entry(g.id()).or_default();
    }
    for parent_dna in [parent_1.dna(), parent_2.dna()] {
        for i in 0..len {
            let curr = parent_dna[i].id();
            let left = parent_dna[(i + len - 1) % len].id();
            let right = parent_dna[(i + 1) % len].id();
            adj.entry(curr).or_default().insert(left);
            adj.entry(curr).or_default().insert(right);
        }
    }

    // Build a lookup: gene_id -> Gene so we can reconstruct DNA from chosen IDs
    let gene_by_id: HashMap<i32, U::Gene> =
        parent_1.dna().iter().map(|g| (g.id(), g.clone())).collect();

    let all_ids: Vec<i32> = parent_1.dna().iter().map(|g| g.id()).collect();
    let start_1 = parent_1.dna()[0].id();
    let start_2 = parent_2.dna()[0].id();

    let child_ids_1 = erx_build_child(start_1, &mut adj.clone(), &all_ids, &mut rng);
    let child_ids_2 = erx_build_child(start_2, &mut adj, &all_ids, &mut rng);

    let dna_1: Vec<U::Gene> = child_ids_1
        .iter()
        .map(|id| {
            gene_by_id.get(id).cloned().ok_or_else(|| {
                GaError::CrossoverError(format!("ERX: gene id {} not found in parent_1", id))
            })
        })
        .collect::<Result<_, _>>()?;
    let dna_2: Vec<U::Gene> = child_ids_2
        .iter()
        .map(|id| {
            gene_by_id.get(id).cloned().ok_or_else(|| {
                GaError::CrossoverError(format!("ERX: gene id {} not found in parent_1", id))
            })
        })
        .collect::<Result<_, _>>()?;

    let mut child_1 = U::new();
    let mut child_2 = U::new();
    child_1.set_dna(Cow::Owned(dna_1));
    child_2.set_dna(Cow::Owned(dna_2));

    crate::log_debug!(target="crossover_events", method="edge_recombination"; "ERX crossover finished");
    Ok(vec![child_1, child_2])
}

/// Builds one ERX child starting from `start`.
///
/// Mutates `adj` in place (removing consumed entries) so the adjacency data
/// is not shared between the two child builds; callers must clone before the
/// first call when the map is needed for a second child.
fn erx_build_child(
    start: i32,
    adj: &mut HashMap<i32, HashSet<i32>>,
    all_ids: &[i32],
    rng: &mut impl Rng,
) -> Vec<i32> {
    let n = all_ids.len();
    let mut child = Vec::with_capacity(n);
    let mut visited: HashSet<i32> = HashSet::with_capacity(n);
    let mut current = start;

    for _ in 0..n {
        child.push(current);
        visited.insert(current);

        // Remove `current` from every neighbour set to keep tie-breaking counts
        // accurate (D-06 prep).
        let neighbors_of_current = adj.remove(&current).unwrap_or_default();
        for nbr_id in &neighbors_of_current {
            if let Some(set) = adj.get_mut(nbr_id) {
                set.remove(&current);
            }
        }

        if visited.len() == n {
            break;
        }

        let mut unvisited_neighbors: Vec<i32> = neighbors_of_current
            .into_iter()
            .filter(|id| !visited.contains(id))
            .collect();
        // Hash-set order is arbitrary and differs between runs; sorting makes the
        // tie-break below independent of it (D-10).
        unvisited_neighbors.sort();

        current = if unvisited_neighbors.is_empty() {
            // D-06 fallback: pick a random unvisited gene
            let remaining: Vec<i32> = all_ids
                .iter()
                .copied()
                .filter(|id| !visited.contains(id))
                .collect();
            if remaining.is_empty() {
                break;
            }
            remaining[rng.random_range(0..remaining.len())]
        } else {
            // Pick the unvisited neighbour with the fewest remaining unvisited
            // neighbours (smallest adjacency list after filtering). `min_by_key` keeps the
            // first minimum and the candidates are sorted, so a tie goes to the smallest
            // gene id (D-10).
            *unvisited_neighbors
                .iter()
                .min_by_key(|id| {
                    adj.get(id)
                        .map(|s| s.iter().filter(|n| !visited.contains(n)).count())
                        .unwrap_or(0)
                })
                .unwrap()
        };
    }
    child
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chromosomes::Binary as BinaryChromosome;
    use crate::genotypes::Binary as BinaryGene;
    use crate::rng::{EngineTag, RunStreams, Stage};

    fn parent(ids: &[i32]) -> BinaryChromosome {
        let mut c = BinaryChromosome::new();
        c.set_dna(Cow::Owned(
            ids.iter()
                .map(|&id| BinaryGene {
                    id,
                    value: id % 2 == 0,
                })
                .collect(),
        ));
        c
    }

    fn ids(c: &BinaryChromosome) -> Vec<i32> {
        c.dna().iter().map(|g| g.id()).collect()
    }

    /// The same parents under the same stream always give the same children, even when
    /// every adjacency list ties (the identity and its reverse have the same edges).
    #[test]
    fn same_parents_and_stream_give_the_same_children() {
        let forward: Vec<i32> = (0..8).collect();
        let backward: Vec<i32> = (0..8).rev().collect();
        let (p1, p2) = (parent(&forward), parent(&backward));
        let run = || {
            let _stage = RunStreams::new(Some(7), EngineTag::Ga).stage(0, Stage::Offspring);
            let children = erx(&p1, &p2).expect("erx");
            (ids(&children[0]), ids(&children[1]))
        };
        let reference = run();
        for repetition in 1..20 {
            assert_eq!(reference, run(), "repetition {repetition}");
        }
    }

    /// When two unvisited neighbours have equally short adjacency lists, the smaller
    /// gene id is chosen (D-10). From gene 1 of [1, 5, 3, 2, 4] the neighbours are 4
    /// and 5, each left with one unvisited neighbour, so the tie goes to 4.
    #[test]
    fn tie_between_neighbours_goes_to_the_smallest_id() {
        let p = parent(&[1, 5, 3, 2, 4]);
        for repetition in 0..20 {
            let _stage = RunStreams::new(Some(7), EngineTag::Ga).stage(0, Stage::Offspring);
            let children = erx(&p, &p).expect("erx");
            assert_eq!(ids(&children[0])[..2], [1, 4], "repetition {repetition}");
            assert_eq!(ids(&children[1])[..2], [1, 4], "repetition {repetition}");
        }
    }
}
