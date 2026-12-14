use crate::configuration::{LimitConfiguration, ProblemSolving};
use crate::error::GaError;
use crate::extension::configuration::ExtensionConfiguration;
use crate::operations::mutation::ValueMutable;
use crate::operations::LocalSearchContext;
use crate::operations::Mutation;
use crate::traits::{ChromosomeT, LinearChromosome};

/// Trait for parent selection operators.
///
/// Implement this trait to define a custom selection strategy. Built-in
/// implementations are provided for the [`Selection`](crate::operations::Selection)
/// enum variants.
///
/// # Examples
///
/// ```rust,no_run
/// use genetic_algorithms::traits::SelectionOperator;
/// use genetic_algorithms::traits::ChromosomeT;
/// use genetic_algorithms::error::GaError;
///
/// struct MySelection;
///
/// impl SelectionOperator for MySelection {
///     fn select<U>(
///         &self,
///         chromosomes: &[U],
///         number_of_couples: usize,
///         number_of_threads: usize,
///         num_parents: usize,
///     ) -> Result<Vec<Vec<usize>>, GaError>
///     where
///         U: ChromosomeT + Sync + Send + 'static + Clone,
///     {
///         // Custom selection logic: return random parent pairs
///         Ok(vec![])
///     }
/// }
/// ```
pub trait SelectionOperator {
    /// Select N-ary parent groups from the population.
    ///
    /// Returns `Ok` with a vector of groups, each containing `num_parents`
    /// population indices representing the selected parents for one crossover
    /// operation. For standard 2-parent crossover pass `num_parents = 2`; for
    /// multi-parent operators (UNDX, SPX, PCX) pass the operator's `num_parents`
    /// value.
    ///
    /// Returns `Err(GaError::SelectionError)` if the selection cannot be
    /// performed for the given configuration (e.g., Lexicase variant called
    /// through the trait without VectorFitness support).
    fn select<U>(
        &self,
        chromosomes: &[U],
        number_of_couples: usize,
        number_of_threads: usize,
        num_parents: usize,
    ) -> Result<Vec<Vec<usize>>, GaError>
    where
        U: ChromosomeT + Sync + Send + 'static + Clone;
}

/// Trait for crossover operators.
///
/// Implement this trait to define a custom crossover strategy. Built-in
/// implementations are provided for all [`Crossover`](crate::operations::Crossover)
/// enum variants. `Sbx` and `BlendAlpha` use runtime downcasting and work
/// automatically when `U` is [`Range<T>`](crate::chromosomes::Range) with
/// `T` being `f64`, `f32`, `i32`, or `i64`.
///
/// # Examples
///
/// ```rust,no_run
/// use genetic_algorithms::traits::CrossoverOperator;
/// use genetic_algorithms::traits::LinearChromosome;
/// use genetic_algorithms::error::GaError;
///
/// struct MyCrossover;
///
/// impl CrossoverOperator for MyCrossover {
///     fn crossover<U: LinearChromosome>(&self, parent_1: &U, parent_2: &U)
///         -> Result<Vec<U>, GaError>
///     {
///         // Clone-crossover: no recombination, both parents survive unchanged
///         Ok(vec![parent_1.clone(), parent_2.clone()])
///     }
/// }
/// ```
pub trait CrossoverOperator {
    /// Perform crossover between two parents.
    ///
    /// Returns a vector of children (typically 2), or an error if the
    /// crossover cannot be performed.
    ///
    /// **Note:** Additional parameters (e.g., `number_of_points` for
    /// multi-point crossover) are expected to be stored in the operator
    /// struct or captured from configuration.
    fn crossover<U: LinearChromosome>(&self, parent_1: &U, parent_2: &U)
        -> Result<Vec<U>, GaError>;
}

/// Trait for mutation operators.
///
/// Implement this trait to define a custom mutation strategy. Built-in
/// implementations are provided for the [`Mutation`]
/// enum variants.
///
/// # Examples
///
/// ```rust,no_run
/// use genetic_algorithms::traits::MutationOperator;
/// use genetic_algorithms::traits::LinearChromosome;
/// use genetic_algorithms::operations::mutation::ValueMutable;
/// use genetic_algorithms::operations::Mutation;
/// use genetic_algorithms::error::GaError;
///
/// struct MyMutation;
///
/// impl MutationOperator for MyMutation {
///     fn mutate<U>(
///         &self,
///         individual: &mut U,
///         mutation: &Mutation,
///     ) -> Result<(), GaError>
///     where
///         U: LinearChromosome + ValueMutable + 'static,
///     {
///         // No-op mutation: individual is returned unchanged
///         Ok(())
///     }
/// }
/// ```
pub trait MutationOperator {
    /// Mutate an individual chromosome in-place.
    ///
    /// # Arguments
    ///
    /// * `individual` - The chromosome to mutate.
    /// * `mutation` - The `Mutation` variant to apply, carrying its own inline parameters.
    ///   Each variant extracts its own parameters (e.g. `Gaussian { sigma }` uses
    ///   `sigma.unwrap_or(0.1)`). Context-dependent variants (`Differential`,
    ///   `NonUniform`, `Insertion`, `Deletion`) are handled by the GA engine before
    ///   this trait is called and return `GaError::MutationError` when invoked directly.
    fn mutate<U>(&self, individual: &mut U, mutation: &Mutation) -> Result<(), GaError>
    where
        U: LinearChromosome + ValueMutable + crate::traits::RealValuedMutation + 'static;
}

/// Trait for survivor selection operators.
///
/// Implement this trait to define a custom survivor selection strategy.
/// Built-in implementations are provided for the
/// [`Survivor`](crate::operations::Survivor) enum variants.
///
/// # Examples
///
/// ```rust,no_run
/// use genetic_algorithms::traits::SurvivorOperator;
/// use genetic_algorithms::traits::LinearChromosome;
/// use genetic_algorithms::configuration::LimitConfiguration;
/// use genetic_algorithms::error::GaError;
///
/// struct MySurvivor;
///
/// impl SurvivorOperator for MySurvivor {
///     fn select_survivors<U: LinearChromosome>(
///         &self,
///         chromosomes: &mut Vec<U>,
///         population_size: usize,
///         limit_configuration: LimitConfiguration,
///     ) -> Result<(), GaError> {
///         // Keep only the first `population_size` individuals (example only)
///         chromosomes.truncate(population_size);
///         Ok(())
///     }
/// }
/// ```
pub trait SurvivorOperator {
    /// Select survivors from the combined parent + offspring population.
    ///
    /// Trims `chromosomes` in-place to at most `population_size` individuals.
    fn select_survivors<U: LinearChromosome>(
        &self,
        chromosomes: &mut Vec<U>,
        population_size: usize,
        limit_configuration: LimitConfiguration,
    ) -> Result<(), GaError>;
}

/// Trait for extension operators (population diversity control).
///
/// Implement this trait to define a custom extension strategy. Built-in
/// implementations are provided for the
/// [`Extension`](crate::operations::Extension) enum variants.
///
/// # Examples
///
/// ```rust,no_run
/// use genetic_algorithms::traits::ExtensionOperator;
/// use genetic_algorithms::traits::LinearChromosome;
/// use genetic_algorithms::configuration::ProblemSolving;
/// use genetic_algorithms::extension::configuration::ExtensionConfiguration;
/// use genetic_algorithms::error::GaError;
///
/// struct MyExtension;
///
/// impl ExtensionOperator for MyExtension {
///     fn apply_extension<U: LinearChromosome>(
///         &self,
///         chromosomes: &mut Vec<U>,
///         population_size: usize,
///         problem_solving: ProblemSolving,
///         config: &ExtensionConfiguration,
///     ) -> Result<(), GaError> {
///         // No-op: diversity rescue is skipped in this custom strategy
///         Ok(())
///     }
/// }
/// ```
pub trait ExtensionOperator {
    /// Apply the extension strategy to the population.
    ///
    /// This is called when population diversity drops below the configured
    /// threshold. Implementations may reduce the population (requiring regrowth)
    /// or modify chromosomes in-place.
    fn apply_extension<U: LinearChromosome>(
        &self,
        chromosomes: &mut Vec<U>,
        population_size: usize,
        problem_solving: ProblemSolving,
        config: &ExtensionConfiguration,
    ) -> Result<(), GaError>;
}

/// Trait for local search refinement operators used in memetic algorithms.
///
/// Implement this trait to define a custom local search strategy. Built-in
/// implementations are provided for the [`LocalSearch`](crate::operations::LocalSearch)
/// enum variants.
///
/// The fitness function is received as a parameter at each call site (D-02),
/// enabling it to be Arc::cloned across parallel refinement tasks (D-03).
///
/// # Examples
///
/// ```rust,no_run
/// use genetic_algorithms::traits::LocalSearchOperator;
/// use genetic_algorithms::traits::LinearChromosome;
/// use genetic_algorithms::error::GaError;
///
/// struct MyLocalSearch;
///
/// impl LocalSearchOperator for MyLocalSearch {
///     fn improve<U>(
///         &self,
///         individual: &mut U,
///         fitness_fn: &dyn Fn(&[U::Gene]) -> f64,
///     ) -> Result<usize, GaError>
///     where
///         U: LinearChromosome + Send + Sync + 'static + Clone,
///     {
///         // Return 0 improvements (no-op example)
///         Ok(0)
///     }
/// }
/// ```
pub trait LocalSearchOperator {
    /// Apply local search refinement to a single individual.
    ///
    /// # Arguments
    /// * `individual` - The chromosome to refine in-place.
    /// * `fitness_fn` - Fitness function for re-evaluation during refinement.
    ///
    /// # Returns
    /// Number of successful improvements made, or an error.
    fn improve<U>(
        &self,
        individual: &mut U,
        fitness_fn: &dyn Fn(&[U::Gene]) -> f64,
    ) -> Result<usize, GaError>
    where
        U: LinearChromosome + Send + Sync + 'static + Clone;
}

/// Object-safe local search operator for memetic algorithms.
///
/// Implement this trait to plug your own refinement step into a memetic run.
/// Unlike [`LocalSearchOperator`], the method is not generic, so the operator
/// can be stored and called as `&dyn ChromosomeLocalSearch<U>` or
/// `Arc<dyn ChromosomeLocalSearch<U>>`. It also works without a `Ga`, which
/// lets you unit-test an operator on its own.
///
/// # Contract
///
/// * `individual` is edited in place. When the operator changes it, it must
///   store the matching fitness with `set_fitness`.
/// * `fitness_fn` evaluates a DNA slice. Use [`LocalSearchContext::is_better`]
///   to compare two values, so the operator follows the problem direction.
/// * `fitness_fn` returns penalised fitness when constraint functions and a
///   penalty strategy are configured, so store its value as it is and never add
///   a penalty yourself. It bypasses the fitness cache, so every call costs a
///   full evaluation: do not call it repeatedly for the same DNA.
///   [`ConstraintHandling::FeasibilityRules`](crate::constraints::ConstraintHandling::FeasibilityRules)
///   is not taken into account: it has no influence on local search.
/// * All randomness must come from `ctx.rng`. That keeps seeded runs
///   reproducible, because every call receives its own stream.
/// * The return value is the number of improvements made. It is informative:
///   the engine does not trust it.
/// * The stored fitness must match the DNA when the operator returns `Ok`.
///   Debug builds check this with one extra evaluation of `fitness_fn` and fail
///   a `debug_assert!`; release builds do not re-evaluate. A non-deterministic
///   fitness function trips the check as soon as the operator changes a gene.
///   An individual whose DNA and fitness the operator leaves exactly as they
///   were is exempt from this check, because some chromosomes compute their own
///   fitness and ignore `fitness_fn`.
/// * A worse or non-finite result is reverted: the offspring keeps the DNA and
///   fitness it had before the call, "worse" follows the configured
///   `ProblemSolving`, and an equal fitness is kept. An operator may accept
///   worse moves internally but should return its best.
/// * The DNA length must stay valid for the configured chromosome length.
/// * Under `run_lexicase` the engine does not recompute per-case scores, so an
///   operator must update them itself, and `fitness_fn` must return the same
///   scalar the chromosome computes.
/// * A panic inside an operator reaches the caller of the run, like a panic in
///   a fitness function.
///
/// # Examples
///
/// A swap operator for permutations, called through a trait object:
///
/// ```rust
/// use genetic_algorithms::chromosomes::UniqueChromosome;
/// use genetic_algorithms::configuration::ProblemSolving;
/// use genetic_algorithms::error::GaError;
/// use genetic_algorithms::genotypes::UniqueGenotype;
/// use genetic_algorithms::operations::LocalSearchContext;
/// use genetic_algorithms::rng;
/// use genetic_algorithms::traits::{ChromosomeLocalSearch, ChromosomeT, LinearChromosome};
/// use rand::Rng;
/// use std::sync::Arc;
///
/// type Perm = UniqueChromosome<i32>;
///
/// struct SwapSearch;
///
/// impl ChromosomeLocalSearch<Perm> for SwapSearch {
///     fn improve(
///         &self,
///         individual: &mut Perm,
///         fitness_fn: &(dyn Fn(&[UniqueGenotype<i32>]) -> f64 + Sync),
///         ctx: &mut LocalSearchContext<'_>,
///     ) -> Result<usize, GaError> {
///         let n = individual.dna().len();
///         let mut best = fitness_fn(individual.dna());
///         let mut improvements = 0;
///         for _ in 0..200 {
///             let a = ctx.rng.random_range(0..n);
///             let b = ctx.rng.random_range(0..n);
///             individual.dna_mut().swap(a, b);
///             let candidate = fitness_fn(individual.dna());
///             if ctx.is_better(candidate, best) {
///                 best = candidate;
///                 improvements += 1;
///             } else {
///                 individual.dna_mut().swap(a, b); // undo
///             }
///         }
///         individual.set_fitness(best);
///         Ok(improvements)
///     }
/// }
///
/// // Number of positions whose value differs from the index; 0 is the identity.
/// let fitness_fn = |dna: &[UniqueGenotype<i32>]| {
///     dna.iter()
///         .enumerate()
///         .filter(|(i, g)| g.value != *i as i32)
///         .count() as f64
/// };
///
/// let values: Vec<i32> = (0..8).rev().collect();
/// let mut individual = Perm {
///     dna: values
///         .iter()
///         .enumerate()
///         .map(|(i, v)| UniqueGenotype::new(i as i32, *v))
///         .collect(),
///     alphabet: Arc::from((0..8).collect::<Vec<i32>>()),
///     ..Default::default()
/// };
/// let start = fitness_fn(individual.dna());
///
/// let operator: &dyn ChromosomeLocalSearch<Perm> = &SwapSearch;
/// let mut rng = rng::make_rng();
/// let mut ctx = LocalSearchContext::new(&mut rng, 0, None, ProblemSolving::Minimization);
/// let improvements = operator.improve(&mut individual, &fitness_fn, &mut ctx).unwrap();
///
/// assert!(improvements > 0);
/// assert!(individual.fitness() < start);
/// assert_eq!(individual.fitness(), fitness_fn(individual.dna()));
/// let mut sorted: Vec<i32> = individual.dna().iter().map(|g| g.value).collect();
/// sorted.sort();
/// assert_eq!(sorted, (0..8).collect::<Vec<i32>>());
/// ```
pub trait ChromosomeLocalSearch<U: LinearChromosome>: Send + Sync {
    /// Refines `individual` in place and returns the number of improvements.
    ///
    /// # Arguments
    /// * `individual` - The chromosome to refine.
    /// * `fitness_fn` - Raw fitness function over a DNA slice.
    /// * `ctx` - RNG stream, generation, deadline and problem direction.
    fn improve(
        &self,
        individual: &mut U,
        fitness_fn: &(dyn Fn(&[U::Gene]) -> f64 + Sync),
        ctx: &mut LocalSearchContext<'_>,
    ) -> Result<usize, GaError>;

    /// Returns `true` when the operator only reorders genes and therefore needs
    /// a permutation encoding.
    ///
    /// The default is `false`: a custom operator is not type-checked. An
    /// operator that returns `true` is rejected by `Ga::build()` on a
    /// chromosome whose `OperatorCompat::is_permutation_encoding()` is `false`
    /// (a check made when the operator is registered with
    /// `with_local_search_operator`). The
    /// built-in permutation operators return `true`.
    fn requires_permutation(&self) -> bool {
        false
    }
}
