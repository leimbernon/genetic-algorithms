//! Comparison of DNA by the values of its genes.
//!
//! `GeneT::id()` alone does not tell two solutions apart: the genes of a `Range` chromosome
//! usually share one id, and the id of a `Binary` gene is its position. For the built-in gene
//! types that carry a value the comparison uses it. Any other gene type is compared by id.

use crate::genotypes::{Binary, MultiRangeGenotype, Range};
use crate::traits::GeneT;
use std::any::Any;

/// The value of a numeric gene, or `None` for any other gene type.
fn number<G: GeneT + 'static>(gene: &G) -> Option<f64> {
    let gene = gene as &dyn Any;
    macro_rules! try_type {
        ($t:ty) => {
            if let Some(g) = gene.downcast_ref::<Range<$t>>() {
                return Some(g.value as f64);
            }
            if let Some(g) = gene.downcast_ref::<MultiRangeGenotype<$t>>() {
                return Some(g.value as f64);
            }
        };
    }
    try_type!(f64);
    try_type!(f32);
    try_type!(i32);
    try_type!(i64);
    None
}

/// Two genes are the same when their keys are equal.
pub(crate) fn gene_key<G: GeneT + 'static>(gene: &G) -> (i32, u64) {
    let value = match number(gene) {
        // `+ 0.0` turns -0.0 into 0.0
        Some(value) => (value + 0.0).to_bits(),
        None => (gene as &dyn Any)
            .downcast_ref::<Binary>()
            .is_some_and(|g| g.value) as u64,
    };
    (gene.id(), value)
}

/// The number of positions where the genes differ. A position that only one DNA has counts.
pub(crate) fn differing_genes<G: GeneT + 'static>(a: &[G], b: &[G]) -> usize {
    let differing = a
        .iter()
        .zip(b)
        .filter(|(a, b)| gene_key(*a) != gene_key(*b));
    differing.count() + a.len().abs_diff(b.len())
}

/// Euclidean distance for numeric genes, where a missing gene counts as 0.0, and the number of
/// differing genes for any other type.
pub(crate) fn dna_distance<G: GeneT + 'static>(a: &[G], b: &[G]) -> f64 {
    let is_numeric = a.first().or(b.first()).is_some_and(|g| number(g).is_some());
    if !is_numeric {
        return differing_genes(a, b) as f64;
    }
    let value = |dna: &[G], i: usize| dna.get(i).and_then(number).unwrap_or(0.0);
    (0..a.len().max(b.len()))
        .map(|i| (value(a, i) - value(b, i)).powi(2))
        .sum::<f64>()
        .sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::genotypes::{List, UniqueGenotype};

    fn range<T: Copy + Default>(values: &[T]) -> Vec<Range<T>> {
        values.iter().map(|&v| Range::new(0, vec![], v)).collect()
    }

    #[test]
    fn numeric_genes_use_the_euclidean_distance() {
        assert_eq!(dna_distance(&range(&[1.0, 2.0]), &range(&[4.0, 6.0])), 5.0);
        assert_eq!(dna_distance(&range(&[1_i32, 2]), &range(&[4, 6])), 5.0);
        assert_eq!(dna_distance(&range(&[3.0_f32]), &range(&[3.0, 4.0])), 4.0);
        let multi = |v| vec![MultiRangeGenotype::new(0, 0_i64, 9, v, 0.1)];
        assert_eq!(dna_distance(&multi(7), &multi(5)), 2.0);
        assert_eq!(dna_distance::<Range<f64>>(&[], &[]), 0.0);
    }

    #[test]
    fn other_genes_count_the_differences() {
        let bits = |values: &[bool]| -> Vec<Binary> {
            let genes = values.iter().enumerate();
            genes
                .map(|(i, &value)| Binary {
                    id: i as i32,
                    value,
                })
                .collect()
        };
        let (a, b) = (
            bits(&[true, false, true]),
            bits(&[true, true, false, false]),
        );
        assert_eq!(dna_distance(&a, &b), 3.0);
        assert_eq!(dna_distance(&a, &a), 0.0);

        let list = |id| vec![List::new(id, vec!['a', 'b'], 'a').expect("valid gene")];
        assert_eq!(dna_distance(&list(0), &list(1)), 1.0);
        let unique = |id| vec![UniqueGenotype::new(id, 0.5)];
        assert_eq!(dna_distance(&unique(0), &unique(1)), 1.0);
    }

    #[test]
    fn equal_genes_need_the_same_id_and_value() {
        assert_eq!(
            differing_genes(&range(&[0.0, 1.0]), &range(&[-0.0, 1.5])),
            1
        );
        assert_ne!(
            gene_key(&Range::new(0, vec![], 1.0)),
            gene_key(&Range::new(1, vec![], 1.0))
        );
    }
}
