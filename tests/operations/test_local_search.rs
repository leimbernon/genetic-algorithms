//! Tests for `LocalSearchContext` and the `ChromosomeLocalSearch` contract.

use genetic_algorithms::chromosomes::{Range, UniqueChromosome};
use genetic_algorithms::configuration::ProblemSolving;
use genetic_algorithms::operations::LocalSearchContext;
use genetic_algorithms::rng;
use genetic_algorithms::traits::ChromosomeLocalSearch;
use std::sync::Arc;
use std::time::{Duration, Instant};

fn context<'a>(
    rng: &'a mut rand::rngs::SmallRng,
    deadline: Option<Instant>,
    problem_solving: ProblemSolving,
) -> LocalSearchContext<'a> {
    LocalSearchContext::new(rng, 0, deadline, problem_solving)
}

#[test]
fn context_is_better_follows_direction() {
    let mut r = rng::make_rng();

    let min = context(&mut r, None, ProblemSolving::Minimization);
    assert!(min.is_better(1.0, 2.0));
    assert!(!min.is_better(2.0, 1.0));
    assert!(
        !min.is_better(2.0, 2.0),
        "equal values are not an improvement"
    );

    let mut r = rng::make_rng();
    let max = context(&mut r, None, ProblemSolving::Maximization);
    assert!(max.is_better(2.0, 1.0));
    assert!(!max.is_better(1.0, 2.0));
    assert!(!max.is_better(2.0, 2.0));

    // FixedFitness is treated as minimisation: the context has no target value.
    let mut r = rng::make_rng();
    let fixed = context(&mut r, None, ProblemSolving::FixedFitness);
    assert!(fixed.is_better(1.0, 2.0));
    assert!(!fixed.is_better(2.0, 1.0));
    assert!(!fixed.is_better(2.0, 2.0));

    for problem_solving in [
        ProblemSolving::Minimization,
        ProblemSolving::Maximization,
        ProblemSolving::FixedFitness,
    ] {
        let mut r = rng::make_rng();
        let ctx = context(&mut r, None, problem_solving);
        assert!(
            !ctx.is_better(f64::NAN, 1.0),
            "{problem_solving:?}: NaN candidate"
        );
        assert!(
            !ctx.is_better(1.0, f64::NAN),
            "{problem_solving:?}: NaN current"
        );
        assert!(
            !ctx.is_better(f64::NAN, f64::NAN),
            "{problem_solving:?}: both NaN"
        );
    }
}

#[test]
fn context_expired() {
    let mut r = rng::make_rng();
    let no_deadline = context(&mut r, None, ProblemSolving::Minimization);
    assert!(!no_deadline.expired());

    let mut r = rng::make_rng();
    let reached = context(&mut r, Some(Instant::now()), ProblemSolving::Minimization);
    assert!(reached.expired());

    let mut r = rng::make_rng();
    let ahead = Instant::now() + Duration::from_secs(3600);
    let future = context(&mut r, Some(ahead), ProblemSolving::Minimization);
    assert!(!future.expired());
}

#[test]
fn contract_types_are_object_safe_and_send_sync() {
    fn assert_send_sync<T: Send + Sync + ?Sized>() {}

    assert_send_sync::<dyn ChromosomeLocalSearch<UniqueChromosome<i32>>>();
    assert_send_sync::<Arc<dyn ChromosomeLocalSearch<Range<f64>>>>();
}
