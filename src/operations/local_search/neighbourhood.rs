//! Reorder-only neighbourhood moves for permutation local search.
//!
//! Every move permutes whole genes of a `LinearChromosome` DNA slice through
//! `swap`, `rotate_left`, `rotate_right` and `reverse`. A move never edits a
//! gene's value and never copies one gene over another, so a
//! `UniqueChromosome` (which tracks uniqueness through gene ids) stays a valid
//! permutation by construction, and every move has an exact inverse.
//!
//! The public items are [`PermutationMove`] and [`PermutationNeighbourhood`].
//! The remaining helpers are crate-private and shared by
//! [`PermutationHillClimbing`](super::PermutationHillClimbing) and the other
//! permutation operators:
//!
//! - move counting and allocation-free decoding of a linear index into a move,
//! - in-place apply / undo,
//! - the single min/max direction helper `gain`,
//! - a zero-allocation pseudo-random scan order (`ScanOrder`).

use super::context::LocalSearchContext;
use crate::configuration::ProblemSolving;
use crate::traits::LinearChromosome;
use rand::Rng;

/// One reorder-only move on a permutation DNA slice.
///
/// The index semantics are part of the published contract: delta-evaluation
/// hooks written by users decode these variants, so they never change.
/// Every index is `< dna.len()`.
///
/// | Variant | Meaning | Inverse |
/// |---------|---------|---------|
/// | `Swap(i, j)`, `i < j` | exchanges the genes at `i` and `j` | itself |
/// | `Insert(from, to)`, `from != to` | removes the gene at `from` and re-inserts it so it ends at index `to` | `Insert(to, from)` |
/// | `Reverse(i, j)`, `i < j` | reverses `dna[i..=j]` (inclusive) | itself |
///
/// For `Insert`, `from < to` rotates `dna[from..=to]` left by one and
/// `from > to` rotates `dna[to..=from]` right by one; every gene between the
/// two indices shifts by one position.
///
/// # Examples
///
/// ```rust
/// use genetic_algorithms::operations::PermutationMove;
///
/// let mv = PermutationMove::Reverse(1, 3);
/// assert_eq!(mv, PermutationMove::Reverse(1, 3));
/// ```
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum PermutationMove {
    /// Exchange the genes at the two indices (`i < j`).
    Swap(usize, usize),
    /// Remove the gene at `from` and re-insert it so it ends at index `to`.
    Insert(usize, usize),
    /// Reverse the inclusive segment `dna[i..=j]` (`i < j`).
    Reverse(usize, usize),
}

/// Which family of [`PermutationMove`]s a permutation local search explores.
///
/// # Examples
///
/// ```rust
/// use genetic_algorithms::operations::PermutationNeighbourhood;
///
/// assert_eq!(PermutationNeighbourhood::default(), PermutationNeighbourhood::TwoOpt);
/// ```
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum PermutationNeighbourhood {
    /// Pair exchange: `n * (n - 1) / 2` moves.
    Swap,
    /// Remove-and-reinsert: `n * (n - 1)` moves.
    Insertion,
    /// Segment reversal (2-opt on a tour): `n * (n - 1) / 2` moves. Needs `n >= 3`.
    #[default]
    TwoOpt,
    /// Variable-neighbourhood descent in hill climbing (Swap, then Insertion,
    /// then TwoOpt, restarting at Swap after every accepted move) and a
    /// uniformly random move type per step in simulated annealing.
    Mixed,
}

/// The concrete move families behind a [`PermutationNeighbourhood`].
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(crate) enum MoveKind {
    Swap,
    Insertion,
    TwoOpt,
}

/// Number of distinct moves of `kind` on a DNA of length `n`.
///
/// Swap is `n(n-1)/2` for `n >= 2`; TwoOpt is `n(n-1)/2` for `n >= 3`;
/// Insertion is `n(n-1)` for `n >= 2`; everything else is `0`.
pub(crate) fn move_count(kind: MoveKind, n: usize) -> usize {
    match kind {
        MoveKind::Swap if n >= 2 => n * (n - 1) / 2,
        MoveKind::TwoOpt if n >= 3 => n * (n - 1) / 2,
        MoveKind::Insertion if n >= 2 => n * (n - 1),
        _ => 0,
    }
}

/// Maps `index in 0..move_count(kind, n)` to the `index`-th unordered pair
/// `(i, j)`, `i < j`, in row-major order. O(n) row walk, no allocation.
fn pair_at(n: usize, index: usize) -> (usize, usize) {
    let mut i = 0;
    let mut rest = index;
    let mut row = n - 1;
    while rest >= row {
        rest -= row;
        i += 1;
        row -= 1;
    }
    (i, i + 1 + rest)
}

/// Decodes a linear move index into a [`PermutationMove`].
///
/// This is a bijection from `0..move_count(kind, n)` onto the valid moves.
/// Swap and TwoOpt map to the unordered pairs `i < j`; Insertion maps the
/// index to `from = index / (n - 1)` and `to = (index % (n - 1))` shifted past
/// `from`. It never allocates.
///
/// The caller guarantees `index < move_count(kind, n)`.
pub(crate) fn decode_move(kind: MoveKind, n: usize, index: usize) -> PermutationMove {
    debug_assert!(index < move_count(kind, n), "move index out of range");
    match kind {
        MoveKind::Swap => {
            let (i, j) = pair_at(n, index);
            PermutationMove::Swap(i, j)
        }
        MoveKind::TwoOpt => {
            let (i, j) = pair_at(n, index);
            PermutationMove::Reverse(i, j)
        }
        MoveKind::Insertion => {
            let from = index / (n - 1);
            let r = index % (n - 1);
            let to = r + usize::from(r >= from);
            PermutationMove::Insert(from, to)
        }
    }
}

/// Draws one uniformly random move of `kind`, or `None` when none exists.
pub(crate) fn random_move<R: Rng>(
    kind: MoveKind,
    n: usize,
    rng: &mut R,
) -> Option<PermutationMove> {
    let count = move_count(kind, n);
    if count == 0 {
        None
    } else {
        Some(decode_move(kind, n, rng.random_range(0..count)))
    }
}

/// Applies `mv` to `dna` in place using whole-gene slice operations only.
pub(crate) fn apply_move<G>(dna: &mut [G], mv: PermutationMove) {
    match mv {
        PermutationMove::Swap(i, j) => dna.swap(i, j),
        PermutationMove::Reverse(i, j) => dna[i..=j].reverse(),
        PermutationMove::Insert(from, to) if from < to => dna[from..=to].rotate_left(1),
        PermutationMove::Insert(from, to) => dna[to..=from].rotate_right(1),
    }
}

/// Reverts a move previously applied with [`apply_move`].
pub(crate) fn undo_move<G>(dna: &mut [G], mv: PermutationMove) {
    match mv {
        PermutationMove::Insert(from, to) => apply_move(dna, PermutationMove::Insert(to, from)),
        // Swap and Reverse are self-inverse.
        other => apply_move(dna, other),
    }
}

/// Signed improvement of `candidate` over `current`: positive means better.
///
/// `Minimization` and `FixedFitness` give `current - candidate`,
/// `Maximization` gives `candidate - current`. NaN propagates, so a NaN
/// comparison is never `> 0.0`. This is the only place permutation operators
/// decide direction.
pub(crate) fn gain(problem_solving: ProblemSolving, current: f64, candidate: f64) -> f64 {
    match problem_solving {
        ProblemSolving::Minimization | ProblemSolving::FixedFitness => current - candidate,
        ProblemSolving::Maximization => candidate - current,
    }
}

/// Greatest common divisor (Euclid).
fn gcd(mut a: usize, mut b: usize) -> usize {
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}

/// Yields every index in `0..size` exactly once in a pseudo-random order,
/// without allocating.
///
/// It starts at a random index and steps by a random stride coprime with
/// `size`, wrapping around. All randomness is drawn once, at construction.
pub(crate) struct ScanOrder {
    size: usize,
    stride: usize,
    next: usize,
    remaining: usize,
}

impl ScanOrder {
    /// Builds a scan order over `0..size` drawing start and stride from `rng`.
    pub(crate) fn new<R: Rng>(size: usize, rng: &mut R) -> Self {
        if size <= 1 {
            return Self {
                size,
                stride: 1,
                next: 0,
                remaining: size,
            };
        }
        let next = rng.random_range(0..size);
        let mut stride = rng.random_range(1..size);
        // `1` is always coprime, so this terminates within `size` steps.
        while gcd(stride, size) != 1 {
            stride = if stride + 1 < size { stride + 1 } else { 1 };
        }
        Self {
            size,
            stride,
            next,
            remaining: size,
        }
    }
}

impl Iterator for ScanOrder {
    type Item = usize;

    fn next(&mut self) -> Option<usize> {
        if self.remaining == 0 {
            return None;
        }
        self.remaining -= 1;
        let current = self.next;
        // (current + stride) % size without overflowing.
        let room = self.size - current;
        self.next = if self.stride >= room {
            self.stride - room
        } else {
            current + self.stride
        };
        Some(current)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.remaining, Some(self.remaining))
    }
}

/// The move kinds a neighbourhood explores on a DNA of length `n`.
///
/// Empty when `n < 2`; TwoOpt is empty when `n < 3`; `Mixed` gives
/// `[Swap, Insertion, TwoOpt]`, or `[Swap, Insertion]` when `n < 3`.
pub(crate) fn kinds_for(neighbourhood: PermutationNeighbourhood, n: usize) -> &'static [MoveKind] {
    if n < 2 {
        return &[];
    }
    match neighbourhood {
        PermutationNeighbourhood::Swap => &[MoveKind::Swap],
        PermutationNeighbourhood::Insertion => &[MoveKind::Insertion],
        PermutationNeighbourhood::TwoOpt => {
            if n < 3 {
                &[]
            } else {
                &[MoveKind::TwoOpt]
            }
        }
        PermutationNeighbourhood::Mixed => {
            if n < 3 {
                &[MoveKind::Swap, MoveKind::Insertion]
            } else {
                &[MoveKind::Swap, MoveKind::Insertion, MoveKind::TwoOpt]
            }
        }
    }
}

/// Optional O(1) move-delta hook for permutation local search.
///
/// A hook lets an operator score a [`PermutationMove`] without applying it and
/// without calling the full fitness function. Attach one with
/// [`PermutationHillClimbing::with_delta`](super::PermutationHillClimbing::with_delta)
/// or [`SimulatedAnnealing::with_delta`](super::SimulatedAnnealing::with_delta).
/// Any `Fn(&[G], PermutationMove) -> Option<f64> + Send + Sync` closure is a
/// hook.
///
/// # Contract
///
/// - `dna` is the **current** DNA, before the move is applied. The move
///   semantics are exactly those documented on [`PermutationMove`].
/// - Return `Some(new_fitness - old_fitness)`, in the same units and with the
///   same sign as the fitness function. The operator applies the
///   `Minimization` / `Maximization` direction itself, so a hook never reasons
///   about it.
/// - Return `None` to say "evaluate this move fully": the operator applies the
///   move and calls the fitness function.
/// - The hook knows only the raw objective. While
///   [`LocalSearchContext::penalties_active`] is `true` the fitness function is
///   penalised, so the hook is never called and every move is fully evaluated.
/// - After any call that used the hook, the operator evaluates the final DNA
///   once with the fitness function, stores that value, and restores the start
///   DNA when the result is not strictly better than the start. A wrong hook
///   therefore costs search quality, never a stale or worse stored fitness.
/// - A `NaN` or infinite delta is never accepted.
/// - Only calls that return `Some` are counted, in
///   `LocalSearchStats::delta_evaluations`; a `None` is followed by a full
///   evaluation counted in `LocalSearchStats::evaluations`, so a move is never
///   counted twice.
/// - A panicking hook propagates like a panicking fitness function; it is not
///   caught.
///
/// # Examples
///
/// ```rust
/// use genetic_algorithms::genotypes::UniqueGenotype;
/// use genetic_algorithms::operations::{
///     PermutationHillClimbing, PermutationHillClimbingConfig, PermutationMove,
/// };
/// use std::sync::Arc;
///
/// // Tour length is not cheap for Swap or Insert, so the hook answers only
/// // for `Reverse` and returns `None` otherwise.
/// let hook = |_dna: &[UniqueGenotype<i32>], mv: PermutationMove| match mv {
///     PermutationMove::Reverse(_, _) => Some(0.0),
///     _ => None,
/// };
/// let operator = PermutationHillClimbing::<UniqueGenotype<i32>>::new(
///     PermutationHillClimbingConfig::default(),
/// )
/// .with_delta(Arc::new(hook));
/// assert!(operator.has_delta());
/// ```
pub trait MoveDelta<G>: Send + Sync {
    /// Returns `new_fitness - old_fitness` for `mv` applied to `dna`, or `None`
    /// to request a full evaluation of that move.
    fn delta(&self, dna: &[G], mv: PermutationMove) -> Option<f64>;
}

impl<G, F> MoveDelta<G> for F
where
    F: Fn(&[G], PermutationMove) -> Option<f64> + Send + Sync,
{
    fn delta(&self, dna: &[G], mv: PermutationMove) -> Option<f64> {
        self(dna, mv)
    }
}

/// The result of evaluating one move.
pub(crate) struct MoveEvaluation {
    /// Fitness the DNA would have after the move.
    pub(crate) candidate: f64,
    /// `true` when the move was applied to the individual (full evaluation);
    /// `false` when the hook produced `candidate` and the DNA is unchanged.
    pub(crate) applied: bool,
}

/// Scores `mv` for the individual.
///
/// With a hook that is usable (`!ctx.penalties_active()`) and answers `Some`,
/// the move is **not** applied: the candidate is `current + delta` and the
/// call is counted with `ctx.count_delta_evaluations(1)`. Otherwise the move
/// is applied and the fitness function is called.
///
/// The caller keeps an applied move on acceptance and calls [`undo_move`] on
/// rejection. After a delta evaluation the caller applies the move itself on
/// acceptance and does nothing on rejection.
pub(crate) fn evaluate_move<U: LinearChromosome>(
    individual: &mut U,
    mv: PermutationMove,
    current: f64,
    fitness_fn: &(dyn Fn(&[U::Gene]) -> f64 + Sync),
    hook: Option<&dyn MoveDelta<U::Gene>>,
    ctx: &mut LocalSearchContext<'_>,
) -> MoveEvaluation {
    if let Some(hook) = hook {
        if !ctx.penalties_active() {
            if let Some(delta) = hook.delta(individual.dna(), mv) {
                ctx.count_delta_evaluations(1);
                return MoveEvaluation {
                    candidate: current + delta,
                    applied: false,
                };
            }
        }
    }
    apply_move(individual.dna_mut(), mv);
    MoveEvaluation {
        candidate: fitness_fn(individual.dna()),
        applied: true,
    }
}

/// `true` when a hook is attached and usable for this call.
pub(crate) fn hook_usable<G>(
    hook: Option<&dyn MoveDelta<G>>,
    ctx: &LocalSearchContext<'_>,
) -> bool {
    hook.is_some() && !ctx.penalties_active()
}

/// Final step after a call that used delta evaluations (D-03).
///
/// Evaluates the final DNA once with the real fitness function and stores that
/// value. When it is not strictly better than the start, the start DNA and
/// fitness are restored. Returns `true` when the start was restored, so the
/// caller can report zero improvements.
pub(crate) fn finish_after_delta<U: LinearChromosome>(
    individual: &mut U,
    fitness_fn: &(dyn Fn(&[U::Gene]) -> f64 + Sync),
    ctx: &LocalSearchContext<'_>,
    start_dna: &[U::Gene],
    start_fitness: f64,
) -> bool {
    let verified = fitness_fn(individual.dna());
    if ctx.is_better(verified, start_fitness) {
        individual.set_fitness(verified);
        false
    } else {
        individual.dna_mut().clone_from_slice(start_dna);
        individual.set_fitness(start_fitness);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::make_rng_stream;
    use std::collections::HashSet;

    const KINDS: [MoveKind; 3] = [MoveKind::Swap, MoveKind::Insertion, MoveKind::TwoOpt];

    fn is_valid(kind: MoveKind, n: usize, mv: PermutationMove) -> bool {
        match (kind, mv) {
            (MoveKind::Swap, PermutationMove::Swap(i, j)) => i < j && j < n,
            (MoveKind::TwoOpt, PermutationMove::Reverse(i, j)) => i < j && j < n,
            (MoveKind::Insertion, PermutationMove::Insert(a, b)) => a != b && a < n && b < n,
            _ => false,
        }
    }

    #[test]
    fn decode_covers_each_valid_move_exactly_once() {
        for kind in KINDS {
            for n in 0..=7 {
                let count = move_count(kind, n);
                let mut seen = HashSet::new();
                for index in 0..count {
                    let mv = decode_move(kind, n, index);
                    assert!(is_valid(kind, n, mv), "{kind:?} n={n} idx={index}: {mv:?}");
                    assert!(
                        seen.insert(format!("{mv:?}")),
                        "{kind:?} n={n}: duplicate {mv:?}"
                    );
                }
                assert_eq!(seen.len(), count);
            }
        }
    }

    #[test]
    fn move_counts_match_the_formulas() {
        assert_eq!(move_count(MoveKind::Swap, 0), 0);
        assert_eq!(move_count(MoveKind::Swap, 1), 0);
        assert_eq!(move_count(MoveKind::Swap, 5), 10);
        assert_eq!(move_count(MoveKind::TwoOpt, 2), 0);
        assert_eq!(move_count(MoveKind::TwoOpt, 3), 3);
        assert_eq!(move_count(MoveKind::Insertion, 2), 2);
        assert_eq!(move_count(MoveKind::Insertion, 5), 20);
    }

    #[test]
    fn apply_then_undo_restores_the_slice() {
        for kind in KINDS {
            for n in 0..=7 {
                for index in 0..move_count(kind, n) {
                    let mv = decode_move(kind, n, index);
                    let original: Vec<usize> = (0..n).collect();
                    let mut dna = original.clone();
                    apply_move(&mut dna, mv);
                    let mut sorted = dna.clone();
                    sorted.sort();
                    assert_eq!(sorted, original, "{mv:?} must keep a permutation");
                    undo_move(&mut dna, mv);
                    assert_eq!(dna, original, "{mv:?} must be undone exactly");
                }
            }
        }
    }

    #[test]
    fn move_semantics_are_pinned() {
        let mut dna = vec![0, 1, 2, 3, 4];
        apply_move(&mut dna, PermutationMove::Swap(1, 3));
        assert_eq!(dna, vec![0, 3, 2, 1, 4]);

        let mut dna = vec![0, 1, 2, 3, 4];
        apply_move(&mut dna, PermutationMove::Reverse(1, 3));
        assert_eq!(dna, vec![0, 3, 2, 1, 4]);

        let mut dna = vec![0, 1, 2, 3, 4];
        apply_move(&mut dna, PermutationMove::Insert(1, 3));
        assert_eq!(dna, vec![0, 2, 3, 1, 4], "gene 1 must end at index 3");

        let mut dna = vec![0, 1, 2, 3, 4];
        apply_move(&mut dna, PermutationMove::Insert(3, 1));
        assert_eq!(dna, vec![0, 3, 1, 2, 4], "gene 3 must end at index 1");
    }

    #[test]
    fn scan_order_visits_each_index_exactly_once() {
        for seed in [1u64, 2, 3, 99] {
            for size in 0..=50 {
                let mut rng = make_rng_stream(Some(seed), 0, size as u64);
                let order: Vec<usize> = ScanOrder::new(size, &mut rng).collect();
                assert_eq!(order.len(), size, "seed {seed} size {size}");
                let mut sorted = order.clone();
                sorted.sort();
                assert_eq!(
                    sorted,
                    (0..size).collect::<Vec<_>>(),
                    "seed {seed} size {size}"
                );
            }
        }
    }

    #[test]
    fn gain_truth_table() {
        use ProblemSolving::*;
        assert_eq!(gain(Minimization, 10.0, 7.0), 3.0);
        assert_eq!(gain(Minimization, 7.0, 10.0), -3.0);
        assert_eq!(gain(Maximization, 7.0, 10.0), 3.0);
        assert_eq!(gain(Maximization, 10.0, 7.0), -3.0);
        assert_eq!(gain(FixedFitness, 10.0, 7.0), 3.0);
        assert_eq!(gain(FixedFitness, 7.0, 10.0), -3.0);
        for ps in [Minimization, Maximization, FixedFitness] {
            let g = gain(ps, 1.0, f64::NAN);
            assert!(g.is_nan(), "{ps:?}: NaN candidate must propagate");
        }
    }

    #[test]
    fn kinds_for_handles_tiny_n() {
        use PermutationNeighbourhood::*;
        for neighbourhood in [Swap, Insertion, TwoOpt, Mixed] {
            assert!(kinds_for(neighbourhood, 0).is_empty());
            assert!(kinds_for(neighbourhood, 1).is_empty());
        }
        assert!(kinds_for(TwoOpt, 2).is_empty());
        assert_eq!(kinds_for(Swap, 2), &[MoveKind::Swap]);
        assert_eq!(kinds_for(Mixed, 2), &[MoveKind::Swap, MoveKind::Insertion]);
        assert_eq!(kinds_for(Mixed, 3).len(), 3);
        assert_eq!(kinds_for(TwoOpt, 3), &[MoveKind::TwoOpt]);
    }

    #[test]
    fn random_move_is_none_when_no_move_exists() {
        let mut rng = make_rng_stream(Some(5), 0, 0);
        assert_eq!(random_move(MoveKind::Swap, 1, &mut rng), None);
        assert_eq!(random_move(MoveKind::TwoOpt, 2, &mut rng), None);
        let mv = random_move(MoveKind::Insertion, 4, &mut rng).expect("a move exists");
        assert!(is_valid(MoveKind::Insertion, 4, mv));
    }
}
