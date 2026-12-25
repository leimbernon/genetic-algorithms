//! Group-aware chromosome trait (deprecated since 3.2.0).
//!
//! The [`GroupAware`] trait exposes a `group_ranges()` method that returns
//! `(start, end)` index pairs for each independent permutation group in a
//! chromosome's DNA.
//!
//! # Deprecated
//!
//! Nothing in the crate uses this trait. The multi-group crossovers
//! ([`multi_group_pmx`] and [`multi_group_ox`]) and the group-aware `Swap` and
//! `Inversion` mutations call
//! [`LinearChromosome::group_ranges()`](crate::traits::LinearChromosome::group_ranges),
//! so a chromosome needs no implementation of `GroupAware`. The trait stays in
//! the public API until the next major release.
//!
//! [`multi_group_pmx`]: crate::operations::crossover::multi_group_pmx
//! [`multi_group_ox`]: crate::operations::crossover::multi_group_ox

/// A chromosome that exposes its group boundaries.
///
/// Deprecated since 3.2.0: no engine or operator uses this trait. Use
/// [`LinearChromosome::group_ranges()`](crate::traits::LinearChromosome::group_ranges).
///
/// Implement this trait on any chromosome type where the DNA is the concatenation
/// of independent permutations over disjoint groups. `group_ranges()` returns
/// the `(start, end)` index pairs (inclusive, 0-based) for each group.
///
/// For a chromosome with groups of sizes `[3, 3, 2]`:
///
/// ```text
/// group_ranges() → [(0, 2), (3, 5), (6, 7)]
/// ```
///
/// # Examples
///
/// ```rust,no_run
/// use genetic_algorithms::traits::GroupAware;
/// use genetic_algorithms::chromosomes::MultiUniqueChromosome;
///
/// let c = MultiUniqueChromosome::<i32>::new(vec![vec![0, 1, 2], vec![10, 20, 30]]);
/// let ranges = c.group_ranges();
/// assert_eq!(ranges, vec![(0, 2), (3, 5)]);
/// ```
#[deprecated(
    since = "3.2.0",
    note = "no engine or operator uses this trait; use `LinearChromosome::group_ranges()` instead"
)]
pub trait GroupAware {
    /// Returns `(start, end)` index pairs (inclusive) for each permutation group.
    ///
    /// - `start` is the index of the first gene in the group.
    /// - `end` is the index of the last gene in the group.
    /// - Empty groups are skipped.
    ///
    /// Returns an empty `Vec` if the chromosome has no groups.
    fn group_ranges(&self) -> Vec<(usize, usize)>;
}
