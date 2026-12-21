//! Simulated annealing for permutation chromosomes (`UniqueChromosome` and friends).
//!
//! [`SimulatedAnnealing`] proposes one reorder-only move
//! ([`PermutationMove`]) per step and accepts it when
//! it improves the fitness, or otherwise with probability `exp(gain / T)`,
//! where `gain < 0` is the (direction-corrected) loss and `T` is the current
//! temperature. The temperature cools geometrically, `T <- alpha * T`.
//!
//! # Schedule
//!
//! - **Initial temperature.** With `initial_temperature: None` the operator
//!   samples up to `calibration_samples` random moves from the starting
//!   solution, keeps the uphill losses and sets
//!   `T0 = mean_loss / -ln(target_acceptance)`, so an average loss is accepted
//!   with probability `target_acceptance` (default `0.3`). This is scale-free:
//!   the same configuration works whether the fitness is in the units or the
//!   millions. When no sampled move is uphill (a flat start) the fallback is
//!   `T0 = 1e-3 * max(|fitness|, 1)`. `Some(t)` skips calibration.
//! - **Cooling.** With `cooling_rate: None` the rate is
//!   `alpha = final_temperature_ratio ^ (1 / max_iterations)`, so the schedule
//!   ends at `T0 * final_temperature_ratio` exactly at the end of the budget.
//!   `Some(rate)` overrides it.
//!
//! # Guarantees
//!
//! The operator returns the **best solution seen**, so the result is never
//! worse than the input even though the walk itself accepts worse moves. Every
//! move permutes whole genes in place, so the result is always a valid
//! permutation of the input. All randomness comes from `ctx.rng`, and the
//! deadline is polled through `ctx.expired()`.

use super::context::LocalSearchContext;
use super::neighbourhood::{
    apply_move, evaluate_move, finish_after_delta, gain, hook_usable, kinds_for, random_move,
    undo_move, MoveDelta, MoveKind, PermutationMove, PermutationNeighbourhood,
};
use crate::error::GaError;
use crate::traits::{ChromosomeLocalSearch, LinearChromosome};
use rand::Rng;
use std::sync::Arc;

/// Configuration of [`SimulatedAnnealing`].
///
/// | Field | Default | Meaning |
/// |-------|---------|---------|
/// | `neighbourhood` | `TwoOpt` | which moves are proposed (`Mixed` draws a random move type per proposal) |
/// | `max_iterations` | `1000` | annealing proposals (calibration samples are extra) |
/// | `initial_temperature` | `None` | `None` auto-calibrates `T0`; `Some(t)` fixes it |
/// | `target_acceptance` | `0.3` | probability of accepting an average uphill loss at `T0` (chosen by a TSP sweep over 0.3, 0.4, 0.5) |
/// | `calibration_samples` | `30` | moves sampled to estimate the mean uphill loss |
/// | `final_temperature_ratio` | `0.01` | `T_end / T0` used to derive the cooling rate |
/// | `cooling_rate` | `None` | `None` derives `alpha = ratio^(1/max_iterations)`; `Some(a)` overrides |
///
/// # Evaluations
///
/// `max_iterations` counts annealing proposals only. Calibration samples and a
/// baseline evaluation of a non-finite stored fitness are extra evaluations;
/// they are reported in `LocalSearchStats.evaluations` but do not count
/// against `max_iterations`.
///
/// The defaults may be retuned from benchmark data in a later plan of
/// phase 89.
///
/// # Validation
///
/// [`validate`](SimulatedAnnealingConfig::validate) rejects values outside the
/// ranges above with [`GaError::ConfigurationError`]; the operator calls it
/// before its first evaluation.
///
/// # Examples
///
/// ```rust
/// use genetic_algorithms::operations::{PermutationNeighbourhood, SimulatedAnnealingConfig};
///
/// let config = SimulatedAnnealingConfig::default();
/// assert_eq!(config.neighbourhood, PermutationNeighbourhood::TwoOpt);
/// assert_eq!(config.target_acceptance, 0.3);
/// assert!(config.validate().is_ok());
/// ```
#[derive(Copy, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SimulatedAnnealingConfig {
    /// Moves proposed by the search.
    pub neighbourhood: PermutationNeighbourhood,
    /// Number of annealing proposals.
    pub max_iterations: usize,
    /// Fixed starting temperature, or `None` to auto-calibrate it.
    pub initial_temperature: Option<f64>,
    /// Target acceptance probability of an average uphill loss at `T0`.
    pub target_acceptance: f64,
    /// Random moves sampled to calibrate `T0`.
    pub calibration_samples: usize,
    /// Ratio `T_end / T0` that derives the cooling rate.
    pub final_temperature_ratio: f64,
    /// Geometric cooling rate, or `None` to derive it from the budget.
    pub cooling_rate: Option<f64>,
}

impl Default for SimulatedAnnealingConfig {
    fn default() -> Self {
        Self {
            neighbourhood: PermutationNeighbourhood::TwoOpt,
            max_iterations: 1000,
            initial_temperature: None,
            target_acceptance: 0.3,
            calibration_samples: 30,
            final_temperature_ratio: 0.01,
            cooling_rate: None,
        }
    }
}

fn config_error(field: &str, requirement: &str, value: impl std::fmt::Debug) -> GaError {
    GaError::ConfigurationError(format!(
        "SimulatedAnnealingConfig: {field} must be {requirement} (got {value:?})"
    ))
}

impl SimulatedAnnealingConfig {
    /// Checks the configuration.
    ///
    /// `target_acceptance` and `final_temperature_ratio` must be strictly
    /// inside `(0, 1)`; `cooling_rate`, when set, too; `initial_temperature`,
    /// when set, must be finite and positive; and `calibration_samples` must
    /// be at least 1 when `initial_temperature` is `None`. Each failure is a
    /// [`GaError::ConfigurationError`] naming the field and the value.
    pub fn validate(&self) -> Result<(), GaError> {
        let open_unit = |x: f64| x > 0.0 && x < 1.0;
        if !open_unit(self.target_acceptance) {
            return Err(config_error(
                "target_acceptance",
                "strictly between 0 and 1",
                self.target_acceptance,
            ));
        }
        if !open_unit(self.final_temperature_ratio) {
            return Err(config_error(
                "final_temperature_ratio",
                "strictly between 0 and 1",
                self.final_temperature_ratio,
            ));
        }
        if let Some(rate) = self.cooling_rate {
            if !open_unit(rate) {
                return Err(config_error(
                    "cooling_rate",
                    "strictly between 0 and 1",
                    rate,
                ));
            }
        }
        match self.initial_temperature {
            Some(t) if !(t.is_finite() && t > 0.0) => {
                return Err(config_error(
                    "initial_temperature",
                    "finite and positive",
                    t,
                ));
            }
            None if self.calibration_samples == 0 => {
                return Err(config_error(
                    "calibration_samples",
                    "at least 1 when initial_temperature is None",
                    self.calibration_samples,
                ));
            }
            _ => {}
        }
        Ok(())
    }
}

/// Initial temperature at which an average uphill `mean_loss` is accepted with
/// probability `target_acceptance`: `mean_loss / -ln(target_acceptance)`.
fn initial_temperature_from_losses(mean_loss: f64, target_acceptance: f64) -> f64 {
    mean_loss / -target_acceptance.ln()
}

/// Initial temperature when calibration finds no uphill move:
/// `1e-3 * max(|fitness|, 1)`, or `1e-3` when `fitness` is not finite.
fn fallback_temperature(fitness: f64) -> f64 {
    if fitness.is_finite() {
        1e-3 * fitness.abs().max(1.0)
    } else {
        1e-3
    }
}

/// Geometric cooling rate that ends at `final_temperature_ratio * T0` after
/// `max_iterations` steps. `max_iterations` must be at least 1.
fn derived_cooling_rate(final_temperature_ratio: f64, max_iterations: usize) -> f64 {
    final_temperature_ratio.powf(1.0 / max_iterations as f64)
}

/// Metropolis rule: improving moves are always accepted, a worse (or equal)
/// finite move with probability `exp(gain / temperature)`, compared against
/// the uniform draw `u`.
fn accept(gain: f64, temperature: f64, u: f64) -> bool {
    if gain > 0.0 {
        return true;
    }
    gain.is_finite() && temperature > 0.0 && u < (gain / temperature).exp()
}

/// Permutation simulated annealer, registered through
/// `Ga::with_local_search_operator`.
///
/// See the [module documentation](self) for the schedule and the guarantees.
///
/// # Examples
///
/// ```rust
/// use genetic_algorithms::genotypes::UniqueGenotype;
/// use genetic_algorithms::operations::{SimulatedAnnealing, SimulatedAnnealingConfig};
/// use std::sync::Arc;
///
/// let operator = Arc::new(
///     SimulatedAnnealing::<UniqueGenotype<i32>>::new(SimulatedAnnealingConfig::default()),
/// );
/// assert_eq!(operator.config().max_iterations, 1000);
/// ```
///
/// # Delta evaluation
///
/// [`with_delta`](Self::with_delta) attaches an optional [`MoveDelta`] hook
/// that scores a move in O(1) instead of calling the fitness function. See
/// [`MoveDelta`] for the contract: the hook is skipped while penalties are
/// active, a `None` answer falls back to a full evaluation, and the final DNA
/// is always re-evaluated once with the fitness function.
pub struct SimulatedAnnealing<G> {
    config: SimulatedAnnealingConfig,
    delta: Option<Arc<dyn MoveDelta<G>>>,
}

impl<G> SimulatedAnnealing<G> {
    /// Builds a simulated annealer from its configuration.
    pub fn new(config: SimulatedAnnealingConfig) -> Self {
        Self {
            config,
            delta: None,
        }
    }

    /// Attaches a delta-evaluation hook (see [`MoveDelta`]).
    pub fn with_delta(mut self, delta: Arc<dyn MoveDelta<G>>) -> Self {
        self.delta = Some(delta);
        self
    }

    /// `true` when a delta-evaluation hook is attached.
    pub fn has_delta(&self) -> bool {
        self.delta.is_some()
    }

    /// The configuration this operator runs with.
    pub fn config(&self) -> &SimulatedAnnealingConfig {
        &self.config
    }
}

impl<G> Clone for SimulatedAnnealing<G> {
    fn clone(&self) -> Self {
        Self {
            config: self.config,
            delta: self.delta.clone(),
        }
    }
}

impl<G> std::fmt::Debug for SimulatedAnnealing<G> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SimulatedAnnealing")
            .field("config", &self.config)
            .field("has_delta", &self.delta.is_some())
            .finish()
    }
}

impl<U: LinearChromosome> ChromosomeLocalSearch<U> for SimulatedAnnealingConfig {
    fn improve(
        &self,
        individual: &mut U,
        fitness_fn: &(dyn Fn(&[U::Gene]) -> f64 + Sync),
        ctx: &mut LocalSearchContext<'_>,
    ) -> Result<usize, GaError> {
        anneal(self, None, individual, fitness_fn, ctx)
    }

    fn requires_permutation(&self) -> bool {
        true
    }
}

impl<U: LinearChromosome> ChromosomeLocalSearch<U> for SimulatedAnnealing<U::Gene> {
    fn improve(
        &self,
        individual: &mut U,
        fitness_fn: &(dyn Fn(&[U::Gene]) -> f64 + Sync),
        ctx: &mut LocalSearchContext<'_>,
    ) -> Result<usize, GaError> {
        anneal(
            &self.config,
            self.delta.as_deref(),
            individual,
            fitness_fn,
            ctx,
        )
    }

    fn requires_permutation(&self) -> bool {
        true
    }
}

/// Draws a move kind (uniformly among `kinds` when there are several) and a
/// random move of it.
fn propose(
    kinds: &[MoveKind],
    n: usize,
    ctx: &mut LocalSearchContext<'_>,
) -> Option<PermutationMove> {
    let kind = if kinds.len() > 1 {
        kinds[ctx.rng.random_range(0..kinds.len())]
    } else {
        kinds[0]
    };
    random_move(kind, n, &mut *ctx.rng)
}

/// Estimates `T0` from the uphill losses of up to `calibration_samples` random
/// moves from the current solution. Every sampled move is undone. Returns
/// `None` when the deadline passes during sampling.
fn calibrate<U: LinearChromosome>(
    config: &SimulatedAnnealingConfig,
    hook: Option<&dyn MoveDelta<U::Gene>>,
    individual: &mut U,
    fitness_fn: &(dyn Fn(&[U::Gene]) -> f64 + Sync),
    ctx: &mut LocalSearchContext<'_>,
    kinds: &[MoveKind],
    current: f64,
) -> Option<f64> {
    let n = individual.dna().len();
    let mut loss_sum = 0.0;
    let mut losses = 0usize;
    for sample in 0..config.calibration_samples {
        if sample.is_multiple_of(8) && ctx.expired() {
            return None;
        }
        let Some(mv) = propose(kinds, n, ctx) else {
            continue;
        };
        let evaluation = evaluate_move(individual, mv, current, fitness_fn, hook, ctx);
        if evaluation.applied {
            undo_move(individual.dna_mut(), mv);
        }
        let candidate = evaluation.candidate;
        if !candidate.is_finite() {
            continue;
        }
        let g = gain(ctx.problem_solving, current, candidate);
        if g.is_finite() && g < 0.0 {
            loss_sum += -g;
            losses += 1;
        }
    }
    let derived = if losses > 0 {
        initial_temperature_from_losses(loss_sum / losses as f64, config.target_acceptance)
    } else {
        f64::NAN
    };
    Some(if derived.is_finite() && derived > 0.0 {
        derived
    } else {
        fallback_temperature(current)
    })
}

/// The shared driver. Returns the number of times a new best solution was found.
fn anneal<U: LinearChromosome>(
    config: &SimulatedAnnealingConfig,
    hook: Option<&dyn MoveDelta<U::Gene>>,
    individual: &mut U,
    fitness_fn: &(dyn Fn(&[U::Gene]) -> f64 + Sync),
    ctx: &mut LocalSearchContext<'_>,
) -> Result<usize, GaError> {
    config.validate()?;

    let n = individual.dna().len();
    let kinds = kinds_for(config.neighbourhood, n);
    if kinds.is_empty() || config.max_iterations == 0 || ctx.expired() {
        return Ok(0);
    }

    let mut current = individual.fitness();
    if !current.is_finite() {
        current = fitness_fn(individual.dna());
        individual.set_fitness(current);
    }

    // The start state, kept only when a delta hook can be used, so a wrong
    // hook can never leave a worse or stale result (D-03).
    let start = hook_usable(hook, ctx).then(|| (individual.dna().to_vec(), current));
    let delta_before = ctx.delta_evaluations();

    let mut temperature = match config.initial_temperature {
        Some(t) => t,
        None => match calibrate(config, hook, individual, fitness_fn, ctx, kinds, current) {
            Some(t) => t,
            None => return Ok(0),
        },
    };
    let alpha = config.cooling_rate.unwrap_or_else(|| {
        derived_cooling_rate(config.final_temperature_ratio, config.max_iterations)
    });

    // The best solution seen: allocated once, refreshed on a new strict best.
    let mut best_fitness = current;
    let mut best_dna: Vec<U::Gene> = Vec::with_capacity(n);
    best_dna.extend_from_slice(individual.dna());
    let mut current_is_best = true;
    let mut new_bests = 0usize;

    for step in 0..config.max_iterations {
        if step.is_multiple_of(8) && ctx.expired() {
            break;
        }
        if let Some(mv) = propose(kinds, n, ctx) {
            let evaluation = evaluate_move(individual, mv, current, fitness_fn, hook, ctx);
            let candidate = evaluation.candidate;
            let accepted = candidate.is_finite() && {
                let g = gain(ctx.problem_solving, current, candidate);
                let u: f64 = ctx.rng.random();
                accept(g, temperature, u)
            };
            if accepted {
                if !evaluation.applied {
                    apply_move(individual.dna_mut(), mv);
                }
                current = candidate;
                individual.set_fitness(candidate);
                if ctx.is_better(candidate, best_fitness) {
                    best_fitness = candidate;
                    best_dna.clear();
                    best_dna.extend_from_slice(individual.dna());
                    current_is_best = true;
                    new_bests += 1;
                } else {
                    current_is_best = false;
                }
            } else if evaluation.applied {
                undo_move(individual.dna_mut(), mv);
            }
        }
        temperature *= alpha;
    }

    if !current_is_best {
        individual.dna_mut().clone_from_slice(&best_dna);
        individual.set_fitness(best_fitness);
    }

    if let Some((start_dna, start_fitness)) = start {
        if ctx.delta_evaluations() > delta_before
            && finish_after_delta(individual, fitness_fn, ctx, &start_dna, start_fitness)
        {
            new_bests = 0;
        }
    }
    Ok(new_bests)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initial_temperature_makes_mean_loss_accepted_at_target() {
        for (loss, chi0) in [(1.0, 0.4), (250.0, 0.4), (0.003, 0.8), (7.0, 0.05)] {
            let t0 = initial_temperature_from_losses(loss, chi0);
            assert!(t0 > 0.0 && t0.is_finite());
            assert!(
                ((-loss / t0).exp() - chi0).abs() < 1e-12,
                "loss {loss} chi0 {chi0}"
            );
        }
    }

    #[test]
    fn fallback_temperature_scales_with_fitness_magnitude() {
        assert_eq!(fallback_temperature(0.0), 1e-3);
        assert_eq!(fallback_temperature(0.5), 1e-3);
        assert_eq!(fallback_temperature(-2000.0), 2.0);
        assert_eq!(fallback_temperature(1000.0), 1.0);
        assert_eq!(fallback_temperature(f64::NAN), 1e-3);
        assert_eq!(fallback_temperature(f64::INFINITY), 1e-3);
    }

    #[test]
    fn derived_cooling_ends_at_the_final_ratio() {
        for (ratio, steps) in [(0.01, 1000usize), (0.5, 1), (0.001, 37), (0.2, 100_000)] {
            let alpha = derived_cooling_rate(ratio, steps);
            assert!(alpha > 0.0 && alpha < 1.0, "ratio {ratio} steps {steps}");
            let end = alpha.powi(steps as i32);
            assert!((end - ratio).abs() < 1e-9, "ratio {ratio} steps {steps}");
        }
    }

    #[test]
    fn accept_follows_the_metropolis_rule() {
        // Improving moves are always accepted.
        assert!(accept(1.0, 0.001, 0.999_999));
        // Worse moves: u < exp(gain / T).
        let p = (-1.0f64 / 2.0).exp();
        assert!(accept(-1.0, 2.0, p - 1e-9));
        assert!(!accept(-1.0, 2.0, p + 1e-9));
        // A zero-gain move has probability 1 (u is in [0, 1)).
        assert!(accept(0.0, 1.0, 0.999_999));
        // Degenerate inputs never accept a worse move.
        assert!(!accept(-1.0, 0.0, 0.0));
        assert!(!accept(-1.0, -1.0, 0.0));
        assert!(!accept(f64::NAN, 1.0, 0.0));
        assert!(!accept(f64::NEG_INFINITY, 1.0, 0.0));
    }

    #[test]
    fn default_config_is_valid_and_copy() {
        let config = SimulatedAnnealingConfig::default();
        let copy = config;
        assert_eq!(config, copy);
        assert!(config.validate().is_ok());
    }
}
