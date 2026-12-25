//! Multi-case fitness trait (deprecated since 3.2.0).
//!
//! No engine or operator uses [`MultiCaseFitness`]. The lexicase selections
//! read the per-case scores through
//! [`VectorFitness`](crate::traits::VectorFitness). The trait stays in the
//! public API until the next major release.

use crate::traits::ChromosomeT;

/// Per-case fitness scores held by a chromosome.
///
/// Deprecated since 3.2.0: no engine or operator uses this trait, and
/// implementing it does not enable `Selection::Lexicase` or
/// `Selection::EpsilonLexicase`. Those read the scores through
/// [`VectorFitness`](crate::traits::VectorFitness).
///
/// # Examples
///
/// ```rust,no_run
/// use genetic_algorithms::traits::MultiCaseFitness;
/// use genetic_algorithms::chromosomes::Binary;
///
/// // The Binary chromosome already implements VectorFitness but not MultiCaseFitness.
/// // This example shows how to implement for a custom chromosome:
/// use genetic_algorithms::traits::{ChromosomeT, GeneT};
/// use genetic_algorithms::genotypes::Binary as BinaryGene;
/// use genetic_algorithms::chromosomes::Binary as BinaryChrom;
///
/// // Built-in chromosomes do not implement MultiCaseFitness.
/// // Implement it on a custom type that holds per-case scores:
/// struct MyCaseChromosome { cases: Vec<f64> }
/// ```
#[deprecated(
    since = "3.2.0",
    note = "no engine or operator uses this trait; use `VectorFitness` for the per-case scores of the lexicase selections"
)]
pub trait MultiCaseFitness: ChromosomeT {
    /// Returns the per-case fitness scores set during `calculate_fitness`.
    fn case_fitness(&self) -> &[f64];

    /// Sets the per-case fitness scores. Called inside `calculate_fitness`.
    fn set_case_fitness(&mut self, scores: Vec<f64>);
}
