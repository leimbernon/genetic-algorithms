//! DE-style differential mutation operator for range-encoded chromosomes.
//!
//! Implements the classical DE/rand/1 mutation scheme:
//! `mutant[i] = x_r1[i] + F * (x_r2[i] - x_r3[i])`, where `x_r1`, `x_r2`,
//! and `x_r3` are three distinct randomly chosen population members (also
//! distinct from the target individual). The result is clamped to each gene's
//! declared range.
//!
//! The engines apply it with their own population. Calling it via
//! `MutationOperator::mutate` or `factory`, which do not have one, returns
//! `GaError::MutationError`; call the free function instead.

use crate::error::GaError;
use crate::genotypes::Range as RangeGene;
use crate::operations::mutation::gaussian::GaussianConvertible;
use crate::operations::narrowing::narrow_keep_finite;
use crate::traits::LinearChromosome;
use rand::Rng;
use std::any::{Any, TypeId};
use std::borrow::Cow;

/// DE-style differential mutation: `mutant[i] = x_r1[i] + F * (x_r2[i] - x_r3[i])`,
/// clamped to each gene's range. Requires `Range<T>` genes and a population
/// of at least 4 individuals (target + 3 distinct donors).
///
/// # Arguments
///
/// * `individual` - The target chromosome whose DNA will be replaced with the
///   DE/rand/1 mutant vector `x_r1 + F * (x_r2 - x_r3)`. The target's own
///   gene values are not used as the base (this is the "rand" variant, not "current-to-rand").
/// * `chromosomes` - The full population slice (including `individual` at `target_idx`).
/// * `target_idx` - Index of `individual` within `chromosomes`.
/// * `f` - The differential weight (scale factor). Typical range: 0.4–1.0.
///
/// # Examples
///
/// ```rust,no_run
/// use genetic_algorithms::operations::mutation::differential::differential_mutation;
/// use genetic_algorithms::chromosomes::Range;
/// let mut individual: Range<f64> = Range::new();
/// let population: Vec<Range<f64>> = vec![Range::new(); 5];
/// let _ = differential_mutation(&mut individual, &population, 0, 0.8);
/// ```
///
/// # Errors
///
/// - `GaError::MutationError` if `chromosomes.len() < 4` (D-03)
/// - `GaError::MutationError` if the genes of `individual` are not `Range<T>` (D-02)
pub fn differential_mutation<U>(
    individual: &mut U,
    chromosomes: &[U],
    target_idx: usize,
    f: f64,
) -> Result<(), GaError>
where
    U: LinearChromosome + 'static,
{
    differential_from(
        individual,
        chromosomes.len(),
        &|i| &chromosomes[i],
        target_idx,
        f,
    )
}

/// [`differential_mutation`] over a population reached through `individual_at`, for engines
/// that do not hold their chromosomes in one slice.
pub(crate) fn differential_from<'a, U>(
    individual: &mut U,
    pop_len: usize,
    individual_at: &dyn Fn(usize) -> &'a U,
    target_idx: usize,
    f: f64,
) -> Result<(), GaError>
where
    U: LinearChromosome + 'static,
{
    if pop_len < 4 {
        return Err(GaError::MutationError(
            "Differential mutation requires at least 4 chromosomes in the population \
             (target + 3 distinct donors)"
                .to_string(),
        ));
    }

    if target_idx >= pop_len {
        return Err(GaError::MutationError(format!(
            "Differential mutation: target_idx {} is out of bounds (population size {})",
            target_idx, pop_len
        )));
    }

    crate::log_debug!(target: "mutation_events", "Starting differential mutation f={}", f);

    macro_rules! try_type {
        ($t:ty) => {
            if TypeId::of::<U::Gene>() == TypeId::of::<RangeGene<$t>>() {
                let mut rng = crate::rng::make_rng();
                let mut r1 = rng.random_range(0..pop_len);
                while r1 == target_idx {
                    r1 = rng.random_range(0..pop_len);
                }
                let mut r2 = rng.random_range(0..pop_len);
                while r2 == target_idx || r2 == r1 {
                    r2 = rng.random_range(0..pop_len);
                }
                let mut r3 = rng.random_range(0..pop_len);
                while r3 == target_idx || r3 == r1 || r3 == r2 {
                    r3 = rng.random_range(0..pop_len);
                }

                let value = |gene: &U::Gene| {
                    (gene as &dyn Any)
                        .downcast_ref::<RangeGene<$t>>()
                        .map(|gene| <$t as GaussianConvertible>::to_f64(gene.value))
                };
                let mut new_dna = individual.dna().to_vec();
                // `zip` stops at the shortest DNA: with a variable length, the genes past the
                // end of a donor stay as they are.
                let donors = individual_at(r1)
                    .dna()
                    .iter()
                    .zip(individual_at(r2).dna())
                    .zip(individual_at(r3).dna());
                for (gene, ((x1, x2), x3)) in new_dna.iter_mut().zip(donors) {
                    let (Some(gene), Some(a), Some(b), Some(c)) = (
                        (gene as &mut dyn Any).downcast_mut::<RangeGene<$t>>(),
                        value(x1),
                        value(x2),
                        value(x3),
                    ) else {
                        continue;
                    };
                    // Clamp to gene's first declared range
                    let Some(&(lo, hi)) = gene.ranges.first() else {
                        continue;
                    };
                    let lo_f = <$t as GaussianConvertible>::to_f64(lo);
                    let hi_f = <$t as GaussianConvertible>::to_f64(hi);
                    let clamped = (a + f * (b - c)).clamp(lo_f, hi_f);
                    gene.value = narrow_keep_finite(
                        clamped,
                        gene.value,
                        <$t as GaussianConvertible>::from_f64,
                    );
                }
                individual.set_dna(Cow::Owned(new_dna));
                crate::log_debug!(target: "mutation_events", "Finished differential mutation");
                return Ok(());
            }
        };
    }

    try_type!(f64);
    try_type!(f32);
    try_type!(i32);
    try_type!(i64);

    Err(GaError::MutationError(
        "Differential mutation requires Range<T> genes, as in a Range<T> chromosome \
         (T = f64, f32, i32, or i64)"
            .to_string(),
    ))
}
