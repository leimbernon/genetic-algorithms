//! Local search refinement operators for memetic algorithms.
//!
//! This module provides the [`LocalSearch`] enum with operator implementations,
//! [`HillClimbingConfig`] for configuration, and supporting types for
//! application strategy and mode selection.
//!
//! For permutation chromosomes (`UniqueChromosome`) it also provides
//! [`PermutationHillClimbing`] with the reorder-only [`PermutationMove`]
//! neighbourhoods ([`PermutationNeighbourhood`]), and [`SimulatedAnnealing`]
//! with calibrated geometric cooling.

pub mod adapter;
pub mod context;
pub mod neighbourhood;
pub mod permutation_hill_climbing;
pub mod simulated_annealing;

pub use adapter::LegacyLocalSearch;
pub use context::LocalSearchContext;
pub use neighbourhood::{PermutationMove, PermutationNeighbourhood};
pub use permutation_hill_climbing::{
    HillClimbingAcceptance, PermutationHillClimbing, PermutationHillClimbingConfig,
};
pub use simulated_annealing::{SimulatedAnnealing, SimulatedAnnealingConfig};

use crate::error::GaError;
use crate::traits::{LinearChromosome, LocalSearchOperator};
use rand::Rng;
use std::borrow::Cow;

/// Local search refinement strategies.
///
/// Determines which local search operator is applied to individuals during
/// the memetic algorithm loop. The enum implements
/// [`LocalSearchOperator`], so it can be passed directly to the GA
/// configuration.
///
/// # Examples
///
/// ```rust
/// use genetic_algorithms::operations::local_search::LocalSearch;
///
/// let op = LocalSearch::HillClimbing;
/// assert_eq!(op, LocalSearch::HillClimbing);
/// ```
#[derive(Copy, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum LocalSearch {
    /// Random hill-climbing: perturb one random gene per iteration, accept
    /// on improvement.
    ///
    /// Inside `Ga`, this variant uses a context-aware implementation that
    /// supports `Range<f64>` and `Range<f32>` chromosomes, follows the
    /// problem direction (`Minimization`/`Maximization`), honours
    /// `LocalSearchConfiguration.hill_climbing`, and draws from a
    /// deterministic per-call RNG stream.
    ///
    /// When called directly via the `LocalSearchOperator` trait (legacy path),
    /// it only supports `Range<f64>`, always minimises, uses the global RNG
    /// counter, and ignores configuration.
    HillClimbing,
    /// First-improvement (or best-of-sample) hill climbing over reorder-only
    /// moves (swap, 2-opt, or-opt) for permutation chromosomes.
    ///
    /// Works on `UniqueChromosome` only: `Ga::build()` rejects it on any
    /// other encoding with `GaError::ConfigurationError`. It runs inside `Ga`
    /// (or through `ChromosomeLocalSearch::improve` with a `LocalSearchContext`);
    /// the legacy [`LocalSearchOperator::improve`] path returns
    /// [`GaError::LocalSearchError`]. A move-delta hook needs the struct form,
    /// registered through `with_local_search_operator`.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use genetic_algorithms::chromosomes::{Range, UniqueChromosome};
    /// use genetic_algorithms::configuration::ProblemSolving;
    /// use genetic_algorithms::error::GaError;
    /// use genetic_algorithms::ga::Ga;
    /// use genetic_algorithms::genotypes::{Range as RangeGene, UniqueGenotype};
    /// use genetic_algorithms::initializers::unique_random_initialization;
    /// use genetic_algorithms::operations::local_search::{
    ///     LocalSearch, PermutationHillClimbingConfig,
    /// };
    /// use genetic_algorithms::operations::{Crossover, Mutation, Selection, Survivor};
    /// use genetic_algorithms::traits::{
    ///     ConfigurationT, CrossoverConfig, MutationConfig, SelectionConfig, StoppingConfig,
    /// };
    ///
    /// // Circle tour of 8 cities: the cost is the circular distance between neighbours.
    /// fn tour_cost(dna: &[UniqueGenotype<i32>]) -> f64 {
    ///     let n = dna.len();
    ///     (0..n)
    ///         .map(|i| {
    ///             let d = (dna[i].value - dna[(i + 1) % n].value).abs() as f64;
    ///             d.min(n as f64 - d)
    ///         })
    ///         .sum()
    /// }
    ///
    /// let alphabet: Vec<i32> = (0..8).collect();
    /// let mut ga = Ga::<UniqueChromosome<i32>>::new()
    ///     .with_population_size(20)
    ///     .with_max_generations(3)
    ///     .with_problem_solving(ProblemSolving::Minimization)
    ///     .with_selection_method(Selection::Tournament)
    ///     .with_crossover_method(Crossover::Order)
    ///     .with_mutation_method(Mutation::Swap)
    ///     .with_survivor_method(Survivor::Fitness)
    ///     .with_initialization_fn(move |_n, _| unique_random_initialization(&alphabet))
    ///     .with_fitness_fn(tour_cost)
    ///     .with_local_search(LocalSearch::PermutationHillClimbing(
    ///         PermutationHillClimbingConfig::default(),
    ///     ))
    ///     .build()
    ///     .expect("permutation local search builds on UniqueChromosome");
    /// assert!(ga.run().is_ok());
    ///
    /// // The same variant on a non-permutation chromosome is rejected at build().
    /// let bad = Ga::<Range<f64>>::new()
    ///     .with_population_size(10)
    ///     .with_max_generations(2)
    ///     .with_alleles(vec![RangeGene::new(0, vec![(-1.0_f64, 1.0_f64)], 0.0)])
    ///     .with_fitness_fn(|dna: &[RangeGene<f64>]| dna.iter().map(|g| g.value * g.value).sum())
    ///     .with_local_search(LocalSearch::PermutationHillClimbing(
    ///         PermutationHillClimbingConfig::default(),
    ///     ))
    ///     .build();
    /// assert!(matches!(bad, Err(GaError::ConfigurationError(_))));
    /// ```
    PermutationHillClimbing(PermutationHillClimbingConfig),
    /// Simulated annealing with calibrated geometric cooling over reorder-only
    /// moves, for permutation chromosomes.
    ///
    /// Works on `UniqueChromosome` only: `Ga::build()` rejects it on any
    /// other encoding with `GaError::ConfigurationError`. Like
    /// [`LocalSearch::PermutationHillClimbing`], it runs inside `Ga` or through
    /// `ChromosomeLocalSearch::improve`, and returns
    /// [`GaError::LocalSearchError`] through the legacy trait.
    SimulatedAnnealing(SimulatedAnnealingConfig),
}

/// The legacy generic path only supports [`LocalSearch::HillClimbing`]. The
/// permutation variants need a `LocalSearchContext` (deterministic RNG stream,
/// direction, deadline), so they run inside `Ga` or through
/// `ChromosomeLocalSearch::improve`, and return [`GaError::LocalSearchError`]
/// here.
impl LocalSearchOperator for LocalSearch {
    fn improve<U>(
        &self,
        individual: &mut U,
        fitness_fn: &dyn Fn(&[U::Gene]) -> f64,
    ) -> Result<usize, GaError>
    where
        U: LinearChromosome + Send + Sync + 'static + Clone,
    {
        match self {
            LocalSearch::HillClimbing => {
                HillClimbingConfig::default().improve(individual, fitness_fn)
            }
            LocalSearch::PermutationHillClimbing(_) => Err(GaError::LocalSearchError(
                "LocalSearch::PermutationHillClimbing runs only inside Ga or through ChromosomeLocalSearch::improve with a LocalSearchContext".to_string(),
            )),
            LocalSearch::SimulatedAnnealing(_) => Err(GaError::LocalSearchError(
                "LocalSearch::SimulatedAnnealing runs only inside Ga or through ChromosomeLocalSearch::improve with a LocalSearchContext".to_string(),
            )),
        }
    }
}

/// Configuration for the HillClimbing local search operator.
///
/// # Defaults
///
/// | Parameter       | Default |
/// |-----------------|---------|
/// | `step_size`     | `0.1`   |
/// | `max_iterations`| `20`    |
///
/// # Examples
///
/// ```rust
/// use genetic_algorithms::operations::local_search::HillClimbingConfig;
///
/// let config = HillClimbingConfig { step_size: 0.05, max_iterations: 50 };
/// assert_eq!(config.step_size, 0.05);
/// assert_eq!(config.max_iterations, 50);
/// ```
#[derive(Copy, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct HillClimbingConfig {
    /// Magnitude of random perturbation applied to a gene each iteration.
    pub step_size: f64,
    /// Maximum number of perturbation-accept cycles.
    pub max_iterations: usize,
}

impl Default for HillClimbingConfig {
    fn default() -> Self {
        Self {
            step_size: 0.1,
            max_iterations: 20,
        }
    }
}

/// Strategy for selecting which individuals receive local search refinement.
///
/// Controls the application frequency of the local search operator within
/// the memetic algorithm loop.
///
/// # Examples
///
/// ```rust
/// use genetic_algorithms::operations::local_search::LocalSearchApplicationStrategy;
///
/// let strategy = LocalSearchApplicationStrategy::BestN { n: 5 };
/// assert_eq!(strategy, LocalSearchApplicationStrategy::BestN { n: 5 });
/// let default = LocalSearchApplicationStrategy::default();
/// assert_eq!(default, LocalSearchApplicationStrategy::AllOffspring);
/// ```
#[derive(Copy, Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum LocalSearchApplicationStrategy {
    /// Apply local search to every offspring before survivor selection.
    #[default]
    AllOffspring,
    /// Apply local search only to the `n` best individuals.
    BestN {
        /// Number of top individuals to refine.
        n: usize,
    },
    /// Apply local search to each individual with the given probability.
    Probabilistic {
        /// Probability (0.0–1.0) that an individual receives refinement.
        probability: f64,
    },
    /// Apply local search every N generations to the whole population.
    EveryNGenerations {
        /// Generation interval between refinement rounds.
        interval: usize,
    },
}

/// Strategy for how local search improvements affect the genome.
///
/// - **Lamarckian**: improved genotypes replace the original genes (genetic
///   information acquired during the individual's lifetime is inherited).
/// - **Baldwinian**: only the fitness is updated; the original genotype is
///   retained (acquired improvements affect selection but are not inherited).
///   With a constraint penalty the stored fitness is the penalised fitness of the
///   refined genes. The exception is
///   [`PenaltyStrategy::Adaptive`](crate::constraints::PenaltyStrategy::Adaptive)
///   without the feasibility rules: there it is the refined raw objective plus
///   the penalty of the individual's own genes.
///
/// # Examples
///
/// ```rust
/// use genetic_algorithms::operations::local_search::LocalSearchMode;
///
/// let mode = LocalSearchMode::Baldwinian;
/// assert_eq!(mode, LocalSearchMode::Baldwinian);
/// let default = LocalSearchMode::default();
/// assert_eq!(default, LocalSearchMode::Lamarckian);
/// ```
#[derive(Copy, Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum LocalSearchMode {
    /// Replace the chromosome's genes with the locally improved version.
    /// Genetic changes are inherited by offspring.
    #[default]
    Lamarckian,
    /// Keep the original chromosome genes but update the fitness value.
    /// Learning does not affect the genetic code.
    Baldwinian,
}

/// Create a [`LocalSearch`] operator instance (standard dispatch).
///
/// Returns the [`LocalSearch`] enum, which itself implements
/// [`LocalSearchOperator`] so it can be used wherever a boxed or generic
/// operator is expected.
///
/// # Examples
///
/// ```rust
/// use genetic_algorithms::operations::local_search::{factory, LocalSearch};
///
/// let op = factory(LocalSearch::HillClimbing);
/// assert_eq!(op, LocalSearch::HillClimbing);
/// ```
pub fn factory(op: LocalSearch) -> LocalSearch {
    op
}

/// Create a [`LocalSearch`] operator instance with a custom configuration.
///
/// Returns a [`HillClimbingConfig`] (which implements
/// [`LocalSearchOperator`]) when the variant is `HillClimbing`. The
/// permutation variants carry their own config, so the `HillClimbingConfig` is
/// returned unchanged and applies to `HillClimbing` only.
///
/// # Examples
///
/// ```rust
/// use genetic_algorithms::operations::local_search::{factory_with_config, HillClimbingConfig, LocalSearch};
///
/// let config = HillClimbingConfig { step_size: 0.02, max_iterations: 100 };
/// let result = factory_with_config(LocalSearch::HillClimbing, config);
/// assert_eq!(result.step_size, 0.02);
/// assert_eq!(result.max_iterations, 100);
/// ```
pub fn factory_with_config(op: LocalSearch, config: HillClimbingConfig) -> HillClimbingConfig {
    match op {
        LocalSearch::HillClimbing => config,
        LocalSearch::PermutationHillClimbing(_) | LocalSearch::SimulatedAnnealing(_) => config,
    }
}

/// Apply random hill-climbing refinement to a single individual (legacy path).
///
/// This implementation is the **legacy** `LocalSearchOperator` trait impl.
/// It **always minimises**, uses the global RNG counter (`make_rng()`),
/// ignores `LocalSearchConfiguration.hill_climbing`, and only supports
/// `Range<f64>` chromosomes.
///
/// Inside `Ga`, the `LocalSearch::HillClimbing` enum variant uses the
/// context-aware [`crate::traits::ChromosomeLocalSearch`] implementation (in
/// `adapter.rs`), which supports `Range<f64>` and `Range<f32>`, follows the
/// problem direction, honours configuration, and draws from a deterministic
/// per-call RNG stream. This legacy impl is preserved byte-for-byte so
/// direct callers get identical behaviour.
///
/// Each iteration:
/// 1. Pick a random gene dimension `j`.
/// 2. Perturb `gene[j].value` by `delta ~ Uniform(-step, step)`.
/// 3. Evaluate the new fitness. Accept the perturbation if it improves;
///    revert otherwise.
///
/// # Type Requirements
///
/// Requires `U` to be `RangeChromosome<f64>` (checked at runtime via
/// `Any` downcast). Returns [`GaError::LocalSearchError`] for unsupported
/// types.
impl LocalSearchOperator for HillClimbingConfig {
    fn improve<U>(
        &self,
        individual: &mut U,
        fitness_fn: &dyn Fn(&[U::Gene]) -> f64,
    ) -> Result<usize, GaError>
    where
        U: LinearChromosome + Send + Sync + 'static + Clone,
    {
        // 1. Runtime type check — require RangeChromosome<f64>
        let any_ref: &dyn std::any::Any = individual;
        if !any_ref.is::<crate::chromosomes::Range<f64>>() {
            return Err(GaError::LocalSearchError(
                "HillClimbing local search requires RangeChromosome<f64>".to_string(),
            ));
        }

        let step = self.step_size;
        let mut rng = crate::rng::make_rng();
        let mut improvements = 0usize;

        for _ in 0..self.max_iterations {
            let dim = individual.dna().len();
            if dim == 0 {
                break;
            }
            let j = rng.random_range(0..dim);
            let delta: f64 = (rng.random::<f64>() * 2.0 - 1.0) * step;

            let original_dna = individual.dna().to_vec();

            // 2. Clone DNA vec, modify gene[j] via pointer cast
            let mut new_dna = individual.dna().to_vec();
            // SAFETY: Type verified above as RangeChromosome<f64>, so each
            // gene is RangeGene<f64> with value, ranges fields. Bounds
            // are enforced by the `dim` check and the `j` range.
            unsafe {
                use crate::genotypes::Range as RangeGene;
                let ptr = new_dna.as_mut_ptr() as *mut RangeGene<f64>;
                let gene = &mut *ptr.add(j);
                let new_val = gene.value + delta;
                if !gene.ranges.is_empty() {
                    gene.value = new_val.clamp(gene.ranges[0].0, gene.ranges[0].1);
                } else {
                    gene.value = new_val;
                }
            }
            individual.set_dna(Cow::Owned(new_dna));

            // 3. Evaluate and accept / revert
            let current_fitness = individual.fitness();
            let new_fitness = fitness_fn(individual.dna());
            if new_fitness < current_fitness {
                individual.set_fitness(new_fitness);
                improvements += 1;
            } else {
                individual.set_dna(Cow::Owned(original_dna));
            }
        }

        Ok(improvements)
    }
}
