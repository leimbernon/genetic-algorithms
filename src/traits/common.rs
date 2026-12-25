//! Shared type aliases and helper functions used across GA orchestrators.
//!
//! This module centralizes the common `InitializationFn` and `FitnessFn` type
//! aliases as well as the `initialize_chromosomes` helper that all three
//! orchestrators (`Ga`, `IslandGa`, `Nsga2Ga`) use during population setup.

use crate::traits::{GeneT, LinearChromosome};
#[cfg(all(not(target_arch = "wasm32"), feature = "parallel"))]
use rayon::prelude::*;
use std::borrow::Cow;
use std::sync::Arc;

/// Type alias for the initialization function signature.
///
/// The function receives:
/// - `genes_per_chromosome`: number of genes each chromosome should contain.
/// - `alleles`: optional slice of allele templates.
///
/// Returns a `Vec<G>` representing the DNA for one chromosome.
pub type InitializationFn<G> = dyn Fn(usize, Option<&[G]>) -> Vec<G> + Send + Sync;

/// Type alias for the fitness function signature.
///
/// Receives a chromosome's DNA slice and returns a scalar fitness value.
pub type FitnessFn<G> = dyn Fn(&[G]) -> f64 + Send + Sync;

/// Creates a blank individual: `U::new()` without a template, or a clone of the
/// template with its fitness, age and DNA cleared.
///
/// `LinearChromosome::reset` sets the fitness to NaN, the age to 0 and the DNA to
/// empty, so the clone keeps only what the type stores beside them (for
/// `MultiUniqueChromosome`, its groups). A new individual therefore never wins a
/// run on the fitness it copied from the template.
pub(crate) fn blank_chromosome<U: LinearChromosome>(template: Option<&U>) -> U {
    match template {
        None => U::new(),
        Some(template) => {
            let mut chromosome = template.clone();
            chromosome.reset();
            chromosome
        }
    }
}

/// Creates a single chromosome by invoking the initialization function and
/// optionally attaching a fitness function.
///
/// This is the core building block used by both [`initialize_chromosomes`] and
/// [`initialize_chromosomes_par`]. With a `template` the individual starts as a
/// blank clone of it (see [`blank_chromosome`]); without one it starts from `U::new()`.
fn build_one_chromosome<U>(
    genes_per_chromosome: usize,
    alleles: Option<&[U::Gene]>,
    init_fn: &InitializationFn<U::Gene>,
    fitness_fn: Option<&Arc<FitnessFn<U::Gene>>>,
    age: usize,
    evaluate: bool,
    template: Option<&U>,
) -> U
where
    U: LinearChromosome,
    U::Gene: GeneT,
{
    let dna = init_fn(genes_per_chromosome, alleles);
    let mut chromosome = blank_chromosome(template);
    chromosome.set_dna(Cow::Owned(dna));

    if let Some(ff) = fitness_fn {
        let ff_clone = Arc::clone(ff);
        chromosome.set_fitness_fn(move |genes| ff_clone(genes));
    }
    if evaluate {
        chromosome.calculate_fitness();
    }

    chromosome.set_age(age);
    chromosome
}

/// Creates a batch of chromosomes sequentially.
///
/// This helper encapsulates the boilerplate shared by `IslandGa::initialize`
/// and `Nsga2Ga::initialize_population`:
///
/// 1. Call `init_fn` to generate DNA.
/// 2. Create a new chromosome and set its DNA via `Cow::Owned`.
/// 3. If a `fitness_fn` is provided, attach a clone and compute fitness.
/// 4. Set the chromosome's age.
///
/// # Arguments
///
/// * `count` - Number of chromosomes to create.
/// * `genes_per_chromosome` - Passed to `init_fn`.
/// * `alleles` - Passed to `init_fn`.
/// * `init_fn` - The initialization function that generates DNA.
/// * `fitness_fn` - Optional fitness function. When `Some`, each chromosome gets a clone and its fitness is calculated.
/// * `age` - The age to assign to each chromosome.
///
/// # Returns
///
/// A `Vec<U>` of fully initialized chromosomes.
///
/// # Examples
///
/// ```rust,no_run
/// use genetic_algorithms::traits::common::initialize_chromosomes;
/// use genetic_algorithms::chromosomes::Binary;
/// use genetic_algorithms::initializers::binary_random_initialization;
/// use std::sync::Arc;
///
/// let init_fn: Arc<dyn Fn(usize, Option<&[_]>) -> Vec<_> + Send + Sync> =
///     Arc::new(|n, _| binary_random_initialization(n, None));
/// let chromosomes: Vec<Binary> = initialize_chromosomes(10, 5, None, &init_fn, None, 0);
/// assert_eq!(chromosomes.len(), 10);
/// ```
pub fn initialize_chromosomes<U>(
    count: usize,
    genes_per_chromosome: usize,
    alleles: Option<&[U::Gene]>,
    init_fn: &Arc<InitializationFn<U::Gene>>,
    fitness_fn: Option<&Arc<FitnessFn<U::Gene>>>,
    age: usize,
) -> Vec<U>
where
    U: LinearChromosome,
    U::Gene: GeneT,
{
    (0..count)
        .map(|_| {
            build_one_chromosome(
                genes_per_chromosome,
                alleles,
                init_fn.as_ref(),
                fitness_fn,
                age,
                fitness_fn.is_some(),
                None,
            )
        })
        .collect()
}

/// Creates a batch of chromosomes in parallel using rayon.
///
/// Same semantics as [`initialize_chromosomes`] but distributes work across
/// the rayon thread pool, and computes the fitness also without a `fitness_fn`.
///
/// # Examples
///
/// ```rust,no_run
/// use genetic_algorithms::traits::common::initialize_chromosomes_par;
/// use genetic_algorithms::chromosomes::Binary;
/// use genetic_algorithms::initializers::binary_random_initialization;
/// use std::sync::Arc;
///
/// let init_fn: Arc<dyn Fn(usize, Option<&[_]>) -> Vec<_> + Send + Sync> =
///     Arc::new(|n, _| binary_random_initialization(n, None));
/// let chromosomes: Vec<Binary> = initialize_chromosomes_par(10, 5, None, &init_fn, None, 0);
/// assert_eq!(chromosomes.len(), 10);
/// ```
pub fn initialize_chromosomes_par<U>(
    count: usize,
    genes_per_chromosome: usize,
    alleles: Option<&[U::Gene]>,
    init_fn: &Arc<InitializationFn<U::Gene>>,
    fitness_fn: Option<&Arc<FitnessFn<U::Gene>>>,
    age: usize,
) -> Vec<U>
where
    U: LinearChromosome,
    U::Gene: GeneT,
{
    initialize_chromosomes_par_with_template(
        count,
        genes_per_chromosome,
        alleles,
        init_fn,
        fitness_fn,
        age,
        None,
    )
}

/// Same as [`initialize_chromosomes_par`], but every individual starts as a blank
/// clone of `template` when there is one (see [`blank_chromosome`]).
///
/// Only `Ga` calls it; the public function above keeps its signature.
pub(crate) fn initialize_chromosomes_par_with_template<U>(
    count: usize,
    genes_per_chromosome: usize,
    alleles: Option<&[U::Gene]>,
    init_fn: &Arc<InitializationFn<U::Gene>>,
    fitness_fn: Option<&Arc<FitnessFn<U::Gene>>>,
    age: usize,
    template: Option<&U>,
) -> Vec<U>
where
    U: LinearChromosome,
    U::Gene: GeneT,
{
    // One stream per individual, keyed by its position, so the result does not depend on
    // which thread builds which individual. On the legacy path (no engine stream) this is a no-op.
    let (items, _fork) = crate::rng::fork();
    #[cfg(all(not(target_arch = "wasm32"), feature = "parallel"))]
    let result = (0..count)
        .into_par_iter()
        .map(|index| {
            let _item = items.enter(index);
            build_one_chromosome(
                genes_per_chromosome,
                alleles,
                init_fn.as_ref(),
                fitness_fn,
                age,
                true, // a chromosome type may know its own fitness
                template,
            )
        })
        .collect();
    #[cfg(any(target_arch = "wasm32", not(feature = "parallel")))]
    let result = (0..count)
        .into_iter()
        .map(|index| {
            let _item = items.enter(index);
            build_one_chromosome(
                genes_per_chromosome,
                alleles,
                init_fn.as_ref(),
                fitness_fn,
                age,
                true, // a chromosome type may know its own fitness
                template,
            )
        })
        .collect();
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chromosomes::{Binary, MultiUniqueChromosome};
    use crate::genotypes::UniqueGenotype;
    use crate::traits::ChromosomeT;

    #[test]
    fn blank_chromosome_never_inherits_fitness_age_or_dna() {
        let mut template = MultiUniqueChromosome::<i32>::new(vec![vec![0, 1, 2], vec![10, 11]]);
        template.set_dna(Cow::Owned(vec![
            UniqueGenotype::new(0, 0),
            UniqueGenotype::new(1, 1),
            UniqueGenotype::new(2, 2),
            UniqueGenotype::new(0, 10),
            UniqueGenotype::new(1, 11),
        ]));
        template.set_fitness(99.0);
        template.set_age(5);

        let blank = blank_chromosome(Some(&template));
        assert!(blank.fitness().is_nan());
        assert_eq!(blank.age(), 0);
        assert!(blank.dna().is_empty());
        assert_eq!(blank.group_ranges(), template.group_ranges());

        // The template itself is not touched.
        assert_eq!(template.fitness(), 99.0);
        assert_eq!(template.age(), 5);
        assert_eq!(template.dna().len(), 5);
    }

    #[test]
    fn blank_chromosome_without_template_equals_new() {
        let blank: Binary = blank_chromosome(None);
        let fresh = Binary::new();
        assert_eq!(blank.dna(), fresh.dna());
        assert_eq!(blank.age(), fresh.age());
        assert_eq!(blank.fitness().is_nan(), fresh.fitness().is_nan());
    }
}
