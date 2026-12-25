//! MassDeduplication extension strategy.
//!
//! Removes duplicate chromosomes (the same gene ids and values), keeping the one
//! with the best fitness in each group. The GA loop handles regrowing the
//! population back to its target size.

use crate::configuration::{Goal, ProblemSolving};
use crate::niching::genotype::gene_key;
use crate::traits::LinearChromosome;
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};

/// Applies mass deduplication: removes chromosomes with the same sequence of genes,
/// compared by id and, for `Range` and `Binary` genes, also by value.
///
/// For each group of duplicates, the one with the best fitness is kept.
/// The population may be smaller after this operation; the GA loop handles regrowth.
///
/// # Examples
///
/// ```rust,no_run
/// use genetic_algorithms::operations::extension::mass_deduplication::mass_deduplication;
/// use genetic_algorithms::chromosomes::Binary;
/// use genetic_algorithms::configuration::ProblemSolving;
/// let mut population: Vec<Binary> = vec![Binary::new(); 20];
/// mass_deduplication(&mut population, ProblemSolving::Maximization);
/// ```
pub fn mass_deduplication<U: LinearChromosome>(
    chromosomes: &mut Vec<U>,
    problem_solving: ProblemSolving,
) {
    mass_deduplication_for(chromosomes, problem_solving.into());
}

/// [`mass_deduplication`] for callers that know the fitness target.
pub(crate) fn mass_deduplication_for<U: LinearChromosome>(chromosomes: &mut Vec<U>, goal: Goal) {
    if chromosomes.is_empty() {
        return;
    }

    let original_len = chromosomes.len();

    // Sort by fitness (best first) so when we encounter duplicates,
    // the first one seen is the best.
    chromosomes.sort_by(|a, b| goal.rank(a.fitness(), b.fitness()));

    // Use the ids and values of the genes as the deduplication key via incremental DefaultHasher.
    // On the common path (no collision), no Vec is allocated.
    let mut seen: HashMap<u64, Vec<(i32, u64)>> = HashMap::new();
    chromosomes.retain(|c| {
        // Incremental hash of the genes — no Vec allocation on common path
        let mut hasher = DefaultHasher::new();
        for g in c.dna() {
            gene_key(g).hash(&mut hasher);
        }
        let h = hasher.finish();

        match seen.entry(h) {
            std::collections::hash_map::Entry::Vacant(e) => {
                // First chromosome with this hash — store its genes for collision check
                let keys: Vec<_> = c.dna().iter().map(gene_key).collect();
                e.insert(keys);
                true // keep
            }
            std::collections::hash_map::Entry::Occupied(e) => {
                // Hash collision — exact compare genes
                let keys: Vec<_> = c.dna().iter().map(gene_key).collect();
                if keys != *e.get() {
                    true // hash collision but distinct chromosome — keep
                } else {
                    false // true duplicate — remove (best was kept via prior sort)
                }
            }
        }
    });

    let removed = original_len - chromosomes.len();
    crate::log_info!(
        target = "extension_events",
        method = "mass_deduplication";
        "MassDeduplication applied: removed {} duplicates, {} unique remain",
        removed,
        chromosomes.len()
    );
}
