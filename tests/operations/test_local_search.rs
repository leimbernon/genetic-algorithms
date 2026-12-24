//! Tests for `LocalSearchContext` and the `ChromosomeLocalSearch` contract.

use genetic_algorithms::chromosomes::{Range, UniqueChromosome};
use genetic_algorithms::configuration::{LocalSearchConfiguration, ProblemSolving};
use genetic_algorithms::error::GaError;
use genetic_algorithms::ga::{Ga, TerminationCause};
use genetic_algorithms::genotypes::{Range as RangeGene, UniqueGenotype};
use genetic_algorithms::initializers::unique_random_initialization;
use genetic_algorithms::operations::{
    Crossover, HillClimbingConfig, LegacyLocalSearch, LocalSearch, LocalSearchApplicationStrategy,
    LocalSearchContext, MoveDelta, Mutation, PermutationHillClimbing,
    PermutationHillClimbingConfig, PermutationMove, PermutationNeighbourhood, Selection,
    SimulatedAnnealing, SimulatedAnnealingConfig, Survivor,
};
use genetic_algorithms::rng;
use genetic_algorithms::traits::{
    ChromosomeLocalSearch, ChromosomeT, ConfigurationT, CrossoverConfig, LinearChromosome,
    LocalSearchConfig, MutationConfig, SelectionConfig, StoppingConfig,
};
use rand::Rng;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

#[cfg(feature = "parallel")]
use rayon::iter::{IntoParallelIterator, ParallelIterator};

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
    // Seeded because a run that reaches the optimum stops early, before generation 4.
    // Unseeded, that happened in about 1 run in 200.
    let mut ga = permutation_ga()
        .with_rng_seed(42)
        .with_local_search_operator(operator.clone())
        .with_local_search_configuration(LocalSearchConfiguration::default())
        .build()
        .expect("GA build should succeed");

    let population = ga.run().expect("GA run should succeed");

    assert!(
        operator.calls.load(Ordering::SeqCst) > 0,
        "operator never called"
    );
    // With default AllOffspring strategy and 5 generations, operator should be called in generation 4 (0-indexed)
    assert_eq!(operator.max_generation.load(Ordering::SeqCst), 4);
    for chromosome in &population.chromosomes {
        let mut values: Vec<i32> = chromosome.dna().iter().map(|g| g.value).collect();
        values.sort();
        assert_eq!(values, (0..8).collect::<Vec<i32>>());
        assert_eq!(chromosome.fitness(), misplaced(chromosome.dna()));
    }
}

#[test]
fn contract_runs_under_every_strategy() {
    // Each run draws from its own per-run streams, so tests running beside this one cannot change its draws.
    let cases = [
        LocalSearchApplicationStrategy::AllOffspring,
        LocalSearchApplicationStrategy::BestN { n: 3 },
        LocalSearchApplicationStrategy::Probabilistic { probability: 0.5 },
        LocalSearchApplicationStrategy::EveryNGenerations { interval: 2 },
    ];
    for strategy in cases {
        let operator = Arc::new(CountingSwap::default());
        let mut ga = permutation_ga()
            .with_local_search_operator(operator.clone())
            .with_local_search_configuration(LocalSearchConfiguration {
                application_strategy: strategy,
                ..Default::default()
            })
            .with_rng_seed(42)
            .build()
            .expect("GA build should succeed");

        ga.run().expect("GA run should succeed");

        let calls = operator.calls.load(Ordering::SeqCst);
        assert!(calls > 0, "{strategy:?}: operator never called");
        match strategy {
            // Three candidates in each of the five generations.
            LocalSearchApplicationStrategy::BestN { n } => assert_eq!(calls, n * 5),
            // Generations 1 and 3 apply; the highest index seen is 3.
            LocalSearchApplicationStrategy::EveryNGenerations { .. } => {
                assert_eq!(operator.max_generation.load(Ordering::SeqCst), 3)
            }
            _ => {}
        }
    }
}

#[test]
fn contract_operator_beats_enum_in_both_call_orders() {
    // The built-in HillClimbing rejects permutation chromosomes with an error, so
    // a successful run in which the custom operator was called shows it took
    // precedence over the enum.
    let operator = Arc::new(CountingSwap::default());
    let mut ga = permutation_ga()
        .with_local_search(LocalSearch::HillClimbing)
        .with_local_search_operator(operator.clone())
        .build()
        .expect("GA build should succeed");
    ga.run().expect("operator registered last must win");
    assert!(operator.calls.load(Ordering::SeqCst) > 0);

    let operator = Arc::new(CountingSwap::default());
    let mut ga = permutation_ga()
        .with_local_search_operator(operator.clone())
        .with_local_search(LocalSearch::HillClimbing)
        .build()
        .expect("GA build should succeed");
    ga.run().expect("operator registered first must win");
    assert!(operator.calls.load(Ordering::SeqCst) > 0);
}

#[test]
fn contract_last_registered_operator_wins() {
    let first = Arc::new(CountingSwap::default());
    let second = Arc::new(CountingSwap::default());
    let mut ga = permutation_ga()
        .with_local_search_operator(first.clone())
        .with_local_search_operator(second.clone())
        .build()
        .expect("GA build should succeed");

    ga.run().expect("GA run should succeed");

    assert_eq!(first.calls.load(Ordering::SeqCst), 0);
    assert!(second.calls.load(Ordering::SeqCst) > 0);
}

#[test]
fn contract_enum_and_legacy_adapters_run() {
    type Sphere = Range<f64>;
    let sphere = |dna: &[RangeGene<f64>]| dna.iter().map(|g| g.value * g.value).sum::<f64>();
    let climbing = HillClimbingConfig {
        step_size: 0.5,
        max_iterations: 200,
    };
    let operators: Vec<(&str, Box<dyn ChromosomeLocalSearch<Sphere>>)> = vec![
        ("LocalSearch", Box::new(LocalSearch::HillClimbing)),
        ("HillClimbingConfig", Box::new(climbing)),
        ("LegacyLocalSearch", Box::new(LegacyLocalSearch(climbing))),
    ];

    for (name, operator) in operators {
        let genes: Vec<RangeGene<f64>> = (0..4)
            .map(|i| RangeGene::new(i, vec![(-5.12, 5.12)], 3.0))
            .collect();
        let mut individual = Sphere::new();
        individual.set_dna(std::borrow::Cow::Owned(genes));
        individual.set_fitness(sphere(individual.dna()));
        let start = individual.fitness();

        let mut r = rng::make_rng();
        let mut ctx = context(&mut r, None, ProblemSolving::Minimization);
        let improvements = operator
            .improve(&mut individual, &sphere, &mut ctx)
            .unwrap_or_else(|e| panic!("{name}: {e}"));

        assert!(improvements > 0, "{name}: no improvement");
        assert!(individual.fitness() < start, "{name}: fitness did not drop");
        assert_eq!(individual.fitness(), sphere(individual.dna()), "{name}");
    }
}

// ---------------------------------------------------------------------------
// Phase 87-04: guarantees of the step
// ---------------------------------------------------------------------------

/// Counts its calls and leaves the individual exactly as it was.
#[derive(Default)]
struct CountingIdle {
    calls: AtomicUsize,
}

impl<U: LinearChromosome> ChromosomeLocalSearch<U> for CountingIdle {
    fn improve(
        &self,
        _individual: &mut U,
        _fitness_fn: &(dyn Fn(&[U::Gene]) -> f64 + Sync),
        _ctx: &mut LocalSearchContext<'_>,
    ) -> Result<usize, GaError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        Ok(0)
    }
}

#[test]
fn guard_noop_operator_under_both_run_loops() {
    use crate::structures::{Gene, MultiCaseChromosome};

    // run(): Range<f64>, whose engine fitness is the fitness function.
    let sphere = |dna: &[RangeGene<f64>]| dna.iter().map(|g| g.value * g.value).sum::<f64>();
    let alleles = vec![RangeGene::new(0, vec![(-5.12_f64, 5.12_f64)], 0.0)];
    let operator = Arc::new(CountingIdle::default());
    let mut ga = Ga::<Range<f64>>::new()
        .with_population_size(20)
        .with_chromosome_length(genetic_algorithms::ChromosomeLength::Fixed(4))
        .with_max_generations(4)
        .with_problem_solving(ProblemSolving::Minimization)
        .with_selection_method(Selection::Tournament)
        .with_crossover_method(Crossover::Uniform)
        .with_mutation_method(Mutation::Swap)
        .with_survivor_method(Survivor::Fitness)
        .with_alleles(alleles)
        .with_initialization_fn(
            genetic_algorithms::initializers::range_random_initialization::<f64>,
        )
        .with_fitness_fn(sphere)
        .with_local_search_operator(operator.clone())
        .build()
        .expect("GA build should succeed");
    ga.run()
        .expect("a no-op operator must be accepted by run()");
    assert!(operator.calls.load(Ordering::SeqCst) > 0);

    // run_lexicase(): the chromosome computes its own fitness (the mean of its gene
    // ids) and the fitness function always returns 0.0, so the two disagree.
    let operator = Arc::new(CountingIdle::default());
    let alleles: Vec<Gene> = (1..=8).map(|id| Gene { id }).collect();
    let mut ga = Ga::<MultiCaseChromosome>::new()
        .with_rng_seed(42)
        .with_selection_method(Selection::Lexicase)
        .with_number_of_couples(10)
        .with_population_size(20)
        .with_chromosome_length(genetic_algorithms::ChromosomeLength::Fixed(4))
        .with_alleles(alleles)
        .with_max_generations(4)
        .with_fitness_fn(|_dna: &[Gene]| 0.0)
        .with_initialization_fn(
            genetic_algorithms::initializers::generic_random_initialization::<MultiCaseChromosome>,
        )
        .with_local_search_operator(operator.clone())
        .build()
        .expect("GA build should succeed");
    ga.run_lexicase()
        .expect("a no-op operator must be accepted by run_lexicase()");
    assert!(operator.calls.load(Ordering::SeqCst) > 0);
}

#[test]
fn guard_zero_duration_makes_no_calls() {
    let operator = Arc::new(CountingSwap::default());
    // Seeded so the first generation does not reach the optimum, which would end the run
    // with `FitnessTargetReached` instead of the time limit.
    let mut ga = permutation_ga()
        .with_rng_seed(42)
        .with_max_duration_secs(0.0)
        .with_local_search_operator(operator.clone())
        .build()
        .expect("GA build should succeed");

    ga.run().expect("a spent time limit is a normal stop");

    assert_eq!(operator.calls.load(Ordering::SeqCst), 0);
    assert_eq!(ga.termination_cause, TerminationCause::TimeLimitReached);
}

/// Records whether the context it was given carried a deadline.
#[derive(Default)]
struct DeadlineProbe {
    saw_deadline: AtomicBool,
    saw_no_deadline: AtomicBool,
}

impl ChromosomeLocalSearch<Perm> for DeadlineProbe {
    fn improve(
        &self,
        _individual: &mut Perm,
        _fitness_fn: &(dyn Fn(&[PermGene]) -> f64 + Sync),
        ctx: &mut LocalSearchContext<'_>,
    ) -> Result<usize, GaError> {
        if ctx.deadline.is_some() {
            self.saw_deadline.store(true, Ordering::SeqCst);
        } else {
            self.saw_no_deadline.store(true, Ordering::SeqCst);
        }
        Ok(0)
    }
}

#[test]
fn guard_operator_sees_deadline() {
    let limited = Arc::new(DeadlineProbe::default());
    let mut ga = permutation_ga()
        .with_max_duration_secs(3600.0)
        .with_local_search_operator(limited.clone())
        .build()
        .expect("GA build should succeed");
    ga.run().expect("GA run should succeed");
    assert!(limited.saw_deadline.load(Ordering::SeqCst));
    assert!(!limited.saw_no_deadline.load(Ordering::SeqCst));

    let unlimited = Arc::new(DeadlineProbe::default());
    let mut ga = permutation_ga()
        .with_local_search_operator(unlimited.clone())
        .build()
        .expect("GA build should succeed");
    ga.run().expect("GA run should succeed");
    assert!(unlimited.saw_no_deadline.load(Ordering::SeqCst));
    assert!(!unlimited.saw_deadline.load(Ordering::SeqCst));
}

// ---------------------------------------------------------------------------
// Phase 87-06: HillClimbingConfig context-aware operator tests
// ---------------------------------------------------------------------------

fn sphere_fitness(dna: &[genetic_algorithms::genotypes::Range<f64>]) -> f64 {
    dna.iter().map(|g| g.value() * g.value()).sum()
}

fn negated_sphere_fitness(dna: &[genetic_algorithms::genotypes::Range<f64>]) -> f64 {
    -sphere_fitness(dna)
}

fn sphere_fitness_f32(dna: &[genetic_algorithms::genotypes::Range<f32>]) -> f64 {
    dna.iter()
        .map(|g| (g.value() as f64) * (g.value() as f64))
        .sum()
}

fn negated_sphere_fitness_f32(dna: &[genetic_algorithms::genotypes::Range<f32>]) -> f64 {
    -sphere_fitness_f32(dna)
}

#[test]
fn hill_climbing_improves_in_both_directions() {
    // Minimization with f64
    let genes: Vec<genetic_algorithms::genotypes::Range<f64>> = (0..4)
        .map(|i| genetic_algorithms::genotypes::Range::new(i, vec![(-10.0, 10.0)], 8.0))
        .collect();
    let mut chromo = genetic_algorithms::chromosomes::Range::<f64>::new();
    chromo.set_dna(std::borrow::Cow::Owned(genes));
    chromo.set_fitness(sphere_fitness(chromo.dna()));
    let start_fitness = chromo.fitness();

    let config = HillClimbingConfig {
        step_size: 0.5,
        max_iterations: 200,
    };
    let mut r = genetic_algorithms::rng::make_rng();
    let mut ctx = LocalSearchContext::new(&mut r, 0, None, ProblemSolving::Minimization);
    let improvements = config
        .improve(&mut chromo, &sphere_fitness, &mut ctx)
        .unwrap();
    assert!(improvements > 0, "expected improvements in minimization");
    assert!(
        chromo.fitness() < start_fitness,
        "fitness should decrease (minimization)"
    );

    // Maximization with f64 (negated sphere)
    let genes: Vec<genetic_algorithms::genotypes::Range<f64>> = (0..4)
        .map(|i| genetic_algorithms::genotypes::Range::new(i, vec![(-10.0, 10.0)], 8.0))
        .collect();
    let mut chromo = genetic_algorithms::chromosomes::Range::<f64>::new();
    chromo.set_dna(std::borrow::Cow::Owned(genes));
    chromo.set_fitness(negated_sphere_fitness(chromo.dna()));
    let start_fitness = chromo.fitness();

    let mut r = genetic_algorithms::rng::make_rng();
    let mut ctx = LocalSearchContext::new(&mut r, 0, None, ProblemSolving::Maximization);
    let improvements = config
        .improve(&mut chromo, &negated_sphere_fitness, &mut ctx)
        .unwrap();
    assert!(improvements > 0, "expected improvements in maximization");
    assert!(
        chromo.fitness() > start_fitness,
        "fitness should increase (maximization)"
    );

    // Minimization with f32
    let genes: Vec<genetic_algorithms::genotypes::Range<f32>> = (0..4)
        .map(|i| genetic_algorithms::genotypes::Range::new(i, vec![(-10.0, 10.0)], 8.0))
        .collect();
    let mut chromo = genetic_algorithms::chromosomes::Range::<f32>::new();
    chromo.set_dna(std::borrow::Cow::Owned(genes));
    chromo.set_fitness(sphere_fitness_f32(chromo.dna()));
    let start_fitness = chromo.fitness();

    let mut r = genetic_algorithms::rng::make_rng();
    let mut ctx = LocalSearchContext::new(&mut r, 0, None, ProblemSolving::Minimization);
    let improvements = config
        .improve(&mut chromo, &sphere_fitness_f32, &mut ctx)
        .unwrap();
    assert!(
        improvements > 0,
        "expected improvements in f32 minimization"
    );
    assert!(
        chromo.fitness() < start_fitness,
        "fitness should decrease (f32 minimization)"
    );

    // Maximization with f32 (negated sphere)
    let genes: Vec<genetic_algorithms::genotypes::Range<f32>> = (0..4)
        .map(|i| genetic_algorithms::genotypes::Range::new(i, vec![(-10.0, 10.0)], 8.0))
        .collect();
    let mut chromo = genetic_algorithms::chromosomes::Range::<f32>::new();
    chromo.set_dna(std::borrow::Cow::Owned(genes));
    chromo.set_fitness(negated_sphere_fitness_f32(chromo.dna()));
    let start_fitness = chromo.fitness();

    let mut r = genetic_algorithms::rng::make_rng();
    let mut ctx = LocalSearchContext::new(&mut r, 0, None, ProblemSolving::Maximization);
    let improvements = config
        .improve(&mut chromo, &negated_sphere_fitness_f32, &mut ctx)
        .unwrap();
    assert!(
        improvements > 0,
        "expected improvements in f32 maximization"
    );
    assert!(
        chromo.fitness() > start_fitness,
        "fitness should increase (f32 maximization)"
    );
}

#[test]
fn hill_climbing_f32_stays_finite_and_in_bounds() {
    // Optimum outside the box
    let genes: Vec<genetic_algorithms::genotypes::Range<f32>> = (0..3)
        .map(|i| genetic_algorithms::genotypes::Range::new(i, vec![(-1.0, 1.0)], 0.5))
        .collect();
    let mut chromo = genetic_algorithms::chromosomes::Range::<f32>::new();
    chromo.set_dna(std::borrow::Cow::Owned(genes));
    chromo.set_fitness(sphere_fitness_f32(chromo.dna()));

    let config = HillClimbingConfig {
        step_size: 10.0,
        max_iterations: 200,
    };
    let mut r = genetic_algorithms::rng::make_rng();
    let mut ctx = LocalSearchContext::new(&mut r, 0, None, ProblemSolving::Minimization);
    let improvements = config
        .improve(&mut chromo, &sphere_fitness_f32, &mut ctx)
        .unwrap();
    assert!(improvements > 0, "expected improvements");

    // All genes stay finite and in bounds
    for gene in chromo.dna() {
        assert!(
            gene.value().is_finite(),
            "gene value is not finite: {}",
            gene.value()
        );
        assert!(
            gene.value() >= -1.0 && gene.value() <= 1.0,
            "gene out of bounds: {}",
            gene.value()
        );
    }

    // Huge step_size on gene without ranges
    let genes: Vec<genetic_algorithms::genotypes::Range<f32>> = (0..3)
        .map(|i| genetic_algorithms::genotypes::Range::new(i, vec![], 0.0))
        .collect();
    let mut chromo = genetic_algorithms::chromosomes::Range::<f32>::new();
    chromo.set_dna(std::borrow::Cow::Owned(genes));
    chromo.set_fitness(sphere_fitness_f32(chromo.dna()));

    let config = HillClimbingConfig {
        step_size: 1e39,
        max_iterations: 200,
    };
    let mut r = genetic_algorithms::rng::make_rng();
    let mut ctx = LocalSearchContext::new(&mut r, 0, None, ProblemSolving::Minimization);
    let _improvements = config
        .improve(&mut chromo, &sphere_fitness_f32, &mut ctx)
        .unwrap();

    // All genes stay finite (no bounds to check)
    for gene in chromo.dna() {
        assert!(
            gene.value().is_finite(),
            "gene value is not finite: {}",
            gene.value()
        );
    }
}

#[test]
fn hill_climbing_rejects_other_types() {
    use genetic_algorithms::chromosomes::Binary as BinaryChromosome;
    use genetic_algorithms::chromosomes::MultiRangeChromosome;
    use genetic_algorithms::genotypes::Binary as BinaryGene;

    let config = HillClimbingConfig::default();

    // Binary
    let mut chromo = BinaryChromosome::new();
    let mut r = genetic_algorithms::rng::make_rng();
    let mut ctx = LocalSearchContext::new(&mut r, 0, None, ProblemSolving::Minimization);
    let result = config.improve(&mut chromo, &|_: &[BinaryGene]| 0.0, &mut ctx);
    assert!(result.is_err());
    match result {
        Err(GaError::LocalSearchError(msg)) => {
            assert!(
                msg.contains("HillClimbing"),
                "error should mention HillClimbing: {}",
                msg
            );
            assert!(
                msg.contains("Binary"),
                "error should mention the type: {}",
                msg
            );
        }
        _ => panic!("expected LocalSearchError for Binary"),
    }

    // Range<i32>
    let mut chromo = genetic_algorithms::chromosomes::Range::<i32>::new();
    let mut r = genetic_algorithms::rng::make_rng();
    let mut ctx = LocalSearchContext::new(&mut r, 0, None, ProblemSolving::Minimization);
    let result = config.improve(
        &mut chromo,
        &|_: &[genetic_algorithms::genotypes::Range<i32>]| 0.0,
        &mut ctx,
    );
    assert!(result.is_err());
    match result {
        Err(GaError::LocalSearchError(msg)) => {
            assert!(
                msg.contains("HillClimbing"),
                "error should mention HillClimbing: {}",
                msg
            );
            assert!(
                msg.contains("Range<i32>") || msg.contains("Range < i32 >"),
                "error should mention the type: {}",
                msg
            );
        }
        _ => panic!("expected LocalSearchError for Range<i32>"),
    }

    // MultiRangeChromosome<f64>
    let mut chromo = MultiRangeChromosome::<f64>::new();
    let mut r = genetic_algorithms::rng::make_rng();
    let mut ctx = LocalSearchContext::new(&mut r, 0, None, ProblemSolving::Minimization);
    let result = config.improve(
        &mut chromo,
        &|_: &[genetic_algorithms::genotypes::MultiRangeGenotype<f64>]| 0.0,
        &mut ctx,
    );
    assert!(result.is_err());
    match result {
        Err(GaError::LocalSearchError(msg)) => {
            assert!(
                msg.contains("HillClimbing"),
                "error should mention HillClimbing: {}",
                msg
            );
            assert!(
                msg.contains("MultiRange"),
                "error should mention the type: {}",
                msg
            );
        }
        _ => panic!("expected LocalSearchError for MultiRangeChromosome<f64>"),
    }
}

#[test]
fn hill_climbing_edge_inputs() {
    let config = HillClimbingConfig::default();

    // Empty DNA
    let mut chromo = genetic_algorithms::chromosomes::Range::<f64>::new();
    let mut r = genetic_algorithms::rng::make_rng();
    let mut ctx = LocalSearchContext::new(&mut r, 0, None, ProblemSolving::Minimization);
    let result = config.improve(&mut chromo, &sphere_fitness, &mut ctx);
    assert!(result.is_ok());
    assert_eq!(result.unwrap(), 0);

    // max_iterations: 0
    let genes: Vec<genetic_algorithms::genotypes::Range<f64>> = (0..3)
        .map(|i| genetic_algorithms::genotypes::Range::new(i, vec![(-10.0, 10.0)], 8.0))
        .collect();
    let mut chromo = genetic_algorithms::chromosomes::Range::<f64>::new();
    chromo.set_dna(std::borrow::Cow::Owned(genes));
    chromo.set_fitness(sphere_fitness(chromo.dna()));
    let start_fitness = chromo.fitness();

    let config = HillClimbingConfig {
        step_size: 0.5,
        max_iterations: 0,
    };
    let mut r = genetic_algorithms::rng::make_rng();
    let mut ctx = LocalSearchContext::new(&mut r, 0, None, ProblemSolving::Minimization);
    let result = config.improve(&mut chromo, &sphere_fitness, &mut ctx);
    assert!(result.is_ok());
    assert_eq!(result.unwrap(), 0);
    assert_eq!(
        chromo.fitness(),
        start_fitness,
        "fitness unchanged with 0 iterations"
    );

    // NaN step_size
    let genes: Vec<genetic_algorithms::genotypes::Range<f64>> = (0..3)
        .map(|i| genetic_algorithms::genotypes::Range::new(i, vec![(-10.0, 10.0)], 8.0))
        .collect();
    let mut chromo = genetic_algorithms::chromosomes::Range::<f64>::new();
    chromo.set_dna(std::borrow::Cow::Owned(genes));
    chromo.set_fitness(sphere_fitness(chromo.dna()));
    let start_fitness = chromo.fitness();

    let config = HillClimbingConfig {
        step_size: f64::NAN,
        max_iterations: 10,
    };
    let mut r = genetic_algorithms::rng::make_rng();
    let mut ctx = LocalSearchContext::new(&mut r, 0, None, ProblemSolving::Minimization);
    let result = config.improve(&mut chromo, &sphere_fitness, &mut ctx);
    assert!(result.is_ok());
    assert_eq!(result.unwrap(), 0);
    assert_eq!(
        chromo.fitness(),
        start_fitness,
        "fitness unchanged with NaN step_size"
    );

    // Inverted range (lower > upper) should not panic
    let genes: Vec<genetic_algorithms::genotypes::Range<f64>> = (0..1)
        .map(|i| genetic_algorithms::genotypes::Range::new(i, vec![(10.0, -10.0)], 0.0))
        .collect();
    let mut chromo = genetic_algorithms::chromosomes::Range::<f64>::new();
    chromo.set_dna(std::borrow::Cow::Owned(genes));
    chromo.set_fitness(sphere_fitness(chromo.dna()));

    let config = HillClimbingConfig {
        step_size: 1.0,
        max_iterations: 10,
    };
    let mut r = genetic_algorithms::rng::make_rng();
    let mut ctx = LocalSearchContext::new(&mut r, 0, None, ProblemSolving::Minimization);
    // Should not panic
    let result = config.improve(&mut chromo, &sphere_fitness, &mut ctx);
    assert!(result.is_ok());
}

// ---------------------------------------------------------------------------
// Phase 87-06: Parallel determinism and deadline tests (parallel feature only)
// ---------------------------------------------------------------------------

#[cfg(feature = "parallel")]
#[test]
fn hill_climbing_identical_on_1_and_4_threads() {
    use genetic_algorithms::rng::make_rng_stream;
    use rayon::ThreadPoolBuilder;

    let config = HillClimbingConfig {
        step_size: 0.5,
        max_iterations: 10,
    };

    // Test with HillClimbingConfig
    let individuals_1: Vec<_> = (0..64)
        .map(|i| {
            let mut chromo = genetic_algorithms::chromosomes::Range::<f64>::new();
            let genes: Vec<genetic_algorithms::genotypes::Range<f64>> = (0..4)
                .map(|j| genetic_algorithms::genotypes::Range::new(j, vec![(-10.0, 10.0)], 8.0))
                .collect();
            chromo.set_dna(std::borrow::Cow::Owned(genes));
            chromo.set_fitness(sphere_fitness(chromo.dna()));
            (chromo, make_rng_stream(Some(7), 3, i))
        })
        .collect();

    let individuals_4: Vec<_> = (0..64)
        .map(|i| {
            let mut chromo = genetic_algorithms::chromosomes::Range::<f64>::new();
            let genes: Vec<genetic_algorithms::genotypes::Range<f64>> = (0..4)
                .map(|j| genetic_algorithms::genotypes::Range::new(j, vec![(-10.0, 10.0)], 8.0))
                .collect();
            chromo.set_dna(std::borrow::Cow::Owned(genes));
            chromo.set_fitness(sphere_fitness(chromo.dna()));
            (chromo, make_rng_stream(Some(7), 3, i))
        })
        .collect();

    // Run on 1 thread
    let pool1 = ThreadPoolBuilder::new().num_threads(1).build().unwrap();
    let results_1: Vec<_> = pool1.install(|| {
        individuals_1
            .into_iter()
            .map(|(mut chromo, mut rng)| {
                let mut ctx =
                    LocalSearchContext::new(&mut rng, 3, None, ProblemSolving::Minimization);
                config
                    .improve(&mut chromo, &sphere_fitness, &mut ctx)
                    .unwrap();
                (chromo.dna().to_vec(), chromo.fitness())
            })
            .collect()
    });

    // Run on 4 threads
    let pool4 = ThreadPoolBuilder::new().num_threads(4).build().unwrap();
    let results_4: Vec<_> = pool4.install(|| {
        individuals_4
            .into_par_iter()
            .map(|(mut chromo, mut rng)| {
                let mut ctx =
                    LocalSearchContext::new(&mut rng, 3, None, ProblemSolving::Minimization);
                config
                    .improve(&mut chromo, &sphere_fitness, &mut ctx)
                    .unwrap();
                (chromo.dna().to_vec(), chromo.fitness())
            })
            .collect()
    });

    // Compare results bit-by-bit
    for ((dna1, fit1), (dna4, fit4)) in results_1.iter().zip(results_4.iter()) {
        assert_eq!(dna1.len(), dna4.len());
        for (g1, g4) in dna1.iter().zip(dna4.iter()) {
            assert_eq!(g1.value().to_bits(), g4.value().to_bits());
        }
        assert_eq!(fit1.to_bits(), fit4.to_bits());
    }

    // Test with LocalSearch enum (should also be deterministic)
    let config_enum = LocalSearch::HillClimbing;

    let individuals_1: Vec<_> = (0..64)
        .map(|i| {
            let mut chromo = genetic_algorithms::chromosomes::Range::<f64>::new();
            let genes: Vec<genetic_algorithms::genotypes::Range<f64>> = (0..4)
                .map(|j| genetic_algorithms::genotypes::Range::new(j, vec![(-10.0, 10.0)], 8.0))
                .collect();
            chromo.set_dna(std::borrow::Cow::Owned(genes));
            chromo.set_fitness(sphere_fitness(chromo.dna()));
            (chromo, make_rng_stream(Some(7), 3, i))
        })
        .collect();

    let individuals_4: Vec<_> = (0..64)
        .map(|i| {
            let mut chromo = genetic_algorithms::chromosomes::Range::<f64>::new();
            let genes: Vec<genetic_algorithms::genotypes::Range<f64>> = (0..4)
                .map(|j| genetic_algorithms::genotypes::Range::new(j, vec![(-10.0, 10.0)], 8.0))
                .collect();
            chromo.set_dna(std::borrow::Cow::Owned(genes));
            chromo.set_fitness(sphere_fitness(chromo.dna()));
            (chromo, make_rng_stream(Some(7), 3, i))
        })
        .collect();

    let pool1 = ThreadPoolBuilder::new().num_threads(1).build().unwrap();
    let results_1: Vec<_> = pool1.install(|| {
        individuals_1
            .into_iter()
            .map(|(mut chromo, mut rng)| {
                let mut ctx =
                    LocalSearchContext::new(&mut rng, 3, None, ProblemSolving::Minimization);
                <LocalSearch as genetic_algorithms::traits::ChromosomeLocalSearch<_>>::improve(
                    &config_enum,
                    &mut chromo,
                    &sphere_fitness,
                    &mut ctx,
                )
                .unwrap();
                (chromo.dna().to_vec(), chromo.fitness())
            })
            .collect()
    });

    let pool4 = ThreadPoolBuilder::new().num_threads(4).build().unwrap();
    let results_4: Vec<_> = pool4.install(|| {
        individuals_4
            .into_par_iter()
            .map(|(mut chromo, mut rng)| {
                let mut ctx =
                    LocalSearchContext::new(&mut rng, 3, None, ProblemSolving::Minimization);
                <LocalSearch as genetic_algorithms::traits::ChromosomeLocalSearch<_>>::improve(
                    &config_enum,
                    &mut chromo,
                    &sphere_fitness,
                    &mut ctx,
                )
                .unwrap();
                (chromo.dna().to_vec(), chromo.fitness())
            })
            .collect()
    });

    for ((dna1, fit1), (dna4, fit4)) in results_1.iter().zip(results_4.iter()) {
        assert_eq!(dna1.len(), dna4.len());
        for (g1, g4) in dna1.iter().zip(dna4.iter()) {
            assert_eq!(g1.value().to_bits(), g4.value().to_bits());
        }
        assert_eq!(fit1.to_bits(), fit4.to_bits());
    }
}

#[test]
fn hill_climbing_stops_at_deadline() {
    use std::time::{Duration, Instant};

    let config = HillClimbingConfig {
        step_size: 0.5,
        max_iterations: 1000,
    };

    let genes: Vec<genetic_algorithms::genotypes::Range<f64>> = (0..4)
        .map(|i| genetic_algorithms::genotypes::Range::new(i, vec![(-10.0, 10.0)], 8.0))
        .collect();
    let mut chromo = genetic_algorithms::chromosomes::Range::<f64>::new();
    chromo.set_dna(std::borrow::Cow::Owned(genes));
    chromo.set_fitness(sphere_fitness(chromo.dna()));

    // Deadline already reached
    let mut r = genetic_algorithms::rng::make_rng();
    let mut ctx = LocalSearchContext::new(
        &mut r,
        0,
        Some(Instant::now() - Duration::from_secs(1)),
        ProblemSolving::Minimization,
    );
    let result = config.improve(&mut chromo, &sphere_fitness, &mut ctx);
    assert!(result.is_ok());
    assert_eq!(
        result.unwrap(),
        0,
        "no iterations should run when deadline already passed"
    );

    // Verify fitness function was not called (by checking fitness unchanged)
    // We can't directly verify this without a mock, but we verified the iteration count is 0
}

// ---------------------------------------------------------------------------
// Phase 89-01: PermutationHillClimbing
// ---------------------------------------------------------------------------

/// Cyclic tour length over `n` cities placed on the unit circle at angle
/// `2*pi*k/n`; `value` is the city index. The optimum is `n * 2 * sin(pi / n)`.
fn circle_tour_length(dna: &[PermGene]) -> f64 {
    let n = dna.len();
    if n < 2 {
        return 0.0;
    }
    let point = |k: i32| {
        let angle = 2.0 * std::f64::consts::PI * f64::from(k) / n as f64;
        (angle.cos(), angle.sin())
    };
    (0..n)
        .map(|i| {
            let (ax, ay) = point(dna[i].value);
            let (bx, by) = point(dna[(i + 1) % n].value);
            ((ax - bx).powi(2) + (ay - by).powi(2)).sqrt()
        })
        .sum()
}

fn circle_optimum(n: usize) -> f64 {
    n as f64 * 2.0 * (std::f64::consts::PI / n as f64).sin()
}

/// Builds a permutation individual whose gene `i` has id `i` and the given value.
fn perm_individual(values: &[i32]) -> Perm {
    Perm {
        dna: values
            .iter()
            .enumerate()
            .map(|(i, v)| PermGene::new(i as i32, *v))
            .collect(),
        alphabet: Arc::from((0..values.len() as i32).collect::<Vec<i32>>()),
        ..Default::default()
    }
}

fn sorted_values(dna: &[PermGene]) -> Vec<i32> {
    let mut values: Vec<i32> = dna.iter().map(|g| g.value).collect();
    values.sort();
    values
}

#[test]
fn permutation_hc_two_opt_improves_tour_inside_ga() {
    const CITIES: usize = 12;
    let alphabet: Vec<i32> = (0..CITIES as i32).collect();
    let mut ga = Ga::<Perm>::new()
        .with_population_size(20)
        .with_max_generations(5)
        .with_problem_solving(ProblemSolving::Minimization)
        .with_selection_method(Selection::Tournament)
        .with_crossover_method(Crossover::Order)
        .with_mutation_method(Mutation::Inversion)
        .with_survivor_method(Survivor::Fitness)
        .with_initialization_fn(move |_n, _| unique_random_initialization(&alphabet))
        .with_fitness_fn(circle_tour_length)
        .with_rng_seed(17)
        .with_local_search_operator(Arc::new(PermutationHillClimbing::new(
            PermutationHillClimbingConfig::default(),
        )))
        .build()
        .expect("GA build should succeed");

    let best = ga
        .run()
        .expect("GA run should succeed")
        .best_chromosome
        .clone();

    let stats = ga
        .stats()
        .iter()
        .filter_map(|generation| generation.local_search.as_ref())
        .collect::<Vec<_>>();
    assert!(
        !stats.is_empty(),
        "no generation reported local search stats"
    );
    assert!(
        stats.iter().any(|s| s.applied > 0),
        "operator never applied"
    );
    assert!(
        stats.iter().any(|s| s.improved > 0),
        "local search never improved a candidate: {stats:?}"
    );
    assert_eq!(
        sorted_values(best.dna()),
        (0..CITIES as i32).collect::<Vec<i32>>()
    );
    assert_eq!(best.fitness(), circle_tour_length(best.dna()));
}

#[test]
fn permutation_hc_two_opt_first_improvement_direct_call() {
    let start = perm_individual(&[3, 7, 1, 9, 5, 0, 8, 2, 6, 4]);
    let mut individual = start.clone();
    let start_fitness = circle_tour_length(individual.dna());
    individual.set_fitness(start_fitness);

    let operator = PermutationHillClimbingConfig::default();
    let mut r = rng::make_rng_stream(Some(3), 0, 0);
    let mut ctx = context(&mut r, None, ProblemSolving::Minimization);
    let improvements = operator
        .improve(&mut individual, &circle_tour_length, &mut ctx)
        .expect("improve should succeed");

    assert!(improvements > 0, "a scrambled tour must be improvable");
    assert_eq!(
        sorted_values(individual.dna()),
        (0..10).collect::<Vec<i32>>()
    );
    assert!(individual.fitness() < start_fitness);
    assert!(individual.fitness() >= circle_optimum(10) - 1e-9);
    assert_eq!(individual.fitness(), circle_tour_length(individual.dna()));
}

/// Sum of `|value - position|`; 0 is the identity.
fn displacement(dna: &[PermGene]) -> f64 {
    dna.iter()
        .enumerate()
        .map(|(i, g)| (g.value - i as i32).abs() as f64)
        .sum()
}

fn run_hc(
    config: PermutationHillClimbingConfig,
    individual: &mut Perm,
    fitness_fn: &(dyn Fn(&[PermGene]) -> f64 + Sync),
    seed: u64,
) -> Result<usize, GaError> {
    let mut r = rng::make_rng_stream(Some(seed), 0, 0);
    let mut ctx = context(&mut r, None, ProblemSolving::Minimization);
    config.improve(individual, fitness_fn, &mut ctx)
}

#[test]
fn permutation_hc_mixed_vnd_runs_all_stages() {
    use genetic_algorithms::operations::PermutationNeighbourhood::{Mixed, Swap, TwoOpt};

    // Only a Swap can improve `misplaced` step by step, and the Swap stage alone reaches 0.
    let mut individual = perm_individual(&[4, 2, 7, 0, 5, 1, 6, 3]);
    individual.set_fitness(misplaced(individual.dna()));
    let config = PermutationHillClimbingConfig {
        neighbourhood: Mixed,
        ..Default::default()
    };
    let improvements = run_hc(config, &mut individual, &misplaced, 1).expect("mixed must run");
    assert!(improvements > 0);
    assert_eq!(individual.fitness(), 0.0);
    assert_eq!(
        sorted_values(individual.dna()),
        (0..8).collect::<Vec<i32>>()
    );

    // Only the single 2-opt reversal that restores the identity improves this
    // fitness: no Swap or Insertion move can reach the identity in one step.
    let identity: Vec<i32> = (0..8).collect();
    let only_identity = move |dna: &[PermGene]| {
        if dna.iter().map(|g| g.value).eq(identity.iter().copied()) {
            1.0
        } else {
            2.0
        }
    };
    let start = [0, 1, 5, 4, 3, 2, 6, 7];
    for (neighbourhood, expect_improvement) in [(Swap, false), (TwoOpt, true), (Mixed, true)] {
        let mut individual = perm_individual(&start);
        individual.set_fitness(only_identity(individual.dna()));
        let config = PermutationHillClimbingConfig {
            neighbourhood,
            ..Default::default()
        };
        let improvements = run_hc(config, &mut individual, &only_identity, 2).unwrap();
        assert_eq!(
            improvements > 0,
            expect_improvement,
            "{neighbourhood:?}: improvements = {improvements}"
        );
        assert_eq!(individual.fitness(), only_identity(individual.dna()));
        if expect_improvement {
            assert_eq!(
                individual.fitness(),
                1.0,
                "{neighbourhood:?} must reach the identity"
            );
        }
    }

    // Mixed on two genes must not panic (the TwoOpt stage is skipped).
    let mut individual = perm_individual(&[1, 0]);
    individual.set_fitness(misplaced(individual.dna()));
    let config = PermutationHillClimbingConfig {
        neighbourhood: Mixed,
        ..Default::default()
    };
    assert_eq!(run_hc(config, &mut individual, &misplaced, 3), Ok(1));
    assert_eq!(individual.fitness(), 0.0);
}

#[test]
fn permutation_hc_best_improvement_full_and_sampled() {
    use genetic_algorithms::operations::{HillClimbingAcceptance, PermutationNeighbourhood};

    // Full neighbourhood, exactly one pass (15 swaps on 6 genes): the applied
    // move must be the best one.
    let values = [3, 5, 1, 0, 4, 2];
    let mut expected_best = f64::INFINITY;
    for i in 0..values.len() {
        for j in (i + 1)..values.len() {
            let mut v = values;
            v.swap(i, j);
            expected_best = expected_best.min(displacement(perm_individual(&v).dna()));
        }
    }
    let mut individual = perm_individual(&values);
    individual.set_fitness(displacement(individual.dna()));
    let start = individual.fitness();
    let config = PermutationHillClimbingConfig {
        neighbourhood: PermutationNeighbourhood::Swap,
        acceptance: HillClimbingAcceptance::BestImprovement { sample_size: None },
        max_iterations: 15,
        max_no_improve: usize::MAX,
    };
    assert_eq!(run_hc(config, &mut individual, &displacement, 4), Ok(1));
    assert!(expected_best < start);
    assert_eq!(individual.fitness(), expected_best);
    assert_eq!(individual.fitness(), displacement(individual.dna()));
    assert_eq!(
        sorted_values(individual.dna()),
        (0..6).collect::<Vec<i32>>()
    );

    // Sampled: at an optimum a pass finds nothing and evaluates exactly `sample_size` moves.
    let calls = AtomicUsize::new(0);
    let counting = |dna: &[PermGene]| {
        calls.fetch_add(1, Ordering::SeqCst);
        displacement(dna)
    };
    let mut individual = perm_individual(&[0, 1, 2, 3, 4, 5]);
    individual.set_fitness(0.0);
    let config = PermutationHillClimbingConfig {
        neighbourhood: PermutationNeighbourhood::TwoOpt,
        acceptance: HillClimbingAcceptance::BestImprovement {
            sample_size: Some(3),
        },
        max_iterations: 1000,
        max_no_improve: usize::MAX,
    };
    assert_eq!(run_hc(config, &mut individual, &counting, 5), Ok(0));
    assert_eq!(
        calls.load(Ordering::SeqCst),
        3,
        "one sampled pass = 3 evaluations"
    );
    assert_eq!(individual.fitness(), 0.0);

    // A sampled run on a scrambled tour still improves and stays valid.
    let mut individual = perm_individual(&[5, 3, 4, 1, 0, 2]);
    individual.set_fitness(displacement(individual.dna()));
    let start = individual.fitness();
    let config = PermutationHillClimbingConfig {
        acceptance: HillClimbingAcceptance::BestImprovement {
            sample_size: Some(4),
        },
        neighbourhood: PermutationNeighbourhood::Insertion,
        ..Default::default()
    };
    assert!(run_hc(config, &mut individual, &displacement, 6).unwrap() > 0);
    assert!(individual.fitness() < start);
    assert_eq!(individual.fitness(), displacement(individual.dna()));
}

#[test]
fn permutation_hc_max_no_improve_stops_search() {
    use genetic_algorithms::operations::PermutationNeighbourhood;

    let calls = AtomicUsize::new(0);
    let counting = |dna: &[PermGene]| {
        calls.fetch_add(1, Ordering::SeqCst);
        displacement(dna)
    };
    let mut individual = perm_individual(&[0, 1, 2, 3, 4, 5, 6, 7]);
    individual.set_fitness(0.0);
    let config = PermutationHillClimbingConfig {
        neighbourhood: PermutationNeighbourhood::Swap,
        max_iterations: 1000,
        max_no_improve: 5,
        ..Default::default()
    };
    assert_eq!(run_hc(config, &mut individual, &counting, 7), Ok(0));
    assert_eq!(
        calls.load(Ordering::SeqCst),
        5,
        "must stop after 5 consecutive non-improving moves"
    );
}

#[test]
fn permutation_hc_rejects_invalid_config() {
    use genetic_algorithms::operations::HillClimbingAcceptance;

    let bad_sample = PermutationHillClimbingConfig {
        acceptance: HillClimbingAcceptance::BestImprovement {
            sample_size: Some(0),
        },
        ..Default::default()
    };
    let bad_patience = PermutationHillClimbingConfig {
        max_no_improve: 0,
        ..Default::default()
    };
    for (config, field) in [
        (bad_sample, "sample_size"),
        (bad_patience, "max_no_improve"),
    ] {
        match config.validate() {
            Err(GaError::ConfigurationError(message)) => {
                assert!(
                    message.contains(field),
                    "message must name {field}: {message}"
                )
            }
            other => panic!("expected ConfigurationError for {field}, got {other:?}"),
        }

        let calls = AtomicUsize::new(0);
        let counting = |dna: &[PermGene]| {
            calls.fetch_add(1, Ordering::SeqCst);
            displacement(dna)
        };
        let mut individual = perm_individual(&[3, 2, 1, 0]);
        individual.set_fitness(displacement(individual.dna()));
        let result = run_hc(config, &mut individual, &counting, 8);
        assert!(
            matches!(result, Err(GaError::ConfigurationError(_))),
            "improve must return the validation error, got {result:?}"
        );
        assert_eq!(
            calls.load(Ordering::SeqCst),
            0,
            "no evaluation before validation"
        );
    }
    assert!(PermutationHillClimbingConfig::default().validate().is_ok());
}

#[test]
fn permutation_hc_requires_permutation() {
    let config = PermutationHillClimbingConfig::default();
    assert!(<PermutationHillClimbingConfig as ChromosomeLocalSearch<
        Perm,
    >>::requires_permutation(&config));

    let operator = PermutationHillClimbing::<PermGene>::new(config);
    assert!(
        <PermutationHillClimbing<PermGene> as ChromosomeLocalSearch<Perm>>::requires_permutation(
            &operator
        )
    );

    let hill_climbing = HillClimbingConfig::default();
    assert!(
        !<HillClimbingConfig as ChromosomeLocalSearch<Range<f64>>>::requires_permutation(
            &hill_climbing
        )
    );
}

// ---------------------------------------------------------------------------
// Phase 89-01: PermutationHillClimbing property, deadline, budget and determinism
// ---------------------------------------------------------------------------

fn gene_ids(dna: &[PermGene]) -> Vec<i32> {
    dna.iter().map(|g| g.id).collect()
}

/// A seeded random permutation individual with a stored, current fitness.
fn shuffled_individual(n: usize, seed: u64, fitness_fn: &dyn Fn(&[PermGene]) -> f64) -> Perm {
    use rand::seq::SliceRandom;

    let mut values: Vec<i32> = (0..n as i32).collect();
    let mut r = rng::make_rng_stream(Some(seed), 100, n as u64);
    values.shuffle(&mut r);
    let mut individual = perm_individual(&values);
    individual.set_fitness(fitness_fn(individual.dna()));
    individual
}

fn every_config() -> Vec<PermutationHillClimbingConfig> {
    use genetic_algorithms::operations::{HillClimbingAcceptance, PermutationNeighbourhood};

    let mut configs = Vec::new();
    for neighbourhood in [
        PermutationNeighbourhood::Swap,
        PermutationNeighbourhood::Insertion,
        PermutationNeighbourhood::TwoOpt,
        PermutationNeighbourhood::Mixed,
    ] {
        for acceptance in [
            HillClimbingAcceptance::FirstImprovement,
            HillClimbingAcceptance::BestImprovement { sample_size: None },
            HillClimbingAcceptance::BestImprovement {
                sample_size: Some(4),
            },
        ] {
            configs.push(PermutationHillClimbingConfig {
                neighbourhood,
                acceptance,
                ..Default::default()
            });
        }
    }
    configs
}

#[test]
fn permutation_hc_property_valid_permutation_never_worse() {
    let negated = |dna: &[PermGene]| -circle_tour_length(dna);
    for config in every_config() {
        for problem_solving in [
            ProblemSolving::Minimization,
            ProblemSolving::Maximization,
            ProblemSolving::FixedFitness,
        ] {
            let fitness_fn: &(dyn Fn(&[PermGene]) -> f64 + Sync) =
                if problem_solving == ProblemSolving::Maximization {
                    &negated
                } else {
                    &circle_tour_length
                };
            for n in [0usize, 1, 2, 3, 5, 20] {
                for seed in 0..5u64 {
                    let mut individual = shuffled_individual(n, seed, fitness_fn);
                    let start = individual.fitness();
                    let mut r = rng::make_rng_stream(Some(seed), 1, 0);
                    let mut ctx = context(&mut r, None, problem_solving);
                    let label = format!("{config:?} {problem_solving:?} n={n} seed={seed}");

                    let result = config.improve(&mut individual, fitness_fn, &mut ctx);
                    assert!(result.is_ok(), "{label}: {result:?}");

                    let mut ids = gene_ids(individual.dna());
                    ids.sort();
                    assert_eq!(ids, (0..n as i32).collect::<Vec<i32>>(), "{label}: ids");
                    assert_eq!(
                        sorted_values(individual.dna()),
                        (0..n as i32).collect::<Vec<i32>>(),
                        "{label}: values"
                    );
                    let end = individual.fitness();
                    match problem_solving {
                        ProblemSolving::Maximization => assert!(end >= start, "{label}: worse"),
                        _ => assert!(end <= start, "{label}: worse"),
                    }
                    assert_eq!(end, fitness_fn(individual.dna()), "{label}: stale fitness");
                }
            }
        }
    }
}

#[test]
fn permutation_hc_min_max_mirrored() {
    let negated = |dna: &[PermGene]| -circle_tour_length(dna);
    for config in every_config() {
        for n in [3usize, 7, 20] {
            let mut minimised = shuffled_individual(n, 9, &circle_tour_length);
            let mut maximised = shuffled_individual(n, 9, &negated);

            let mut r = rng::make_rng_stream(Some(21), 4, 2);
            let mut ctx = context(&mut r, None, ProblemSolving::Minimization);
            config
                .improve(&mut minimised, &circle_tour_length, &mut ctx)
                .unwrap();

            let mut r = rng::make_rng_stream(Some(21), 4, 2);
            let mut ctx = context(&mut r, None, ProblemSolving::Maximization);
            config.improve(&mut maximised, &negated, &mut ctx).unwrap();

            assert_eq!(
                gene_ids(minimised.dna()),
                gene_ids(maximised.dna()),
                "{config:?} n={n}"
            );
            assert_eq!(
                minimised.fitness(),
                -maximised.fitness(),
                "{config:?} n={n}"
            );
        }
    }
}

#[test]
fn permutation_hc_expired_deadline_evaluates_nothing() {
    for config in every_config() {
        for stored in [
            circle_tour_length(shuffled_individual(10, 1, &circle_tour_length).dna()),
            f64::NAN,
        ] {
            let calls = AtomicUsize::new(0);
            let counting = |dna: &[PermGene]| {
                calls.fetch_add(1, Ordering::SeqCst);
                circle_tour_length(dna)
            };
            let mut individual = shuffled_individual(10, 1, &circle_tour_length);
            individual.set_fitness(stored);
            let before = gene_ids(individual.dna());

            let mut r = rng::make_rng_stream(Some(1), 0, 0);
            let mut ctx = context(
                &mut r,
                Some(Instant::now() - Duration::from_secs(1)),
                ProblemSolving::Minimization,
            );
            let result = config.improve(&mut individual, &counting, &mut ctx);

            assert_eq!(result, Ok(0), "{config:?}");
            assert_eq!(calls.load(Ordering::SeqCst), 0, "{config:?}: evaluated");
            assert_eq!(
                gene_ids(individual.dna()),
                before,
                "{config:?}: DNA changed"
            );
        }
    }
}

#[test]
fn permutation_hc_max_iterations_counts_moves() {
    for base in every_config() {
        let config = PermutationHillClimbingConfig {
            max_iterations: 10,
            ..base
        };
        // Start fitness is current: only the 10 moves are evaluated.
        let calls = AtomicUsize::new(0);
        let counting = |dna: &[PermGene]| {
            calls.fetch_add(1, Ordering::SeqCst);
            circle_tour_length(dna)
        };
        let mut individual = shuffled_individual(20, 3, &circle_tour_length);
        assert!(run_hc(config, &mut individual, &counting, 5).is_ok());
        assert_eq!(calls.load(Ordering::SeqCst), 10, "{config:?}");
        assert_eq!(individual.fitness(), circle_tour_length(individual.dna()));

        // Start fitness is NaN: one extra baseline evaluation.
        calls.store(0, Ordering::SeqCst);
        let mut individual = shuffled_individual(20, 3, &circle_tour_length);
        individual.set_fitness(f64::NAN);
        assert!(run_hc(config, &mut individual, &counting, 5).is_ok());
        assert_eq!(calls.load(Ordering::SeqCst), 11, "{config:?}: NaN baseline");
        assert_eq!(individual.fitness(), circle_tour_length(individual.dna()));
    }
}

#[test]
fn permutation_hc_is_idempotent_for_same_stream() {
    for config in every_config() {
        let original = shuffled_individual(12, 5, &circle_tour_length);
        let mut first = original.clone();
        let mut second = original.clone();

        for individual in [&mut first, &mut second] {
            let mut r = rng::make_rng_stream(Some(11), 2, 0);
            let mut ctx = context(&mut r, None, ProblemSolving::Minimization);
            config
                .improve(individual, &circle_tour_length, &mut ctx)
                .unwrap();
        }

        assert_eq!(gene_ids(first.dna()), gene_ids(second.dna()), "{config:?}");
        assert_eq!(
            first.fitness().to_bits(),
            second.fitness().to_bits(),
            "{config:?}"
        );
    }
}

#[test]
fn permutation_hc_local_optimum_rerun_returns_zero() {
    use genetic_algorithms::operations::{HillClimbingAcceptance, PermutationNeighbourhood};

    for neighbourhood in [
        PermutationNeighbourhood::Swap,
        PermutationNeighbourhood::Insertion,
        PermutationNeighbourhood::TwoOpt,
        PermutationNeighbourhood::Mixed,
    ] {
        let config = PermutationHillClimbingConfig {
            neighbourhood,
            acceptance: HillClimbingAcceptance::FirstImprovement,
            max_iterations: 1_000_000,
            max_no_improve: usize::MAX,
        };
        let mut individual = shuffled_individual(10, 2, &circle_tour_length);
        let first = run_hc(config, &mut individual, &circle_tour_length, 11).unwrap();
        assert!(first > 0, "{neighbourhood:?}: nothing to improve");
        let fitness = individual.fitness();
        let ids = gene_ids(individual.dna());

        // A different scan order must still find no improving move.
        let again = run_hc(config, &mut individual, &circle_tour_length, 99).unwrap();
        assert_eq!(
            again, 0,
            "{neighbourhood:?}: output was not a local optimum"
        );
        assert_eq!(individual.fitness().to_bits(), fitness.to_bits());
        assert_eq!(gene_ids(individual.dna()), ids);
    }
}

#[cfg(feature = "parallel")]
#[test]
fn permutation_hc_identical_on_1_and_4_threads() {
    use genetic_algorithms::rng::make_rng_stream;
    use rayon::ThreadPoolBuilder;

    let build_inputs = || -> Vec<(Perm, rand::rngs::SmallRng)> {
        (0..16u64)
            .map(|i| {
                (
                    shuffled_individual(15, i, &circle_tour_length),
                    make_rng_stream(Some(7), 3, i),
                )
            })
            .collect()
    };
    let refine = |(mut individual, mut r): (Perm, rand::rngs::SmallRng)| {
        let config = PermutationHillClimbingConfig {
            neighbourhood: genetic_algorithms::operations::PermutationNeighbourhood::Mixed,
            ..Default::default()
        };
        let mut ctx = LocalSearchContext::new(&mut r, 3, None, ProblemSolving::Minimization);
        config
            .improve(&mut individual, &circle_tour_length, &mut ctx)
            .unwrap();
        (gene_ids(individual.dna()), individual.fitness().to_bits())
    };

    let pool1 = ThreadPoolBuilder::new().num_threads(1).build().unwrap();
    let results_1: Vec<_> = pool1.install(|| build_inputs().into_par_iter().map(refine).collect());
    let pool4 = ThreadPoolBuilder::new().num_threads(4).build().unwrap();
    let results_4: Vec<_> = pool4.install(|| build_inputs().into_par_iter().map(refine).collect());

    assert_eq!(results_1.len(), 16);
    assert_eq!(results_1, results_4);
}

// ---------------------------------------------------------------------------
// Phase 89-02: SimulatedAnnealing
// ---------------------------------------------------------------------------

#[test]
fn simulated_annealing_improves_tour_inside_ga() {
    const CITIES: usize = 12;
    let alphabet: Vec<i32> = (0..CITIES as i32).collect();
    let mut ga = Ga::<Perm>::new()
        .with_population_size(20)
        .with_max_generations(5)
        .with_problem_solving(ProblemSolving::Minimization)
        .with_selection_method(Selection::Tournament)
        .with_crossover_method(Crossover::Order)
        .with_mutation_method(Mutation::Inversion)
        .with_survivor_method(Survivor::Fitness)
        .with_initialization_fn(move |_n, _| unique_random_initialization(&alphabet))
        .with_fitness_fn(circle_tour_length)
        .with_rng_seed(17)
        .with_local_search_operator(Arc::new(SimulatedAnnealing::new(
            SimulatedAnnealingConfig::default(),
        )))
        .build()
        .expect("GA build should succeed");

    let best = ga
        .run()
        .expect("GA run should succeed")
        .best_chromosome
        .clone();

    let stats = ga
        .stats()
        .iter()
        .filter_map(|generation| generation.local_search.as_ref())
        .collect::<Vec<_>>();
    assert!(
        !stats.is_empty(),
        "no generation reported local search stats"
    );
    assert!(
        stats.iter().any(|s| s.applied > 0),
        "operator never applied"
    );
    assert!(
        stats.iter().any(|s| s.improved > 0),
        "local search never improved a candidate: {stats:?}"
    );
    assert_eq!(
        sorted_values(best.dna()),
        (0..CITIES as i32).collect::<Vec<i32>>()
    );
    assert_eq!(best.fitness(), circle_tour_length(best.dna()));
}

fn every_neighbourhood() -> [genetic_algorithms::operations::PermutationNeighbourhood; 4] {
    use genetic_algorithms::operations::PermutationNeighbourhood::*;
    [Swap, Insertion, TwoOpt, Mixed]
}

fn sa_config(
    neighbourhood: genetic_algorithms::operations::PermutationNeighbourhood,
) -> SimulatedAnnealingConfig {
    SimulatedAnnealingConfig {
        neighbourhood,
        max_iterations: 200,
        ..Default::default()
    }
}

#[test]
fn simulated_annealing_property_valid_never_worse() {
    let negated = |dna: &[PermGene]| -circle_tour_length(dna);
    for neighbourhood in every_neighbourhood() {
        let config = sa_config(neighbourhood);
        for problem_solving in [
            ProblemSolving::Minimization,
            ProblemSolving::Maximization,
            ProblemSolving::FixedFitness,
        ] {
            let fitness_fn: &(dyn Fn(&[PermGene]) -> f64 + Sync) =
                if problem_solving == ProblemSolving::Maximization {
                    &negated
                } else {
                    &circle_tour_length
                };
            for n in [0usize, 1, 2, 3, 5, 20] {
                for seed in 0..5u64 {
                    let mut individual = shuffled_individual(n, seed, fitness_fn);
                    let start = individual.fitness();
                    let mut r = rng::make_rng_stream(Some(seed), 1, 0);
                    let mut ctx = context(&mut r, None, problem_solving);
                    let label = format!("{config:?} {problem_solving:?} n={n} seed={seed}");

                    let result = config.improve(&mut individual, fitness_fn, &mut ctx);
                    assert!(result.is_ok(), "{label}: {result:?}");

                    let mut ids = gene_ids(individual.dna());
                    ids.sort();
                    assert_eq!(ids, (0..n as i32).collect::<Vec<i32>>(), "{label}: ids");
                    assert_eq!(
                        sorted_values(individual.dna()),
                        (0..n as i32).collect::<Vec<i32>>(),
                        "{label}: values"
                    );
                    let end = individual.fitness();
                    match problem_solving {
                        ProblemSolving::Maximization => assert!(end >= start, "{label}: worse"),
                        _ => assert!(end <= start, "{label}: worse"),
                    }
                    assert_eq!(end, fitness_fn(individual.dna()), "{label}: stale fitness");
                }
            }
        }
    }
}

#[test]
fn simulated_annealing_returns_best_seen() {
    use std::sync::Mutex;

    for neighbourhood in every_neighbourhood() {
        // Near random walk: the walk ends far from the best point it visited.
        let config = SimulatedAnnealingConfig {
            neighbourhood,
            max_iterations: 300,
            initial_temperature: Some(1e6),
            cooling_rate: Some(0.999_999),
            ..Default::default()
        };
        let mut individual = shuffled_individual(12, 4, &circle_tour_length);
        let lowest = Mutex::new(individual.fitness());
        let recording = |dna: &[PermGene]| {
            let value = circle_tour_length(dna);
            let mut lowest = lowest.lock().unwrap();
            if value < *lowest {
                *lowest = value;
            }
            value
        };

        let mut r = rng::make_rng_stream(Some(8), 0, 0);
        let mut ctx = context(&mut r, None, ProblemSolving::Minimization);
        config
            .improve(&mut individual, &recording, &mut ctx)
            .unwrap();

        let lowest = *lowest.lock().unwrap();
        assert_eq!(
            individual.fitness().to_bits(),
            lowest.to_bits(),
            "{neighbourhood:?}: not the best seen"
        );
        assert_eq!(
            individual.fitness(),
            circle_tour_length(individual.dna()),
            "{neighbourhood:?}: stored fitness does not match the restored DNA"
        );
    }
}

#[test]
fn simulated_annealing_min_max_mirrored() {
    let negated = |dna: &[PermGene]| -circle_tour_length(dna);
    for neighbourhood in every_neighbourhood() {
        for n in [3usize, 7, 20] {
            let config = sa_config(neighbourhood);
            let mut minimised = shuffled_individual(n, 9, &circle_tour_length);
            let mut maximised = shuffled_individual(n, 9, &negated);

            let mut r = rng::make_rng_stream(Some(21), 4, 2);
            let mut ctx = context(&mut r, None, ProblemSolving::Minimization);
            config
                .improve(&mut minimised, &circle_tour_length, &mut ctx)
                .unwrap();

            let mut r = rng::make_rng_stream(Some(21), 4, 2);
            let mut ctx = context(&mut r, None, ProblemSolving::Maximization);
            config.improve(&mut maximised, &negated, &mut ctx).unwrap();

            assert_eq!(
                gene_ids(minimised.dna()),
                gene_ids(maximised.dna()),
                "{neighbourhood:?} n={n}"
            );
            assert_eq!(
                minimised.fitness(),
                -maximised.fitness(),
                "{neighbourhood:?} n={n}"
            );
        }
    }
}

#[test]
fn simulated_annealing_explicit_temperature_and_cooling_override() {
    use std::sync::Mutex;

    // Some(t) skips calibration: exactly max_iterations evaluations.
    let calls = AtomicUsize::new(0);
    let counting = |dna: &[PermGene]| {
        calls.fetch_add(1, Ordering::SeqCst);
        circle_tour_length(dna)
    };
    let config = SimulatedAnnealingConfig {
        max_iterations: 50,
        initial_temperature: Some(0.5),
        ..Default::default()
    };
    let mut r = rng::make_rng_stream(Some(2), 0, 0);
    let mut individual = shuffled_individual(15, 6, &circle_tour_length);
    let mut ctx = context(&mut r, None, ProblemSolving::Minimization);
    config
        .improve(&mut individual, &counting, &mut ctx)
        .unwrap();
    assert_eq!(calls.load(Ordering::SeqCst), 50, "no calibration expected");

    // A NaN stored fitness costs exactly one baseline evaluation.
    calls.store(0, Ordering::SeqCst);
    let mut r = rng::make_rng_stream(Some(2), 0, 0);
    let mut individual = shuffled_individual(15, 6, &circle_tour_length);
    individual.set_fitness(f64::NAN);
    let mut ctx = context(&mut r, None, ProblemSolving::Minimization);
    config
        .improve(&mut individual, &counting, &mut ctx)
        .unwrap();
    assert_eq!(calls.load(Ordering::SeqCst), 51, "NaN baseline");

    // Auto-calibration adds at most calibration_samples evaluations.
    calls.store(0, Ordering::SeqCst);
    let config = SimulatedAnnealingConfig {
        max_iterations: 50,
        calibration_samples: 10,
        ..Default::default()
    };
    let mut r = rng::make_rng_stream(Some(2), 0, 0);
    let mut individual = shuffled_individual(15, 6, &circle_tour_length);
    let mut ctx = context(&mut r, None, ProblemSolving::Minimization);
    config
        .improve(&mut individual, &counting, &mut ctx)
        .unwrap();
    assert_eq!(
        calls.load(Ordering::SeqCst),
        60,
        "10 calibration + 50 proposals"
    );

    // cooling_rate is used as given: a vanishing rate freezes the walk after
    // the first proposal (greedy descent); a rate near 1 keeps it a random walk.
    let mean_candidate = |cooling_rate: f64| {
        let values = Mutex::new(Vec::new());
        let recording = |dna: &[PermGene]| {
            let value = circle_tour_length(dna);
            values.lock().unwrap().push(value);
            value
        };
        let config = SimulatedAnnealingConfig {
            max_iterations: 400,
            initial_temperature: Some(1e9),
            cooling_rate: Some(cooling_rate),
            ..Default::default()
        };
        let mut r = rng::make_rng_stream(Some(5), 0, 0);
        let mut individual = shuffled_individual(20, 3, &circle_tour_length);
        let mut ctx = context(&mut r, None, ProblemSolving::Minimization);
        config
            .improve(&mut individual, &recording, &mut ctx)
            .unwrap();
        let values = values.lock().unwrap();
        assert_eq!(values.len(), 400);
        values.iter().sum::<f64>() / values.len() as f64
    };
    let walking = mean_candidate(0.999_999_9);
    let greedy = mean_candidate(1e-300);
    assert!(
        walking > greedy + 5.0,
        "walk mean {walking} should sit far above greedy mean {greedy}"
    );
}

#[test]
fn simulated_annealing_mixed_uses_all_move_types() {
    use genetic_algorithms::operations::PermutationNeighbourhood;
    use std::sync::Mutex;

    // A near random walk accepts (practically) every proposal, so successive
    // evaluated DNAs differ by exactly one move and can be classified.
    let config = SimulatedAnnealingConfig {
        neighbourhood: PermutationNeighbourhood::Mixed,
        max_iterations: 200,
        initial_temperature: Some(1e9),
        cooling_rate: Some(0.999_999_9),
        ..Default::default()
    };
    let mut individual = shuffled_individual(8, 2, &circle_tour_length);
    let seen = Mutex::new((
        individual
            .dna()
            .iter()
            .map(|g| g.value)
            .collect::<Vec<i32>>(),
        [0usize; 4], // swap-like, reverse, insertion, other
    ));
    let classifying = |dna: &[PermGene]| {
        let now: Vec<i32> = dna.iter().map(|g| g.value).collect();
        let mut guard = seen.lock().unwrap();
        let (previous, counts) = &mut *guard;
        let changed: Vec<usize> = (0..now.len()).filter(|&i| now[i] != previous[i]).collect();
        let class = match (changed.first(), changed.last()) {
            (Some(&lo), Some(&hi)) => {
                let before = &previous[lo..=hi];
                let after = &now[lo..=hi];
                let reversed: Vec<i32> = before.iter().rev().copied().collect();
                let mut left = before.to_vec();
                left.rotate_left(1);
                let mut right = before.to_vec();
                right.rotate_right(1);
                if changed.len() == 2 {
                    0
                } else if after == reversed.as_slice() {
                    1
                } else if after == left.as_slice() || after == right.as_slice() {
                    2
                } else {
                    3
                }
            }
            _ => 3,
        };
        counts[class] += 1;
        *previous = now;
        drop(guard);
        circle_tour_length(dna)
    };

    let mut r = rng::make_rng_stream(Some(13), 0, 0);
    let mut ctx = context(&mut r, None, ProblemSolving::Minimization);
    config
        .improve(&mut individual, &classifying, &mut ctx)
        .unwrap();

    let counts = seen.lock().unwrap().1;
    assert!(counts[0] > 0, "no swap-like move seen: {counts:?}");
    assert!(counts[1] > 0, "no reversal seen: {counts:?}");
    assert!(counts[2] > 0, "no insertion seen: {counts:?}");
    assert_eq!(counts[3], 0, "unclassifiable moves: {counts:?}");
    assert_eq!(counts.iter().sum::<usize>(), 200);

    // Mixed on two genes only has Swap and Insertion and stays valid.
    for seed in 0..5u64 {
        let mut individual = shuffled_individual(2, seed, &circle_tour_length);
        let mut r = rng::make_rng_stream(Some(seed), 0, 0);
        let mut ctx = context(&mut r, None, ProblemSolving::Minimization);
        config
            .improve(&mut individual, &circle_tour_length, &mut ctx)
            .unwrap();
        assert_eq!(sorted_values(individual.dna()), vec![0, 1]);
    }
}

#[test]
fn simulated_annealing_expired_deadline_evaluates_nothing() {
    for neighbourhood in every_neighbourhood() {
        for initial_temperature in [None, Some(1.0)] {
            for stored in [
                circle_tour_length(shuffled_individual(10, 1, &circle_tour_length).dna()),
                f64::NAN,
            ] {
                let config = SimulatedAnnealingConfig {
                    initial_temperature,
                    ..sa_config(neighbourhood)
                };
                let calls = AtomicUsize::new(0);
                let counting = |dna: &[PermGene]| {
                    calls.fetch_add(1, Ordering::SeqCst);
                    circle_tour_length(dna)
                };
                let mut individual = shuffled_individual(10, 1, &circle_tour_length);
                individual.set_fitness(stored);
                let before = gene_ids(individual.dna());

                let mut r = rng::make_rng_stream(Some(1), 0, 0);
                let mut ctx = context(
                    &mut r,
                    Some(Instant::now() - Duration::from_secs(1)),
                    ProblemSolving::Minimization,
                );
                let result = config.improve(&mut individual, &counting, &mut ctx);

                assert_eq!(result, Ok(0), "{config:?}");
                assert_eq!(calls.load(Ordering::SeqCst), 0, "{config:?}: evaluated");
                assert_eq!(
                    gene_ids(individual.dna()),
                    before,
                    "{config:?}: DNA changed"
                );
            }
        }
    }
}

#[test]
fn simulated_annealing_stops_at_deadline_in_calibration_and_annealing() {
    let slow = |dna: &[PermGene]| {
        std::thread::sleep(Duration::from_millis(1));
        circle_tour_length(dna)
    };
    // Calibration alone would take far longer than the deadline.
    for initial_temperature in [None, Some(1.0)] {
        let config = SimulatedAnnealingConfig {
            max_iterations: 1_000_000,
            calibration_samples: 1_000_000,
            initial_temperature,
            ..Default::default()
        };
        let mut individual = shuffled_individual(10, 1, &circle_tour_length);
        let mut r = rng::make_rng_stream(Some(1), 0, 0);
        let mut ctx = context(
            &mut r,
            Some(Instant::now() + Duration::from_millis(30)),
            ProblemSolving::Minimization,
        );
        let started = Instant::now();
        config.improve(&mut individual, &slow, &mut ctx).unwrap();
        assert!(
            started.elapsed() < Duration::from_secs(5),
            "{initial_temperature:?}: ignored the deadline"
        );
        assert_eq!(
            individual.fitness(),
            circle_tour_length(individual.dna()),
            "{initial_temperature:?}: stale fitness after the deadline"
        );
    }
}

#[test]
fn simulated_annealing_rejects_invalid_config() {
    let base = SimulatedAnnealingConfig::default();
    let invalid = [
        SimulatedAnnealingConfig {
            target_acceptance: 0.0,
            ..base
        },
        SimulatedAnnealingConfig {
            target_acceptance: 1.0,
            ..base
        },
        SimulatedAnnealingConfig {
            target_acceptance: f64::NAN,
            ..base
        },
        SimulatedAnnealingConfig {
            final_temperature_ratio: 1.5,
            ..base
        },
        SimulatedAnnealingConfig {
            final_temperature_ratio: 0.0,
            ..base
        },
        SimulatedAnnealingConfig {
            cooling_rate: Some(1.0),
            ..base
        },
        SimulatedAnnealingConfig {
            cooling_rate: Some(0.0),
            ..base
        },
        SimulatedAnnealingConfig {
            initial_temperature: Some(-1.0),
            ..base
        },
        SimulatedAnnealingConfig {
            initial_temperature: Some(0.0),
            ..base
        },
        SimulatedAnnealingConfig {
            initial_temperature: Some(f64::NAN),
            ..base
        },
        SimulatedAnnealingConfig {
            initial_temperature: Some(f64::INFINITY),
            ..base
        },
        SimulatedAnnealingConfig {
            calibration_samples: 0,
            initial_temperature: None,
            ..base
        },
    ];
    for config in invalid {
        assert!(
            matches!(config.validate(), Err(GaError::ConfigurationError(_))),
            "{config:?} should be rejected"
        );
        let calls = AtomicUsize::new(0);
        let counting = |dna: &[PermGene]| {
            calls.fetch_add(1, Ordering::SeqCst);
            circle_tour_length(dna)
        };
        let mut individual = shuffled_individual(8, 1, &circle_tour_length);
        let before = gene_ids(individual.dna());
        let mut r = rng::make_rng_stream(Some(1), 0, 0);
        let mut ctx = context(&mut r, None, ProblemSolving::Minimization);
        let result = config.improve(&mut individual, &counting, &mut ctx);
        assert!(
            matches!(result, Err(GaError::ConfigurationError(_))),
            "{config:?}: {result:?}"
        );
        assert_eq!(calls.load(Ordering::SeqCst), 0, "{config:?}: evaluated");
        assert_eq!(gene_ids(individual.dna()), before);
    }

    // calibration_samples == 0 is fine when T0 is fixed.
    let fixed = SimulatedAnnealingConfig {
        calibration_samples: 0,
        initial_temperature: Some(1.0),
        ..base
    };
    assert!(fixed.validate().is_ok());
    assert!(base.validate().is_ok());
    assert!(ChromosomeLocalSearch::<Perm>::requires_permutation(&base));
    assert!(ChromosomeLocalSearch::<Perm>::requires_permutation(
        &SimulatedAnnealing::<PermGene>::new(base)
    ));
}

#[test]
fn simulated_annealing_is_idempotent_for_same_stream() {
    for neighbourhood in every_neighbourhood() {
        let config = sa_config(neighbourhood);
        let original = shuffled_individual(12, 5, &circle_tour_length);
        let mut first = original.clone();
        let mut second = original.clone();

        for individual in [&mut first, &mut second] {
            let mut r = rng::make_rng_stream(Some(11), 2, 0);
            let mut ctx = context(&mut r, None, ProblemSolving::Minimization);
            config
                .improve(individual, &circle_tour_length, &mut ctx)
                .unwrap();
        }

        assert_eq!(
            gene_ids(first.dna()),
            gene_ids(second.dna()),
            "{neighbourhood:?}"
        );
        assert_eq!(
            first.fitness().to_bits(),
            second.fitness().to_bits(),
            "{neighbourhood:?}"
        );
    }
}

#[cfg(feature = "parallel")]
#[test]
fn simulated_annealing_identical_on_1_and_4_threads() {
    use genetic_algorithms::rng::make_rng_stream;
    use rayon::ThreadPoolBuilder;

    let build_inputs = || -> Vec<(Perm, rand::rngs::SmallRng)> {
        (0..16u64)
            .map(|i| {
                (
                    shuffled_individual(15, i, &circle_tour_length),
                    make_rng_stream(Some(7), 3, i),
                )
            })
            .collect()
    };
    let refine = |(mut individual, mut r): (Perm, rand::rngs::SmallRng)| {
        let config = SimulatedAnnealingConfig {
            neighbourhood: genetic_algorithms::operations::PermutationNeighbourhood::Mixed,
            ..Default::default()
        };
        let mut ctx = LocalSearchContext::new(&mut r, 3, None, ProblemSolving::Minimization);
        config
            .improve(&mut individual, &circle_tour_length, &mut ctx)
            .unwrap();
        (gene_ids(individual.dna()), individual.fitness().to_bits())
    };

    let pool1 = ThreadPoolBuilder::new().num_threads(1).build().unwrap();
    let results_1: Vec<_> = pool1.install(|| build_inputs().into_par_iter().map(refine).collect());
    let pool4 = ThreadPoolBuilder::new().num_threads(4).build().unwrap();
    let results_4: Vec<_> = pool4.install(|| build_inputs().into_par_iter().map(refine).collect());

    assert_eq!(results_1.len(), 16);
    assert_eq!(results_1, results_4);
}

// ---------------------------------------------------------------------------
// Phase 89-04: MoveDelta hook
// ---------------------------------------------------------------------------

/// Exact Swap delta for [`displacement`]; `None` for every other move.
fn displacement_swap_delta(dna: &[PermGene], mv: PermutationMove) -> Option<f64> {
    match mv {
        PermutationMove::Swap(i, j) => {
            let (vi, vj) = (dna[i].value, dna[j].value);
            let (i, j) = (i as i32, j as i32);
            let after = (vj - i).abs() + (vi - j).abs();
            let before = (vi - i).abs() + (vj - j).abs();
            Some(f64::from(after - before))
        }
        _ => None,
    }
}

/// Distance between two cities of the circle tour used by [`circle_tour_length`].
fn circle_distance(a: &PermGene, b: &PermGene, n: usize) -> f64 {
    let point = |k: i32| {
        let angle = 2.0 * std::f64::consts::PI * f64::from(k) / n as f64;
        (angle.cos(), angle.sin())
    };
    let (ax, ay) = point(a.value);
    let (bx, by) = point(b.value);
    ((ax - bx).powi(2) + (ay - by).powi(2)).sqrt()
}

/// Exact Reverse delta for a cyclic tour; `None` for Swap and Insert.
fn circle_reverse_delta(dna: &[PermGene], mv: PermutationMove) -> Option<f64> {
    let n = dna.len();
    match mv {
        PermutationMove::Reverse(i, j) if i == 0 && j == n - 1 => Some(0.0),
        PermutationMove::Reverse(i, j) => {
            let a = &dna[(i + n - 1) % n];
            let b = &dna[i];
            let c = &dna[j];
            let d = &dna[(j + 1) % n];
            Some(
                circle_distance(a, c, n) + circle_distance(b, d, n)
                    - circle_distance(a, b, n)
                    - circle_distance(c, d, n),
            )
        }
        _ => None,
    }
}

fn swap_hc_config() -> PermutationHillClimbingConfig {
    PermutationHillClimbingConfig {
        neighbourhood: PermutationNeighbourhood::Swap,
        ..Default::default()
    }
}

fn two_opt_sa_config() -> SimulatedAnnealingConfig {
    SimulatedAnnealingConfig {
        neighbourhood: PermutationNeighbourhood::TwoOpt,
        max_iterations: 300,
        ..Default::default()
    }
}

const SCRAMBLED: [i32; 12] = [5, 11, 2, 8, 0, 9, 3, 10, 1, 7, 4, 6];

/// A scrambled tour individual with its fitness set from `fitness_fn`.
fn scrambled_tour(fitness_fn: &dyn Fn(&[PermGene]) -> f64) -> Perm {
    let mut individual = perm_individual(&SCRAMBLED);
    let f = fitness_fn(individual.dna());
    individual.set_fitness(f);
    individual
}

fn values(dna: &[PermGene]) -> Vec<i32> {
    dna.iter().map(|g| g.value).collect()
}

#[test]
fn delta_hook_used_and_counted_inside_ga() {
    const N: usize = 20;
    let alphabet: Vec<i32> = (0..N as i32).collect();
    let operator = PermutationHillClimbing::<PermGene>::new(swap_hc_config())
        .with_delta(Arc::new(displacement_swap_delta));
    assert!(operator.has_delta());

    let mut ga = Ga::<Perm>::new()
        .with_population_size(20)
        .with_max_generations(5)
        .with_problem_solving(ProblemSolving::Minimization)
        .with_selection_method(Selection::Tournament)
        .with_crossover_method(Crossover::Order)
        .with_mutation_method(Mutation::Swap)
        .with_survivor_method(Survivor::Fitness)
        .with_initialization_fn(move |_n, _| unique_random_initialization(&alphabet))
        .with_fitness_fn(displacement)
        .with_rng_seed(23)
        .with_local_search_operator(Arc::new(operator))
        .build()
        .expect("GA build should succeed");

    let best = ga
        .run()
        .expect("GA run should succeed")
        .best_chromosome
        .clone();

    let stats = ga
        .stats()
        .iter()
        .filter_map(|generation| generation.local_search.as_ref())
        .collect::<Vec<_>>();
    assert!(
        !stats.is_empty(),
        "no generation reported local search stats"
    );
    assert!(
        stats.iter().any(|s| s.delta_evaluations > 0),
        "the hook was never used: {stats:?}"
    );
    assert_eq!(
        sorted_values(best.dna()),
        (0..N as i32).collect::<Vec<i32>>()
    );
    assert_eq!(best.fitness(), displacement(best.dna()));
}

#[test]
fn delta_hook_reduces_full_evaluations_direct_call() {
    let calls_plain = AtomicUsize::new(0);
    let plain_fn = |dna: &[PermGene]| {
        calls_plain.fetch_add(1, Ordering::SeqCst);
        displacement(dna)
    };
    let mut plain = scrambled_tour(&displacement);
    let mut r = rng::make_rng_stream(Some(9), 0, 0);
    let mut ctx = context(&mut r, None, ProblemSolving::Minimization);
    PermutationHillClimbing::<PermGene>::new(swap_hc_config())
        .improve(&mut plain, &plain_fn, &mut ctx)
        .expect("plain run");
    assert_eq!(ctx.delta_evaluations(), 0);

    let calls_hook = AtomicUsize::new(0);
    let hook_fn = |dna: &[PermGene]| {
        calls_hook.fetch_add(1, Ordering::SeqCst);
        displacement(dna)
    };
    let mut hooked = scrambled_tour(&displacement);
    let mut r = rng::make_rng_stream(Some(9), 0, 0);
    let mut ctx = context(&mut r, None, ProblemSolving::Minimization);
    PermutationHillClimbing::<PermGene>::new(swap_hc_config())
        .with_delta(Arc::new(displacement_swap_delta))
        .improve(&mut hooked, &hook_fn, &mut ctx)
        .expect("hooked run");

    assert!(ctx.delta_evaluations() > 0);
    assert_eq!(values(hooked.dna()), values(plain.dna()));
    assert_eq!(hooked.fitness(), plain.fitness());
    assert_eq!(hooked.fitness(), displacement(hooked.dna()));
    let (plain_calls, hook_calls) = (
        calls_plain.load(Ordering::SeqCst),
        calls_hook.load(Ordering::SeqCst),
    );
    assert!(
        hook_calls < plain_calls,
        "hook must save full evaluations: {hook_calls} vs {plain_calls}"
    );
    assert_eq!(hook_calls, 1, "exactly one verifying full evaluation");
}

#[test]
fn delta_hook_simulated_annealing_reverse_exact() {
    let start = scrambled_tour(&circle_tour_length);
    let start_fitness = start.fitness();
    let mut individual = start.clone();
    let mut r = rng::make_rng_stream(Some(4), 0, 0);
    let mut ctx = context(&mut r, None, ProblemSolving::Minimization);
    let operator = SimulatedAnnealing::<PermGene>::new(two_opt_sa_config())
        .with_delta(Arc::new(circle_reverse_delta));
    operator
        .improve(&mut individual, &circle_tour_length, &mut ctx)
        .expect("annealing should succeed");

    assert!(ctx.delta_evaluations() > 0);
    assert_eq!(
        sorted_values(individual.dna()),
        (0..12).collect::<Vec<i32>>()
    );
    assert_eq!(individual.fitness(), circle_tour_length(individual.dna()));
    assert!(individual.fitness() <= start_fitness);
    assert!(
        individual.fitness() < start_fitness,
        "an exact hook on a scrambled tour must improve it"
    );
}

#[test]
fn delta_hook_none_matches_no_hook() {
    let none_hook = |_dna: &[PermGene], _mv: PermutationMove| -> Option<f64> { None };

    // Hill climbing.
    let mut plain = scrambled_tour(&circle_tour_length);
    let mut r = rng::make_rng_stream(Some(11), 0, 0);
    let mut ctx = context(&mut r, None, ProblemSolving::Minimization);
    PermutationHillClimbing::<PermGene>::new(PermutationHillClimbingConfig::default())
        .improve(&mut plain, &circle_tour_length, &mut ctx)
        .unwrap();

    let mut hooked = scrambled_tour(&circle_tour_length);
    let mut r = rng::make_rng_stream(Some(11), 0, 0);
    let mut ctx = context(&mut r, None, ProblemSolving::Minimization);
    PermutationHillClimbing::<PermGene>::new(PermutationHillClimbingConfig::default())
        .with_delta(Arc::new(none_hook))
        .improve(&mut hooked, &circle_tour_length, &mut ctx)
        .unwrap();
    assert_eq!(ctx.delta_evaluations(), 0);
    assert_eq!(values(hooked.dna()), values(plain.dna()));
    assert_eq!(hooked.fitness(), plain.fitness());

    // Simulated annealing.
    let mut plain = scrambled_tour(&circle_tour_length);
    let mut r = rng::make_rng_stream(Some(11), 0, 0);
    let mut ctx = context(&mut r, None, ProblemSolving::Minimization);
    SimulatedAnnealing::<PermGene>::new(two_opt_sa_config())
        .improve(&mut plain, &circle_tour_length, &mut ctx)
        .unwrap();

    let mut hooked = scrambled_tour(&circle_tour_length);
    let mut r = rng::make_rng_stream(Some(11), 0, 0);
    let mut ctx = context(&mut r, None, ProblemSolving::Minimization);
    SimulatedAnnealing::<PermGene>::new(two_opt_sa_config())
        .with_delta(Arc::new(none_hook))
        .improve(&mut hooked, &circle_tour_length, &mut ctx)
        .unwrap();
    assert_eq!(ctx.delta_evaluations(), 0);
    assert_eq!(values(hooked.dna()), values(plain.dna()));
    assert_eq!(hooked.fitness(), plain.fitness());
}

/// A hook that counts its calls and answers an exact-looking `Some(-1.0)`.
fn counting_hook(calls: &Arc<AtomicUsize>) -> Arc<dyn MoveDelta<PermGene>> {
    let calls = Arc::clone(calls);
    Arc::new(move |_dna: &[PermGene], _mv: PermutationMove| {
        calls.fetch_add(1, Ordering::SeqCst);
        Some(-1.0)
    })
}

#[test]
fn delta_hook_ignored_when_penalties_active() {
    let calls = Arc::new(AtomicUsize::new(0));

    let mut individual = scrambled_tour(&circle_tour_length);
    let mut r = rng::make_rng_stream(Some(2), 0, 0);
    let mut ctx = context(&mut r, None, ProblemSolving::Minimization).with_penalties_active(true);
    PermutationHillClimbing::<PermGene>::new(PermutationHillClimbingConfig::default())
        .with_delta(counting_hook(&calls))
        .improve(&mut individual, &circle_tour_length, &mut ctx)
        .unwrap();
    assert_eq!(
        calls.load(Ordering::SeqCst),
        0,
        "hill climbing called the hook"
    );
    assert_eq!(ctx.delta_evaluations(), 0);
    assert_eq!(individual.fitness(), circle_tour_length(individual.dna()));

    let mut individual = scrambled_tour(&circle_tour_length);
    let mut r = rng::make_rng_stream(Some(2), 0, 0);
    let mut ctx = context(&mut r, None, ProblemSolving::Minimization).with_penalties_active(true);
    SimulatedAnnealing::<PermGene>::new(two_opt_sa_config())
        .with_delta(counting_hook(&calls))
        .improve(&mut individual, &circle_tour_length, &mut ctx)
        .unwrap();
    assert_eq!(calls.load(Ordering::SeqCst), 0, "annealing called the hook");
    assert_eq!(ctx.delta_evaluations(), 0);
    assert_eq!(individual.fitness(), circle_tour_length(individual.dna()));
}

#[test]
fn delta_hook_ignored_when_penalties_active_in_ga() {
    const N: usize = 12;
    let alphabet: Vec<i32> = (0..N as i32).collect();
    let calls = Arc::new(AtomicUsize::new(0));
    let operator =
        PermutationHillClimbing::<PermGene>::new(PermutationHillClimbingConfig::default())
            .with_delta(counting_hook(&calls));

    let mut ga = Ga::<Perm>::new()
        .with_population_size(20)
        .with_max_generations(4)
        .with_problem_solving(ProblemSolving::Minimization)
        .with_selection_method(Selection::Tournament)
        .with_crossover_method(Crossover::Order)
        .with_mutation_method(Mutation::Inversion)
        .with_survivor_method(Survivor::Fitness)
        .with_initialization_fn(move |_n, _| unique_random_initialization(&alphabet))
        .with_fitness_fn(circle_tour_length)
        .with_constraint_fns(vec![|dna: &[PermGene]| {
            if dna[0].value == 0 {
                0.0
            } else {
                1.0
            }
        }])
        .with_penalty_strategy(genetic_algorithms::PenaltyStrategy::Static { coefficient: 5.0 })
        .with_rng_seed(5)
        .with_local_search_operator(Arc::new(operator))
        .build()
        .expect("GA build should succeed");
    ga.run().expect("GA run should succeed");

    let stats = ga
        .stats()
        .iter()
        .filter_map(|generation| generation.local_search.as_ref())
        .collect::<Vec<_>>();
    assert!(!stats.is_empty(), "local search never ran");
    assert!(stats.iter().all(|s| s.delta_evaluations == 0));
    assert!(stats.iter().any(|s| s.evaluations > 0));
    assert_eq!(calls.load(Ordering::SeqCst), 0, "the hook must stay unused");
}

#[test]
fn delta_hook_lying_hook_keeps_fitness_current() {
    let lie = |_dna: &[PermGene], _mv: PermutationMove| Some(-1000.0);

    let start = scrambled_tour(&circle_tour_length);
    let start_fitness = start.fitness();

    let mut individual = start.clone();
    let mut r = rng::make_rng_stream(Some(6), 0, 0);
    let mut ctx = context(&mut r, None, ProblemSolving::Minimization);
    PermutationHillClimbing::<PermGene>::new(PermutationHillClimbingConfig::default())
        .with_delta(Arc::new(lie))
        .improve(&mut individual, &circle_tour_length, &mut ctx)
        .unwrap();
    assert!(ctx.delta_evaluations() > 0);
    assert_eq!(individual.fitness(), circle_tour_length(individual.dna()));
    assert!(individual.fitness() <= start_fitness);
    assert_eq!(
        sorted_values(individual.dna()),
        (0..12).collect::<Vec<i32>>()
    );

    let mut individual = start.clone();
    let mut r = rng::make_rng_stream(Some(6), 0, 0);
    let mut ctx = context(&mut r, None, ProblemSolving::Minimization);
    SimulatedAnnealing::<PermGene>::new(two_opt_sa_config())
        .with_delta(Arc::new(lie))
        .improve(&mut individual, &circle_tour_length, &mut ctx)
        .unwrap();
    assert!(ctx.delta_evaluations() > 0);
    assert_eq!(individual.fitness(), circle_tour_length(individual.dna()));
    assert!(individual.fitness() <= start_fitness);
    assert_eq!(
        sorted_values(individual.dna()),
        (0..12).collect::<Vec<i32>>()
    );
}

#[test]
fn delta_hook_nan_never_accepted() {
    let nan = |_dna: &[PermGene], _mv: PermutationMove| Some(f64::NAN);
    let inf = |_dna: &[PermGene], _mv: PermutationMove| Some(f64::NEG_INFINITY);

    let start = scrambled_tour(&circle_tour_length);
    let start_fitness = start.fitness();

    for hook in [
        Arc::new(nan) as Arc<dyn MoveDelta<PermGene>>,
        Arc::new(inf) as Arc<dyn MoveDelta<PermGene>>,
    ] {
        let mut individual = start.clone();
        let mut r = rng::make_rng_stream(Some(8), 0, 0);
        let mut ctx = context(&mut r, None, ProblemSolving::Minimization);
        let accepted =
            PermutationHillClimbing::<PermGene>::new(PermutationHillClimbingConfig::default())
                .with_delta(Arc::clone(&hook))
                .improve(&mut individual, &circle_tour_length, &mut ctx)
                .unwrap();
        assert_eq!(accepted, 0);
        assert_eq!(values(individual.dna()), SCRAMBLED.to_vec());
        assert_eq!(individual.fitness(), start_fitness);

        let mut individual = start.clone();
        let mut r = rng::make_rng_stream(Some(8), 0, 0);
        let mut ctx = context(&mut r, None, ProblemSolving::Minimization);
        SimulatedAnnealing::<PermGene>::new(two_opt_sa_config())
            .with_delta(hook)
            .improve(&mut individual, &circle_tour_length, &mut ctx)
            .unwrap();
        assert_eq!(values(individual.dna()), SCRAMBLED.to_vec());
        assert_eq!(individual.fitness(), start_fitness);
    }
}
