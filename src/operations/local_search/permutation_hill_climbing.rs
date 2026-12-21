//! Hill climbing for permutation chromosomes (`UniqueChromosome` and friends).
//!
//! [`PermutationHillClimbing`] explores a neighbourhood of reorder-only moves
//! ([`PermutationMove`]) and accepts a move only when it strictly improves the
//! fitness, so the result is never worse than the input. Every move permutes
//! whole genes in place, so the result is always a valid permutation of the
//! input.

use super::context::LocalSearchContext;
use super::neighbourhood::{
    apply_move, decode_move, evaluate_move, finish_after_delta, gain, hook_usable, kinds_for,
    move_count, random_move, undo_move, MoveDelta, MoveEvaluation, MoveKind, PermutationMove,
    PermutationNeighbourhood, ScanOrder,
};
use crate::error::GaError;
use crate::traits::{ChromosomeLocalSearch, LinearChromosome};
use std::sync::Arc;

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
/// # Neighbourhoods and acceptance
///
/// - `Swap`, `Insertion` and `TwoOpt` explore one move family
///   (see [`PermutationNeighbourhood`]).
/// - `Mixed` is a variable-neighbourhood descent: Swap, then Insertion, then
///   TwoOpt. Any accepted move restarts the cascade at Swap; the search ends
///   only when every stage finds no improving move. On fewer than 3 genes the
///   TwoOpt stage is skipped.
/// - `FirstImprovement` applies the first strictly improving move of a
///   randomised scan and keeps scanning from the new state.
/// - `BestImprovement` evaluates a whole pass and applies the best strictly
///   improving move. With `sample_size: Some(k)` a pass evaluates `k` random
///   moves drawn with replacement, so "no improving move" means a *sampled*
///   local optimum.
///
/// # Stop rules
///
/// `max_iterations` counts **moves evaluated**: every neighbour tried counts
/// once, whether it was accepted or not. The search also stops at a true local
/// optimum (a whole pass without an improving move), after `max_no_improve`
/// consecutive non-improving moves, and when the run deadline passes (polled
/// at least every 8 moves; an already-expired deadline evaluates nothing).
/// On fewer than 2 genes the operator returns `Ok(0)` without evaluating.
///
/// # Guarantees
///
/// A move is accepted only when it is finite and strictly better in the
/// problem direction, so the result is never worse than the input, is always a
/// permutation of the input genes, and its stored fitness equals
/// `fitness_fn(dna)`. All randomness comes from `ctx.rng`.
///
/// Invalid values (`sample_size: Some(0)`, `max_no_improve: 0`) are rejected by
/// [`validate`](PermutationHillClimbingConfig::validate).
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
    /// Checks the configuration.
    ///
    /// Rejects `BestImprovement { sample_size: Some(0) }` and
    /// `max_no_improve == 0` with [`GaError::ConfigurationError`]; use
    /// `usize::MAX` to disable `max_no_improve`. The operator calls this
    /// before its first evaluation.
    pub fn validate(&self) -> Result<(), GaError> {
        if let HillClimbingAcceptance::BestImprovement {
            sample_size: Some(0),
        } = self.acceptance
        {
            return Err(GaError::ConfigurationError(
                "PermutationHillClimbingConfig: sample_size must be at least 1 (use None to evaluate the whole neighbourhood)"
                    .to_string(),
            ));
        }
        if self.max_no_improve == 0 {
            return Err(GaError::ConfigurationError(
                "PermutationHillClimbingConfig: max_no_improve must be at least 1 (use usize::MAX to disable it)"
                    .to_string(),
            ));
        }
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
///
/// # Delta evaluation
///
/// [`with_delta`](Self::with_delta) attaches an optional [`MoveDelta`] hook
/// that scores a move in O(1) instead of calling the fitness function. See
/// [`MoveDelta`] for the contract: the hook is skipped while penalties are
/// active, a `None` answer falls back to a full evaluation, and the final DNA
/// is always re-evaluated once with the fitness function.
pub struct PermutationHillClimbing<G> {
    config: PermutationHillClimbingConfig,
    delta: Option<Arc<dyn MoveDelta<G>>>,
}

impl<G> PermutationHillClimbing<G> {
    /// Builds a hill climber from its configuration.
    pub fn new(config: PermutationHillClimbingConfig) -> Self {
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
    pub fn config(&self) -> &PermutationHillClimbingConfig {
        &self.config
    }
}

impl<G> Clone for PermutationHillClimbing<G> {
    fn clone(&self) -> Self {
        Self {
            config: self.config,
            delta: self.delta.clone(),
        }
    }
}

impl<G> std::fmt::Debug for PermutationHillClimbing<G> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PermutationHillClimbing")
            .field("config", &self.config)
            .field("has_delta", &self.delta.is_some())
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
        hill_climb(self, None, individual, fitness_fn, ctx)
    }

    fn requires_permutation(&self) -> bool {
        true
    }
}

impl<U: LinearChromosome> ChromosomeLocalSearch<U> for PermutationHillClimbing<U::Gene> {
    fn improve(
        &self,
        individual: &mut U,
        fitness_fn: &(dyn Fn(&[U::Gene]) -> f64 + Sync),
        ctx: &mut LocalSearchContext<'_>,
    ) -> Result<usize, GaError> {
        hill_climb(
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

/// The best strictly improving move seen so far in a best-improvement pass.
struct BestMove {
    mv: PermutationMove,
    /// Fitness of the DNA after `mv`.
    fitness: f64,
    gain: f64,
}

/// Mutable state of one hill-climbing call.
struct Climb<'a, 'c, U: LinearChromosome> {
    config: &'a PermutationHillClimbingConfig,
    individual: &'a mut U,
    fitness_fn: &'a (dyn Fn(&[U::Gene]) -> f64 + Sync),
    hook: Option<&'a dyn MoveDelta<U::Gene>>,
    ctx: &'a mut LocalSearchContext<'c>,
    n: usize,
    /// Fitness of the current DNA (always equal to `fitness_fn(dna)`).
    current: f64,
    /// Moves evaluated so far (counts toward `max_iterations`).
    evaluated: usize,
    /// Consecutive evaluated moves that did not improve.
    no_improve: usize,
    /// Moves accepted so far.
    accepted: usize,
}

impl<U: LinearChromosome> Climb<'_, '_, U> {
    /// `true` when the search must not evaluate another move: budget spent,
    /// patience spent, or the deadline passed (polled every 8 moves).
    fn halted(&mut self) -> bool {
        self.evaluated >= self.config.max_iterations
            || self.no_improve >= self.config.max_no_improve
            || (self.evaluated.is_multiple_of(8) && self.ctx.expired())
    }

    /// Evaluates `mv` and counts the evaluation. When the result says the move
    /// was `applied`, it stays applied: the caller keeps it or calls
    /// `undo_move`. A delta-evaluated move was not applied.
    fn probe(&mut self, mv: PermutationMove) -> MoveEvaluation {
        self.evaluated += 1;
        evaluate_move(
            self.individual,
            mv,
            self.current,
            self.fitness_fn,
            self.hook,
            self.ctx,
        )
    }

    /// Records whether the last evaluated move was an improving one.
    fn note(&mut self, improving: bool) {
        if improving {
            self.no_improve = 0;
        } else {
            self.no_improve += 1;
        }
    }

    /// Strictly improving and finite: the only moves ever accepted.
    fn improvement(&self, candidate: f64) -> Option<f64> {
        if !candidate.is_finite() {
            return None;
        }
        let g = gain(self.ctx.problem_solving, self.current, candidate);
        if g > 0.0 {
            Some(g)
        } else {
            None
        }
    }

    fn accept(&mut self, candidate: f64) {
        self.current = candidate;
        self.individual.set_fitness(candidate);
        self.accepted += 1;
        self.no_improve = 0;
    }

    /// One pass over the neighbourhood of `kind`. Returns the number of moves
    /// accepted in the pass and whether the search must stop.
    fn pass(&mut self, kind: MoveKind) -> (usize, bool) {
        match self.config.acceptance {
            HillClimbingAcceptance::FirstImprovement => self.first_improvement_pass(kind),
            HillClimbingAcceptance::BestImprovement { sample_size } => {
                self.best_improvement_pass(kind, sample_size)
            }
        }
    }

    fn first_improvement_pass(&mut self, kind: MoveKind) -> (usize, bool) {
        let size = move_count(kind, self.n);
        let mut accepted = 0;
        for index in ScanOrder::new(size, &mut *self.ctx.rng) {
            if self.halted() {
                return (accepted, true);
            }
            let mv = decode_move(kind, self.n, index);
            let evaluation = self.probe(mv);
            if self.improvement(evaluation.candidate).is_some() {
                if !evaluation.applied {
                    apply_move(self.individual.dna_mut(), mv);
                }
                self.accept(evaluation.candidate);
                accepted += 1;
            } else {
                if evaluation.applied {
                    undo_move(self.individual.dna_mut(), mv);
                }
                self.note(false);
            }
        }
        (accepted, false)
    }

    /// Evaluates `mv`, undoes it, and keeps it in `best` when it has the
    /// largest strictly positive gain seen in this pass.
    fn evaluate_for_best(&mut self, mv: PermutationMove, best: &mut Option<BestMove>) {
        let evaluation = self.probe(mv);
        if evaluation.applied {
            undo_move(self.individual.dna_mut(), mv);
        }
        let candidate = evaluation.candidate;
        let improving = self.improvement(candidate);
        if let Some(g) = improving {
            let better = match best {
                Some(b) => g > b.gain,
                None => true,
            };
            if better {
                *best = Some(BestMove {
                    mv,
                    fitness: candidate,
                    gain: g,
                });
            }
        }
        self.note(improving.is_some());
    }

    fn best_improvement_pass(
        &mut self,
        kind: MoveKind,
        sample_size: Option<usize>,
    ) -> (usize, bool) {
        let mut best: Option<BestMove> = None;
        let mut halted = false;

        match sample_size {
            None => {
                let size = move_count(kind, self.n);
                for index in ScanOrder::new(size, &mut *self.ctx.rng) {
                    if self.halted() {
                        halted = true;
                        break;
                    }
                    self.evaluate_for_best(decode_move(kind, self.n, index), &mut best);
                }
            }
            Some(samples) => {
                for _ in 0..samples {
                    if self.halted() {
                        halted = true;
                        break;
                    }
                    let Some(mv) = random_move(kind, self.n, &mut *self.ctx.rng) else {
                        break;
                    };
                    self.evaluate_for_best(mv, &mut best);
                }
            }
        }

        // Apply the best move found so far, even when the pass was cut short:
        // it was already evaluated (fully or by the delta hook), and every
        // probe left the DNA unmodified, so it is applied exactly once here.
        let mut accepted = 0;
        if let Some(b) = best {
            apply_move(self.individual.dna_mut(), b.mv);
            self.accept(b.fitness);
            accepted = 1;
        }
        (accepted, halted)
    }
}

/// The shared driver. Returns the number of accepted moves.
fn hill_climb<U: LinearChromosome>(
    config: &PermutationHillClimbingConfig,
    hook: Option<&dyn MoveDelta<U::Gene>>,
    individual: &mut U,
    fitness_fn: &(dyn Fn(&[U::Gene]) -> f64 + Sync),
    ctx: &mut LocalSearchContext<'_>,
) -> Result<usize, GaError> {
    config.validate()?;

    let n = individual.dna().len();
    let stages = kinds_for(config.neighbourhood, n);
    if stages.is_empty() || config.max_iterations == 0 || ctx.expired() {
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

    let mut climb = Climb {
        config,
        individual,
        fitness_fn,
        hook,
        ctx,
        n,
        current,
        evaluated: 0,
        no_improve: 0,
        accepted: 0,
    };

    // Variable-neighbourhood descent: an accepted move restarts at the first
    // stage, a fruitless pass advances, and the search ends when the last
    // stage finds nothing. Single-stage neighbourhoods are the same loop.
    let mut stage = 0;
    loop {
        let (accepted, halted) = climb.pass(stages[stage]);
        if halted {
            break;
        }
        if accepted > 0 {
            stage = 0;
        } else {
            stage += 1;
            if stage == stages.len() {
                break;
            }
        }
    }

    let mut accepted = climb.accepted;
    if let Some((start_dna, start_fitness)) = start {
        if climb.ctx.delta_evaluations() > delta_before
            && finish_after_delta(
                climb.individual,
                fitness_fn,
                climb.ctx,
                &start_dna,
                start_fitness,
            )
        {
            accepted = 0;
        }
    }
    Ok(accepted)
}
