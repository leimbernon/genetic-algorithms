//! Hill climbing for permutation chromosomes (`UniqueChromosome` and friends).
//!
//! [`PermutationHillClimbing`] explores a neighbourhood of reorder-only moves
//! ([`PermutationMove`]) and accepts a move only when it strictly improves the
//! fitness, so the result is never worse than the input. Every move permutes
//! whole genes in place, so the result is always a valid permutation of the
//! input.

use super::context::LocalSearchContext;
use super::neighbourhood::{
    decode_move, evaluate_move, gain, kinds_for, move_count, undo_move, PermutationNeighbourhood,
    ScanOrder,
};
use crate::error::GaError;
use crate::traits::{ChromosomeLocalSearch, LinearChromosome};
use std::marker::PhantomData;

/// How a hill climber accepts a move inside one pass over the neighbourhood.
///
/// # Examples
///
/// ```rust
/// use genetic_algorithms::operations::HillClimbingAcceptance;
///
/// assert_eq!(HillClimbingAcceptance::default(), HillClimbingAcceptance::FirstImprovement);
/// let sampled = HillClimbingAcceptance::BestImprovement { sample_size: Some(10) };
/// assert_ne!(sampled, HillClimbingAcceptance::FirstImprovement);
/// ```
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum HillClimbingAcceptance {
    /// Apply the first strictly improving move found, then keep scanning from
    /// the new state. The scan order is randomised from `ctx.rng`.
    #[default]
    FirstImprovement,
    /// Evaluate a whole pass and apply the best strictly improving move.
    BestImprovement {
        /// `None` evaluates the whole neighbourhood each pass; `Some(k)`
        /// evaluates `k` random moves drawn with replacement.
        sample_size: Option<usize>,
    },
}

/// Configuration of [`PermutationHillClimbing`].
///
/// | Field | Default | Meaning |
/// |-------|---------|---------|
/// | `neighbourhood` | `TwoOpt` | which moves are explored |
/// | `acceptance` | `FirstImprovement` | how a move is accepted |
/// | `max_iterations` | `1000` | moves evaluated before the search stops |
/// | `max_no_improve` | `500` | consecutive non-improving moves before the search stops |
///
/// `max_iterations` counts **moves evaluated**: every neighbour tried counts
/// once, whether it was accepted or not. The search also stops at a true local
/// optimum (a whole pass without an improving move) and when the run deadline
/// passes.
///
/// # Examples
///
/// ```rust
/// use genetic_algorithms::operations::{
///     HillClimbingAcceptance, PermutationHillClimbingConfig, PermutationNeighbourhood,
/// };
///
/// let config = PermutationHillClimbingConfig::default();
/// assert_eq!(config.neighbourhood, PermutationNeighbourhood::TwoOpt);
/// assert_eq!(config.acceptance, HillClimbingAcceptance::FirstImprovement);
/// ```
#[derive(Copy, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct PermutationHillClimbingConfig {
    /// Moves explored by the search.
    pub neighbourhood: PermutationNeighbourhood,
    /// Acceptance rule within a pass.
    pub acceptance: HillClimbingAcceptance,
    /// Maximum number of moves evaluated.
    pub max_iterations: usize,
    /// Stop after this many consecutive non-improving moves.
    pub max_no_improve: usize,
}

impl PermutationHillClimbingConfig {
    /// Checks the configuration (stub: tightened in the GREEN step).
    pub fn validate(&self) -> Result<(), GaError> {
        Ok(())
    }
}

impl Default for PermutationHillClimbingConfig {
    fn default() -> Self {
        Self {
            neighbourhood: PermutationNeighbourhood::TwoOpt,
            acceptance: HillClimbingAcceptance::FirstImprovement,
            max_iterations: 1000,
            max_no_improve: 500,
        }
    }
}

/// Permutation hill climber, registered through
/// `Ga::with_local_search_operator`.
///
/// # Examples
///
/// ```rust
/// use genetic_algorithms::genotypes::UniqueGenotype;
/// use genetic_algorithms::operations::{PermutationHillClimbing, PermutationHillClimbingConfig};
/// use std::sync::Arc;
///
/// let operator = Arc::new(
///     PermutationHillClimbing::<UniqueGenotype<i32>>::new(PermutationHillClimbingConfig::default()),
/// );
/// assert_eq!(operator.config().max_iterations, 1000);
/// ```
pub struct PermutationHillClimbing<G> {
    config: PermutationHillClimbingConfig,
    _gene: PhantomData<fn() -> G>,
}

impl<G> PermutationHillClimbing<G> {
    /// Builds a hill climber from its configuration.
    pub fn new(config: PermutationHillClimbingConfig) -> Self {
        Self {
            config,
            _gene: PhantomData,
        }
    }

    /// The configuration this operator runs with.
    pub fn config(&self) -> &PermutationHillClimbingConfig {
        &self.config
    }
}

impl<G> Clone for PermutationHillClimbing<G> {
    fn clone(&self) -> Self {
        Self {
            config: self.config,
            _gene: PhantomData,
        }
    }
}

impl<G> std::fmt::Debug for PermutationHillClimbing<G> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PermutationHillClimbing")
            .field("config", &self.config)
            .finish()
    }
}

impl<U: LinearChromosome> ChromosomeLocalSearch<U> for PermutationHillClimbingConfig {
    fn improve(
        &self,
        individual: &mut U,
        fitness_fn: &(dyn Fn(&[U::Gene]) -> f64 + Sync),
        ctx: &mut LocalSearchContext<'_>,
    ) -> Result<usize, GaError> {
        hill_climb(self, individual, fitness_fn, ctx)
    }
}

impl<U: LinearChromosome> ChromosomeLocalSearch<U> for PermutationHillClimbing<U::Gene> {
    fn improve(
        &self,
        individual: &mut U,
        fitness_fn: &(dyn Fn(&[U::Gene]) -> f64 + Sync),
        ctx: &mut LocalSearchContext<'_>,
    ) -> Result<usize, GaError> {
        hill_climb(&self.config, individual, fitness_fn, ctx)
    }
}

/// The shared driver. Returns the number of accepted moves.
fn hill_climb<U: LinearChromosome>(
    config: &PermutationHillClimbingConfig,
    individual: &mut U,
    fitness_fn: &(dyn Fn(&[U::Gene]) -> f64 + Sync),
    ctx: &mut LocalSearchContext<'_>,
) -> Result<usize, GaError> {
    let n = individual.dna().len();
    let stages = kinds_for(config.neighbourhood, n);
    if stages.is_empty() || config.max_iterations == 0 {
        return Ok(0);
    }
    if config.neighbourhood == PermutationNeighbourhood::Mixed {
        return Err(GaError::LocalSearchError(
            "PermutationHillClimbing: the Mixed neighbourhood is not available yet".to_string(),
        ));
    }
    if config.acceptance != HillClimbingAcceptance::FirstImprovement {
        return Err(GaError::LocalSearchError(
            "PermutationHillClimbing: BestImprovement acceptance is not available yet".to_string(),
        ));
    }
    if ctx.expired() {
        return Ok(0);
    }

    let kind = stages[0];
    let size = move_count(kind, n);

    let mut current = individual.fitness();
    if !current.is_finite() {
        current = fitness_fn(individual.dna());
        individual.set_fitness(current);
    }

    let mut evaluated = 0usize;
    let mut no_improve = 0usize;
    let mut accepted = 0usize;

    'passes: loop {
        let mut pass_accepted = 0usize;
        for index in ScanOrder::new(size, &mut *ctx.rng) {
            if evaluated >= config.max_iterations || no_improve >= config.max_no_improve {
                break 'passes;
            }
            if evaluated % 8 == 0 && ctx.expired() {
                break 'passes;
            }
            let mv = decode_move(kind, n, index);
            let candidate = evaluate_move(individual, mv, fitness_fn);
            evaluated += 1;
            if candidate.is_finite() && gain(ctx.problem_solving, current, candidate) > 0.0 {
                current = candidate;
                individual.set_fitness(current);
                accepted += 1;
                pass_accepted += 1;
                no_improve = 0;
            } else {
                undo_move(individual.dna_mut(), mv);
                no_improve += 1;
            }
        }
        if pass_accepted == 0 {
            break;
        }
    }

    Ok(accepted)
}
