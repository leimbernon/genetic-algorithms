//! Tests for `LocalSearchContext` and the `ChromosomeLocalSearch` contract.

use genetic_algorithms::chromosomes::{Range, UniqueChromosome};
use genetic_algorithms::configuration::ProblemSolving;
use genetic_algorithms::error::GaError;
use genetic_algorithms::ga::Ga;
use genetic_algorithms::genotypes::UniqueGenotype;
use genetic_algorithms::initializers::unique_random_initialization;
use genetic_algorithms::operations::{
    Crossover, LocalSearchContext, Mutation, Selection, Survivor,
};
use genetic_algorithms::rng;
use genetic_algorithms::traits::{
    ChromosomeLocalSearch, ChromosomeT, ConfigurationT, CrossoverConfig, LinearChromosome,
    MutationConfig, SelectionConfig, StoppingConfig,
};
use rand::Rng;
use std::sync::atomic::{AtomicUsize, Ordering};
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

type Perm = UniqueChromosome<i32>;
type PermGene = UniqueGenotype<i32>;

/// Number of positions whose value differs from the index; 0 is the identity.
fn misplaced(dna: &[PermGene]) -> f64 {
    dna.iter()
        .enumerate()
        .filter(|(i, g)| g.value != *i as i32)
        .count() as f64
}

/// Tries one random swap drawn from `ctx.rng`, keeps it when it is better, and
/// records how often it was called and the highest generation it saw.
#[derive(Default)]
struct CountingSwap {
    calls: AtomicUsize,
    max_generation: AtomicUsize,
}

impl ChromosomeLocalSearch<Perm> for CountingSwap {
    fn improve(
        &self,
        individual: &mut Perm,
        fitness_fn: &(dyn Fn(&[PermGene]) -> f64 + Sync),
        ctx: &mut LocalSearchContext<'_>,
    ) -> Result<usize, GaError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.max_generation
            .fetch_max(ctx.generation, Ordering::SeqCst);
        let n = individual.dna().len();
        let before = fitness_fn(individual.dna());
        let a = ctx.rng.random_range(0..n);
        let b = ctx.rng.random_range(0..n);
        individual.dna_mut().swap(a, b);
        let after = fitness_fn(individual.dna());
        if ctx.is_better(after, before) {
            individual.set_fitness(after);
            Ok(1)
        } else {
            individual.dna_mut().swap(a, b);
            individual.set_fitness(before);
            Ok(0)
        }
    }
}

fn permutation_ga() -> Ga<Perm> {
    let alphabet: Vec<i32> = (0..8).collect();
    Ga::new()
        .with_population_size(20)
        .with_max_generations(5)
        .with_problem_solving(ProblemSolving::Minimization)
        .with_selection_method(Selection::Tournament)
        .with_crossover_method(Crossover::Order)
        .with_mutation_method(Mutation::Swap)
        .with_survivor_method(Survivor::Fitness)
        .with_initialization_fn(move |_n, _| unique_random_initialization(&alphabet))
        .with_fitness_fn(misplaced)
}

#[test]
fn contract_custom_operator_runs_end_to_end() {
    let operator = Arc::new(CountingSwap::default());
    let mut ga = permutation_ga()
        .with_local_search_operator(operator.clone())
        .build()
        .expect("GA build should succeed");

    let population = ga.run().expect("GA run should succeed");

    assert!(
        operator.calls.load(Ordering::SeqCst) > 0,
        "operator never called"
    );
    assert_eq!(operator.max_generation.load(Ordering::SeqCst), 4);
    for chromosome in &population.chromosomes {
        let mut values: Vec<i32> = chromosome.dna().iter().map(|g| g.value).collect();
        values.sort();
        assert_eq!(values, (0..8).collect::<Vec<i32>>());
        assert_eq!(chromosome.fitness(), misplaced(chromosome.dna()));
    }
}
