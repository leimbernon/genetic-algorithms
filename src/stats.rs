//! Stats — per-generation statistics for tracking GA convergence.
//!
//! The [`GenerationStats`] struct captures fitness metrics (best, worst,
//! average, standard deviation) at the end of each generation. These
//! statistics are used internally for convergence-based stopping criteria and
//! are also passed to user callbacks during `run_with_callback`.
//!
//! The [`LocalSearchStats`] struct captures memetic local search metrics
//! (applied, improved, improvements, best_delta, evaluations, elapsed) when
//! local search is configured.
//!
//! # Key items
//!
//! | Item | Description |
//! |------|-------------|
//! | [`GenerationStats`] | Per-generation snapshot of fitness metrics and diversity |
//! | [`GenerationStats::best_fitness`] | Best fitness value in the generation |
//! | [`GenerationStats::avg_fitness`] | Average fitness value population-wide |
//! | [`LocalSearchStats`] | Per-generation local search metrics |
//! | [`LocalSearchStats::applied`] | Number of candidates that received local search |
//! | [`LocalSearchStats::improved`] | Number of candidates whose fitness improved |
//! | [`LocalSearchStats::improvements`] | Total individual improvements across candidates |
//! | [`LocalSearchStats::best_delta`] | Best fitness delta (positive = improvement) |
//! | [`LocalSearchStats::evaluations`] | Fitness evaluations consumed by local search |
//! | [`LocalSearchStats::delta_evaluations`] | Delta-evaluation hook calls (not counted in `evaluations`) |
//! | [`LocalSearchStats::elapsed`] | Wall-clock time spent in local search (ms) |
//!
//! # When to use
//! Accessible from observer hooks and callbacks during the GA run. Use
//! [`GenerationStats`] to monitor convergence or to implement custom
//! stopping criteria. Use [`LocalSearchStats`] via
//! `GenerationStats.local_search` to monitor memetic algorithm behavior.

use crate::configuration::{Goal, ProblemSolving};

/// Statistics collected during a single generation's local search step.
///
/// Present as `GenerationStats.local_search: Option<LocalSearchStats>`.
/// `None` when local search is disabled; `Some(zeroed)` when configured but
/// skipped for this generation (e.g., `EveryNGenerations` off-cycle).
///
/// # Examples
///
/// ```rust
/// use genetic_algorithms::stats::LocalSearchStats;
///
/// let stats = LocalSearchStats {
///     applied: 10,
///     improved: 3,
///     improvements: 7,
///     best_delta: 0.42,
///     evaluations: 250,
///     delta_evaluations: 0,
///     elapsed: 15.3,
/// };
/// assert_eq!(stats.applied, 10);
/// ```
#[derive(Debug, Clone, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct LocalSearchStats {
    /// Number of offspring candidates that received local search this generation.
    #[cfg_attr(feature = "serde", serde(default))]
    pub applied: u64,
    /// Number of candidates whose fitness improved after local search.
    #[cfg_attr(feature = "serde", serde(default))]
    pub improved: u64,
    /// Total number of individual improvements across all candidates.
    /// A single candidate may improve multiple times (e.g., hill climbing steps).
    #[cfg_attr(feature = "serde", serde(default))]
    pub improvements: u64,
    /// Best fitness delta observed this generation.
    ///
    /// Always positive for improvement (regardless of minimisation/maximisation)
    /// and always finite. Measured **before** Baldwinian restore (Locked Decision 6).
    #[cfg_attr(feature = "serde", serde(default))]
    pub best_delta: f64,
    /// Total fitness function evaluations consumed by local search this generation.
    /// Includes all calls made by the operator through the provided fitness function.
    #[cfg_attr(feature = "serde", serde(default))]
    pub evaluations: u64,
    /// Number of delta-evaluation hook calls that returned a value this generation.
    ///
    /// Not included in [`LocalSearchStats::evaluations`], which counts full
    /// fitness calls only.
    #[cfg_attr(feature = "serde", serde(default))]
    pub delta_evaluations: u64,
    /// Wall-clock time spent in local search this generation, in milliseconds.
    #[cfg_attr(feature = "serde", serde(default))]
    pub elapsed: f64,
}

/// Per-generation statistics for tracking GA convergence and behavior.
///
/// Collected at the end of each generation and optionally passed to callbacks.
///
/// This struct is marked `#[non_exhaustive]` to allow adding fields in minor
/// versions without breaking downstream code that uses `..Default::default()`.
/// Construct instances via `GenerationStats::default()` or `GenerationStats::from_fitness_values()`.
///
/// # Examples
///
/// ```rust
/// use genetic_algorithms::stats::GenerationStats;
///
/// let stats = GenerationStats::from_fitness_values(0, &[1.0, 2.0, 3.0], true);
/// assert_eq!(stats.generation, 0);
/// assert_eq!(stats.best_fitness, 3.0); // maximization
/// assert_eq!(stats.worst_fitness, 1.0);
/// assert!((stats.avg_fitness - 2.0).abs() < 1e-10);
/// ```
#[derive(Debug, Clone, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub struct GenerationStats {
    /// Generation number (0-based).
    pub generation: usize,
    /// Best (minimum or maximum depending on problem) fitness in this generation.
    pub best_fitness: f64,
    /// Worst fitness in this generation.
    pub worst_fitness: f64,
    /// Average fitness across the population.
    pub avg_fitness: f64,
    /// Standard deviation of fitness values.
    pub fitness_std_dev: f64,
    /// Population size at the end of this generation.
    pub population_size: usize,
    /// Population diversity: standard deviation of fitness values.
    /// Equal to `fitness_std_dev` in v2.2. Higher values = more diverse.
    #[cfg_attr(feature = "serde", serde(default))]
    pub diversity: f64,
    /// Current dynamic mutation probability, if dynamic mutation is enabled.
    /// `None` when dynamic mutation is disabled.
    #[cfg_attr(feature = "serde", serde(default))]
    pub dynamic_mutation_probability: Option<f64>,
    /// Average node count across the surviving population (GP only).
    ///
    /// Set to `0.0` for non-GP engines. Used by `GpGa` for bloat monitoring
    /// (CHR-05). The `serde(default)` attribute ensures backward-compatible
    /// deserialization of checkpoints created before this field was added.
    #[cfg_attr(feature = "serde", serde(default))]
    pub avg_node_count: f64,
    /// Number of LRU fitness cache hits in this generation.
    ///
    /// `None` when no fitness cache is configured. When set, represents the
    /// delta hits accumulated during this generation's fitness evaluations.
    #[cfg_attr(feature = "serde", serde(default))]
    pub cache_hits: Option<u64>,
    /// Number of LRU fitness cache misses in this generation.
    ///
    /// `None` when no fitness cache is configured. When set, represents the
    /// delta misses accumulated during this generation's fitness evaluations.
    #[cfg_attr(feature = "serde", serde(default))]
    pub cache_misses: Option<u64>,
    /// Number of offspring that reached true fitness evaluation after surrogate prescreening.
    ///
    /// `None` when no surrogate model is configured. When set, represents the
    /// post-prescreening offspring count that reached true fitness evaluation in
    /// this generation. Use this to track how much evaluation cost is being saved
    /// by the surrogate: `true_fitness_calls / total_offspring` gives the
    /// evaluation fraction.
    #[cfg_attr(feature = "serde", serde(default))]
    pub true_fitness_calls: Option<u64>,
    /// Local search statistics for this generation.
    ///
    /// `None` when local search is disabled entirely.
    /// `Some(zeroed)` when local search is configured but skipped for this generation
    /// (e.g., `EveryNGenerations` off-cycle). `Some(populated)` when local search
    /// was applied to at least one candidate.
    #[cfg_attr(feature = "serde", serde(default))]
    pub local_search: Option<LocalSearchStats>,
}

impl GenerationStats {
    /// Computes statistics from a slice of fitness values.
    ///
    /// `is_maximization` controls which value is "best" vs "worst".
    pub fn from_fitness_values(
        generation: usize,
        fitness_values: &[f64],
        is_maximization: bool,
    ) -> Self {
        let n = fitness_values.len();
        if n == 0 {
            return GenerationStats {
                generation,
                best_fitness: 0.0,
                worst_fitness: 0.0,
                avg_fitness: 0.0,
                fitness_std_dev: 0.0,
                population_size: 0,
                diversity: 0.0,
                dynamic_mutation_probability: None,
                avg_node_count: 0.0,
                cache_hits: None,
                cache_misses: None,
                true_fitness_calls: None,
                local_search: None,
            };
        }

        let sum: f64 = fitness_values.iter().sum();
        let avg = sum / n as f64;

        let variance = fitness_values
            .iter()
            .map(|f| (f - avg).powi(2))
            .sum::<f64>()
            / n as f64;
        let std_dev = variance.sqrt();

        let mut min = f64::INFINITY;
        let mut max = f64::NEG_INFINITY;
        for &f in fitness_values {
            if f < min {
                min = f;
            }
            if f > max {
                max = f;
            }
        }

        let (best, worst) = if is_maximization {
            (max, min)
        } else {
            (min, max)
        };

        GenerationStats {
            generation,
            best_fitness: best,
            worst_fitness: worst,
            avg_fitness: avg,
            fitness_std_dev: std_dev,
            population_size: n,
            diversity: std_dev,
            dynamic_mutation_probability: None,
            avg_node_count: 0.0,
            cache_hits: None,
            cache_misses: None,
            true_fitness_calls: None,
            local_search: None,
        }
    }

    /// [`from_fitness_values`](Self::from_fitness_values) with "best" and "worst" as `goal`
    /// defines them.
    pub(crate) fn for_goal(generation: usize, fitness_values: &[f64], goal: Goal) -> Self {
        let mut stats = Self::from_fitness_values(
            generation,
            fitness_values,
            goal.problem_solving == ProblemSolving::Maximization,
        );
        if goal.problem_solving == ProblemSolving::FixedFitness && goal.target.is_some() {
            // The first value is the start, so the result is always one of the values.
            let pick = |better: fn(Goal, f64, f64) -> bool| {
                fitness_values
                    .iter()
                    .copied()
                    .reduce(|kept, f| if better(goal, f, kept) { f } else { kept })
                    .unwrap_or(0.0)
            };
            stats.best_fitness = pick(|goal, f, kept| goal.is_better(f, kept));
            stats.worst_fitness = pick(|goal, f, kept| goal.is_better(kept, f));
        }
        stats
    }
}
