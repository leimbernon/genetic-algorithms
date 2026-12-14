// Pre-existing test file with clippy allowances for phase gate
#![allow(unused_variables, dead_code)]

use genetic_algorithms::chromosomes::Range as RangeChromosome;
use genetic_algorithms::configuration::{LocalSearchConfiguration, ProblemSolving};
use genetic_algorithms::error::GaError;
use genetic_algorithms::ga::Ga;
use genetic_algorithms::genotypes::Range as RangeGene;
use genetic_algorithms::operations::{
    factory, factory_with_config, Crossover, GaussianParams, HillClimbingConfig, LocalSearch,
    LocalSearchApplicationStrategy, LocalSearchContext, LocalSearchMode, Mutation, Selection,
    Survivor,
};
use genetic_algorithms::traits::{
    ChromosomeT, ConfigurationT, CrossoverConfig, LinearChromosome, LocalSearchConfig,
    LocalSearchOperator, MutationConfig, SelectionConfig, StoppingConfig, VectorFitness,
};
use genetic_algorithms::BatchFitnessEvaluator;
use std::borrow::Cow;
use std::sync::Arc;

/// Sphere function: sum of squares — minimum at 0.0.
fn sphere_fitness(dna: &[RangeGene<f64>]) -> f64 {
    dna.iter().map(|g| g.value() * g.value()).sum()
}

/// Helper to build a minimal GA without any fitness source.
fn base_ga() -> Ga<genetic_algorithms::chromosomes::Range<f64>> {
    let alleles = vec![RangeGene::new(0, vec![(-5.12_f64, 5.12_f64)], 0.0)];
    Ga::new()
        .with_population_size(30)
        .with_chromosome_length(genetic_algorithms::ChromosomeLength::Fixed(10))
        .with_max_generations(10)
        .with_problem_solving(ProblemSolving::Minimization)
        .with_selection_method(Selection::Tournament)
        .with_crossover_method(Crossover::Uniform)
        .with_mutation_method(Mutation::Gaussian(GaussianParams { sigma: None }))
        .with_survivor_method(Survivor::Fitness)
        .with_alleles(alleles)
        .with_initialization_fn(
            genetic_algorithms::initializers::range_random_initialization::<f64>,
        )
}

/// Helper to build a minimal GA with local search configured.
fn make_ga() -> Ga<genetic_algorithms::chromosomes::Range<f64>> {
    base_ga().with_fitness_fn(sphere_fitness)
}

#[test]
fn test_local_search_all_offspring() {
    let mut ga = make_ga()
        .with_local_search(LocalSearch::HillClimbing)
        .with_local_search_configuration(LocalSearchConfiguration {
            application_strategy: LocalSearchApplicationStrategy::AllOffspring,
            mode: LocalSearchMode::Lamarckian,
            ..Default::default()
        })
        .build()
        .expect("GA build should succeed");

    let population = ga.run().expect("GA run should succeed");
    let best = &population.best_chromosome;
    assert!(
        best.fitness().is_finite(),
        "Best fitness must be finite: {}",
        best.fitness()
    );
    assert!(
        best.fitness() >= 0.0,
        "Sphere fitness should be non-negative: {}",
        best.fitness()
    );
}

#[test]
fn test_local_search_best_n() {
    let mut ga = make_ga()
        .with_local_search(LocalSearch::HillClimbing)
        .with_local_search_configuration(LocalSearchConfiguration {
            application_strategy: LocalSearchApplicationStrategy::BestN { n: 3 },
            mode: LocalSearchMode::Lamarckian,
            ..Default::default()
        })
        .build()
        .expect("GA build should succeed");

    let population = ga.run().expect("GA run should succeed");
    let best = &population.best_chromosome;
    assert!(
        best.fitness().is_finite(),
        "Best fitness must be finite: {}",
        best.fitness()
    );
}

#[test]
fn test_local_search_probabilistic() {
    let mut ga = make_ga()
        .with_local_search(LocalSearch::HillClimbing)
        .with_local_search_configuration(LocalSearchConfiguration {
            application_strategy: LocalSearchApplicationStrategy::Probabilistic {
                probability: 1.0,
            },
            mode: LocalSearchMode::Lamarckian,
            ..Default::default()
        })
        .build()
        .expect("GA build should succeed");

    let population = ga.run().expect("GA run should succeed");
    let best = &population.best_chromosome;
    assert!(
        best.fitness().is_finite(),
        "Best fitness must be finite: {}",
        best.fitness()
    );
}

#[test]
fn test_local_search_every_n_generations() {
    let mut ga = make_ga()
        .with_local_search(LocalSearch::HillClimbing)
        .with_local_search_configuration(LocalSearchConfiguration {
            application_strategy: LocalSearchApplicationStrategy::EveryNGenerations { interval: 2 },
            mode: LocalSearchMode::Lamarckian,
            ..Default::default()
        })
        .build()
        .expect("GA build should succeed");

    let population = ga.run().expect("GA run should succeed");
    let best = &population.best_chromosome;
    assert!(
        best.fitness().is_finite(),
        "Best fitness must be finite: {}",
        best.fitness()
    );
}

#[test]
fn test_local_search_baldwinian() {
    let mut ga = make_ga()
        .with_local_search(LocalSearch::HillClimbing)
        .with_local_search_configuration(LocalSearchConfiguration {
            application_strategy: LocalSearchApplicationStrategy::AllOffspring,
            mode: LocalSearchMode::Baldwinian,
            ..Default::default()
        })
        .build()
        .expect("GA build should succeed");

    let population = ga.run().expect("GA run should succeed");
    let best = &population.best_chromosome;
    assert!(
        best.fitness().is_finite(),
        "Best fitness must be finite: {}",
        best.fitness()
    );
}

#[test]
fn test_local_search_not_configured() {
    // No with_local_search or with_local_search_configuration — zero overhead path
    let mut ga = make_ga()
        .build()
        .expect("GA build should succeed without local search");

    let population = ga
        .run()
        .expect("GA run should succeed without local search");
    let best = &population.best_chromosome;
    assert!(
        best.fitness().is_finite(),
        "Best fitness must be finite without local search: {}",
        best.fitness()
    );
}

// ---------------------------------------------------------------------------
// Migrated from src/operations/local_search.rs (inline #[cfg(test)] block)
// ---------------------------------------------------------------------------

/// Simple quadratic fitness: sum of squares.
fn quadratic(dna: &[RangeGene<f64>]) -> f64 {
    dna.iter().map(|g| g.value * g.value).sum::<f64>()
}

#[test]
fn test_hill_climbing_returns_improvements_count() {
    let genes: Vec<RangeGene<f64>> = (0..5)
        .map(|i| RangeGene::new(i, vec![(-10.0, 10.0)], 8.0))
        .collect();
    let mut chromo = RangeChromosome::<f64>::new();
    chromo.set_dna(Cow::Owned(genes));
    chromo.set_fitness(quadratic(chromo.dna()));

    let config = HillClimbingConfig {
        step_size: 1.0,
        max_iterations: 50,
    };
    let result = config.improve(&mut chromo, &quadratic);
    assert!(result.is_ok());
    let improvements = result.unwrap();
    assert!(improvements > 0, "expected at least one improvement");
    // Fitness should be lower (minimization) after hill climbing
    assert!(
        chromo.fitness() < 400.0,
        "fitness should improve: {}",
        chromo.fitness()
    );
}

#[test]
fn test_hill_climbing_unsupported_type() {
    use genetic_algorithms::chromosomes::Binary as BinaryChromosome;
    use genetic_algorithms::genotypes::Binary as BinaryGene;

    let mut chromo = BinaryChromosome::new();
    let result = HillClimbingConfig::default().improve(&mut chromo, &|_: &[BinaryGene]| 0.0);
    assert!(result.is_err());
    match result {
        Err(GaError::LocalSearchError(msg)) => {
            assert!(msg.contains("HillClimbing"));
        }
        _ => panic!("expected LocalSearchError"),
    }
}

#[test]
fn test_hill_climbing_empty_dna() {
    let mut chromo = RangeChromosome::<f64>::new();
    let result = HillClimbingConfig::default().improve(&mut chromo, &quadratic);
    assert!(result.is_ok());
    assert_eq!(result.unwrap(), 0);
}

#[test]
fn test_local_search_application_strategy_default() {
    let strategy = LocalSearchApplicationStrategy::default();
    assert!(matches!(
        strategy,
        LocalSearchApplicationStrategy::AllOffspring
    ));
}

#[test]
fn test_local_search_mode_default() {
    let mode = LocalSearchMode::default();
    assert!(matches!(mode, LocalSearchMode::Lamarckian));
}

#[test]
fn test_factory_returns_enum() {
    let op = factory(LocalSearch::HillClimbing);
    assert_eq!(op, LocalSearch::HillClimbing);
}

#[test]
fn test_factory_with_config() {
    let config = HillClimbingConfig {
        step_size: 0.01,
        max_iterations: 10,
    };
    let result = factory_with_config(LocalSearch::HillClimbing, config);
    // factory_with_config returns HillClimbingConfig which implements LocalSearchOperator
    let mut chromo = RangeChromosome::<f64>::new();
    let improve_result = result.improve(&mut chromo, &|_: &[RangeGene<f64>]| 0.0);
    assert!(improve_result.is_ok());
}

// ---------------------------------------------------------------------------
// Phase 87-04: build-time checks and error propagation
// ---------------------------------------------------------------------------

type Sphere = RangeChromosome<f64>;

/// Batch evaluator that scores every chromosome with the sphere function.
struct BatchSphere;

impl BatchFitnessEvaluator<Sphere> for BatchSphere {
    fn evaluate_batch(&self, chromosomes: &[Sphere]) -> Vec<f64> {
        chromosomes
            .iter()
            .map(|c| sphere_fitness(c.dna()))
            .collect()
    }
}

/// Moves every gene far from the optimum, stores a fitness that matches nothing,
/// then fails.
struct ScrambleThenFail;

impl genetic_algorithms::traits::ChromosomeLocalSearch<Sphere> for ScrambleThenFail {
    fn improve(
        &self,
        individual: &mut Sphere,
        _fitness_fn: &(dyn Fn(&[RangeGene<f64>]) -> f64 + Sync),
        _ctx: &mut LocalSearchContext<'_>,
    ) -> Result<usize, GaError> {
        for gene in individual.dna_mut() {
            gene.value = 4.0;
        }
        individual.set_fitness(-12345.0);
        Err(GaError::LocalSearchError("boom".into()))
    }
}

/// Returns without touching anything.
struct DoNothing;

impl<U: LinearChromosome> genetic_algorithms::traits::ChromosomeLocalSearch<U> for DoNothing {
    fn improve(
        &self,
        _individual: &mut U,
        _fitness_fn: &(dyn Fn(&[U::Gene]) -> f64 + Sync),
        _ctx: &mut LocalSearchContext<'_>,
    ) -> Result<usize, GaError> {
        Ok(0)
    }
}

#[test]
fn ls_build_rejects_hill_climbing_on_binary() {
    use genetic_algorithms::chromosomes::Binary as BinaryChromosome;
    use genetic_algorithms::genotypes::Binary as BinaryGene;

    let result = Ga::<BinaryChromosome>::new()
        .with_population_size(10)
        .with_chromosome_length(genetic_algorithms::ChromosomeLength::Fixed(8))
        .with_max_generations(3)
        .with_problem_solving(ProblemSolving::Maximization)
        .with_selection_method(Selection::Tournament)
        .with_crossover_method(Crossover::Uniform)
        .with_mutation_method(Mutation::BitFlip)
        .with_survivor_method(Survivor::Fitness)
        .with_initialization_fn(genetic_algorithms::initializers::binary_random_initialization)
        .with_fitness_fn(|dna: &[BinaryGene]| dna.iter().filter(|g| g.value).count() as f64)
        .with_local_search(LocalSearch::HillClimbing)
        .build();

    match result {
        Err(GaError::ConfigurationError(message)) => {
            assert!(message.contains("HillClimbing"), "{message}");
            assert!(message.contains("Binary"), "{message}");
            assert!(message.contains("Range<f64>"), "{message}");
        }
        other => panic!("expected ConfigurationError, got {:?}", other.err()),
    }
}

#[test]
fn ls_build_rejects_batch_evaluator_without_fitness_fn() {
    let with_enum = base_ga()
        .with_batch_evaluator(Arc::new(BatchSphere))
        .with_local_search(LocalSearch::HillClimbing)
        .build();
    match with_enum {
        Err(GaError::ConfigurationError(message)) => {
            assert!(message.contains("with_fitness_fn"), "{message}");
            assert!(message.contains("with_batch_evaluator"), "{message}");
        }
        other => panic!("enum: expected ConfigurationError, got {:?}", other.err()),
    }

    let with_custom = base_ga()
        .with_batch_evaluator(Arc::new(BatchSphere))
        .with_local_search_operator(Arc::new(DoNothing))
        .build();
    match with_custom {
        Err(GaError::ConfigurationError(message)) => {
            assert!(message.contains("with_fitness_fn"), "{message}");
        }
        other => panic!("custom: expected ConfigurationError, got {:?}", other.err()),
    }
}

#[test]
fn ls_build_accepts_custom_operator_on_any_type() {
    use genetic_algorithms::chromosomes::Binary as BinaryChromosome;
    use genetic_algorithms::genotypes::Binary as BinaryGene;

    let mut ga = Ga::<BinaryChromosome>::new()
        .with_population_size(10)
        .with_chromosome_length(genetic_algorithms::ChromosomeLength::Fixed(8))
        .with_max_generations(3)
        .with_problem_solving(ProblemSolving::Maximization)
        .with_selection_method(Selection::Tournament)
        .with_crossover_method(Crossover::Uniform)
        .with_mutation_method(Mutation::BitFlip)
        .with_survivor_method(Survivor::Fitness)
        .with_initialization_fn(genetic_algorithms::initializers::binary_random_initialization)
        .with_fitness_fn(|dna: &[BinaryGene]| dna.iter().filter(|g| g.value).count() as f64)
        .with_local_search_operator(Arc::new(HillClimbingConfig::default()))
        .build()
        .expect("a custom operator is not type-checked at build");

    match ga.run() {
        Err(GaError::LocalSearchError(message)) => {
            assert!(message.contains("HillClimbing"), "{message}");
        }
        other => panic!("expected LocalSearchError, got {:?}", other.err()),
    }
}

#[test]
fn ls_error_stops_run_and_keeps_population_consistent() {
    for mode in [LocalSearchMode::Lamarckian, LocalSearchMode::Baldwinian] {
        let mut ga = make_ga()
            .with_local_search_operator(Arc::new(ScrambleThenFail))
            .with_local_search_configuration(LocalSearchConfiguration {
                mode,
                ..Default::default()
            })
            .build()
            .expect("GA build should succeed");

        match ga.run() {
            Err(GaError::LocalSearchError(message)) => assert_eq!(message, "boom", "{mode:?}"),
            other => panic!(
                "{mode:?}: expected the operator error, got {:?}",
                other.err()
            ),
        }
        assert!(!ga.population.chromosomes.is_empty());
        for chromosome in &ga.population.chromosomes {
            assert_eq!(
                chromosome.fitness(),
                sphere_fitness(chromosome.dna()),
                "{mode:?}: a failed step must not leave a stale fitness behind"
            );
        }
    }
}

#[test]
fn ls_error_stops_lexicase_run() {
    use crate::structures::{Gene, MultiCaseChromosome};

    /// Reverses the DNA and stores a fitness that matches nothing, then fails.
    struct ScrambleThenFailMultiCase;

    impl genetic_algorithms::traits::ChromosomeLocalSearch<MultiCaseChromosome>
        for ScrambleThenFailMultiCase
    {
        fn improve(
            &self,
            individual: &mut MultiCaseChromosome,
            _fitness_fn: &(dyn Fn(&[Gene]) -> f64 + Sync),
            _ctx: &mut LocalSearchContext<'_>,
        ) -> Result<usize, GaError> {
            individual.dna_mut().reverse();
            individual.dna_mut()[0].id = 99;
            individual.set_fitness(-12345.0);
            Err(GaError::LocalSearchError("boom".into()))
        }
    }

    let alleles: Vec<Gene> = (1..=8).map(|id| Gene { id }).collect();
    let mut ga = Ga::<MultiCaseChromosome>::new()
        .with_rng_seed(42)
        .with_selection_method(Selection::Lexicase)
        .with_number_of_couples(10)
        .with_population_size(20)
        .with_chromosome_length(genetic_algorithms::ChromosomeLength::Fixed(4))
        .with_alleles(alleles)
        .with_max_generations(5)
        .with_fitness_fn(|_dna: &[Gene]| 0.0)
        .with_initialization_fn(
            genetic_algorithms::initializers::generic_random_initialization::<MultiCaseChromosome>,
        )
        .with_local_search_operator(Arc::new(ScrambleThenFailMultiCase))
        .build()
        .expect("GA build should succeed");

    match ga.run_lexicase() {
        Err(GaError::LocalSearchError(message)) => assert_eq!(message, "boom"),
        other => panic!("expected the operator error, got {:?}", other.err()),
    }
    for chromosome in &ga.population.chromosomes {
        let ids: Vec<f64> = chromosome.dna().iter().map(|g| f64::from(g.id)).collect();
        let mean = ids.iter().sum::<f64>() / ids.len() as f64;
        assert_eq!(chromosome.fitness(), mean);
        assert_eq!(chromosome.fitness_values(), ids.as_slice());
    }
}

#[test]
fn ls_error_missing_fitness_fn_without_build() {
    // build() would reject this configuration, so skip it. It also derives the
    // number of couples, which is therefore set by hand.
    let mut ga = base_ga()
        .with_number_of_couples(15)
        .with_batch_evaluator(Arc::new(BatchSphere))
        .with_local_search_operator(Arc::new(DoNothing));

    match ga.run() {
        Err(GaError::ConfigurationError(message)) => {
            assert!(message.contains("fitness function"), "{message}");
        }
        other => panic!("expected ConfigurationError, got {:?}", other.err()),
    }
}

// ---------------------------------------------------------------------------
// Phase 87-04: checkpoint resume keeps the builder's local search
// ---------------------------------------------------------------------------

/// Counts its calls and leaves the individual alone.
#[cfg(feature = "serde")]
#[derive(Default)]
struct CountingNoop {
    calls: std::sync::atomic::AtomicUsize,
}

#[cfg(feature = "serde")]
impl<U: LinearChromosome> genetic_algorithms::traits::ChromosomeLocalSearch<U> for CountingNoop {
    fn improve(
        &self,
        _individual: &mut U,
        _fitness_fn: &(dyn Fn(&[U::Gene]) -> f64 + Sync),
        _ctx: &mut LocalSearchContext<'_>,
    ) -> Result<usize, GaError> {
        self.calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Ok(0)
    }
}

/// Process-unique temporary checkpoint path.
#[cfg(feature = "serde")]
fn resume_path(name: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!("ga_ls_resume_{name}_{}.json", std::process::id()))
}

#[cfg(feature = "serde")]
#[test]
fn ls_resume_keeps_builder_operator() {
    use crate::structures::{Gene, MultiCaseChromosome};
    use genetic_algorithms::checkpoint::{save_checkpoint, Checkpoint};
    use std::sync::atomic::Ordering;

    // run(): checkpoint saved by a run without local search.
    let path = resume_path("operator_run");
    let mut first = make_ga().build().expect("GA build should succeed");
    let population = first.run().expect("first run").clone();
    let checkpoint = Checkpoint {
        population,
        configuration: first.configuration.clone(),
        generation: 10,
        stats: first.stats().to_vec(),
    };
    save_checkpoint(&checkpoint, &path).expect("save checkpoint");

    let operator = Arc::new(CountingNoop::default());
    let mut resumed = make_ga()
        .with_max_generations(3)
        .with_checkpoint(path.clone())
        .with_local_search_operator(operator.clone())
        .build()
        .expect("GA build should succeed");
    resumed.run().expect("resumed run");
    let _ = std::fs::remove_file(&path);
    assert!(
        operator.calls.load(Ordering::SeqCst) > 0,
        "the operator must run after a resume, run()"
    );

    // run_lexicase(): same trap in the second run loop.
    let path = resume_path("operator_lexicase");
    let multi_case = || {
        let alleles: Vec<Gene> = (1..=8).map(|id| Gene { id }).collect();
        Ga::<MultiCaseChromosome>::new()
            .with_rng_seed(42)
            .with_selection_method(Selection::Lexicase)
            .with_number_of_couples(10)
            .with_population_size(20)
            .with_chromosome_length(genetic_algorithms::ChromosomeLength::Fixed(4))
            .with_alleles(alleles)
            .with_max_generations(5)
            .with_fitness_fn(|_dna: &[Gene]| 0.0)
            .with_initialization_fn(
                genetic_algorithms::initializers::generic_random_initialization::<
                    MultiCaseChromosome,
                >,
            )
    };
    let mut first = multi_case().build().expect("GA build should succeed");
    let population = first.run_lexicase().expect("first run").clone();
    let checkpoint = Checkpoint {
        population,
        configuration: first.configuration.clone(),
        generation: 5,
        stats: first.stats().to_vec(),
    };
    save_checkpoint(&checkpoint, &path).expect("save checkpoint");

    let operator = Arc::new(CountingNoop::default());
    let mut resumed = multi_case()
        .with_max_generations(3)
        .with_checkpoint(path.clone())
        .with_local_search_operator(operator.clone())
        .build()
        .expect("GA build should succeed");
    resumed.run_lexicase().expect("resumed run");
    let _ = std::fs::remove_file(&path);
    assert!(
        operator.calls.load(Ordering::SeqCst) > 0,
        "the operator must run after a resume, run_lexicase()"
    );
}

#[cfg(feature = "serde")]
#[test]
fn ls_resume_without_builder_config_uses_checkpoint() {
    use genetic_algorithms::checkpoint::{save_checkpoint, Checkpoint};
    use std::sync::atomic::{AtomicUsize, Ordering};

    // Saves a checkpoint after a short run, with or without local search.
    let save = |name: &str, with_local_search: bool| -> std::path::PathBuf {
        let path = resume_path(name);
        let mut ga = if with_local_search {
            make_ga().with_local_search(LocalSearch::HillClimbing)
        } else {
            make_ga()
        }
        .build()
        .expect("GA build should succeed");
        let population = ga.run().expect("first run").clone();
        let checkpoint = Checkpoint {
            population,
            configuration: ga.configuration.clone(),
            generation: 10,
            stats: ga.stats().to_vec(),
        };
        save_checkpoint(&checkpoint, &path).expect("save checkpoint");
        path
    };
    // Resumes with a builder that has no local search and counts fitness evaluations.
    let evaluations_after_resume = |path: &std::path::Path| -> usize {
        let evaluations = Arc::new(AtomicUsize::new(0));
        let counter = evaluations.clone();
        let mut ga = base_ga()
            .with_fitness_fn(move |dna: &[RangeGene<f64>]| {
                counter.fetch_add(1, Ordering::SeqCst);
                sphere_fitness(dna)
            })
            .with_max_generations(3)
            .with_checkpoint(path.to_path_buf())
            .build()
            .expect("GA build should succeed");
        ga.run().expect("resumed run");
        evaluations.load(Ordering::SeqCst)
    };

    let plain = save("checkpoint_plain", false);
    let with_search = save("checkpoint_search", true);
    let plain_evaluations = evaluations_after_resume(&plain);
    let search_evaluations = evaluations_after_resume(&with_search);
    let _ = std::fs::remove_file(&plain);
    let _ = std::fs::remove_file(&with_search);

    assert!(
        search_evaluations > plain_evaluations,
        "the checkpoint's local search must keep running: {search_evaluations} vs {plain_evaluations}"
    );
}

// ---------------------------------------------------------------------------
// Phase 87-06: HillClimbingConfig engine integration tests
// ---------------------------------------------------------------------------

fn negated_sphere(dna: &[RangeGene<f64>]) -> f64 {
    -sphere_fitness(dna)
}

fn counting_fitness(dna: &[RangeGene<f64>]) -> f64 {
    1.0 // Always returns 1.0; we count evaluations
}

/// Helper to build a GA with fixed population for deterministic testing.
fn fixed_population_ga() -> Ga<RangeChromosome<f64>> {
    let alleles = vec![RangeGene::new(0, vec![(-5.0, 5.0)], 0.0)];
    let init_alleles = alleles.clone();
    Ga::new()
        .with_population_size(4)
        .with_chromosome_length(genetic_algorithms::ChromosomeLength::Fixed(2))
        .with_max_generations(1)
        .with_problem_solving(ProblemSolving::Minimization)
        .with_selection_method(Selection::Tournament)
        .with_crossover_method(Crossover::Clone) // No change to DNA
        .with_mutation_method(Mutation::Gaussian(GaussianParams { sigma: Some(0.0) })) // No mutation
        .with_survivor_method(Survivor::Fitness)
        .with_alleles(alleles)
        .with_initialization_fn(move |n, _| {
            genetic_algorithms::initializers::range_random_initialization::<f64>(
                n,
                Some(&init_alleles),
            )
        })
}

#[test]
fn ls_hill_climbing_maximises() {
    // Negated sphere: maximum at 0.0, starting at 4.0 (far from optimum)
    let mut ga = fixed_population_ga()
        .with_problem_solving(ProblemSolving::Maximization)
        .with_fitness_fn(|dna: &[RangeGene<f64>]| -sphere_fitness(dna))
        .with_local_search(LocalSearch::HillClimbing)
        .with_local_search_configuration(LocalSearchConfiguration {
            method: LocalSearch::HillClimbing,
            application_strategy: LocalSearchApplicationStrategy::AllOffspring,
            mode: LocalSearchMode::Lamarckian,
            hill_climbing: HillClimbingConfig {
                step_size: 0.5,
                max_iterations: 200,
            },
        })
        .build()
        .expect("GA build should succeed");

    // Set explicit starting population with all genes at 4.0
    for chromo in &mut ga.population.chromosomes {
        let genes: Vec<RangeGene<f64>> = (0..2)
            .map(|i| RangeGene::new(i, vec![(-5.0, 5.0)], 4.0))
            .collect();
        chromo.set_dna(std::borrow::Cow::Owned(genes));
        chromo.set_fitness(-sphere_fitness(chromo.dna()));
    }

    // Compute initial best fitness from the population (best_chromosome not set yet)
    let start_best_fitness = ga
        .population
        .chromosomes
        .iter()
        .map(|c| c.fitness())
        .fold(f64::NEG_INFINITY, |a, b| a.max(b));
    let population = ga.run().expect("GA run should succeed");
    let final_best_fitness = population.best_chromosome.fitness();

    // Maximization: fitness should increase (become less negative / closer to 0)
    assert!(
        final_best_fitness > start_best_fitness,
        "hill climbing should improve in Maximization: start={}, final={}",
        start_best_fitness,
        final_best_fitness
    );
}

#[test]
fn ls_hill_climbing_honours_configuration() {
    use std::sync::atomic::{AtomicUsize, Ordering};

    let evaluations = Arc::new(AtomicUsize::new(0));

    let make_ga = |max_iter: usize| {
        let counter = evaluations.clone();
        fixed_population_ga()
            .with_fitness_fn(move |dna: &[RangeGene<f64>]| {
                counter.fetch_add(1, Ordering::SeqCst);
                sphere_fitness(dna)
            })
            .with_local_search(LocalSearch::HillClimbing)
            .with_local_search_configuration(LocalSearchConfiguration {
                method: LocalSearch::HillClimbing,
                application_strategy: LocalSearchApplicationStrategy::AllOffspring,
                mode: LocalSearchMode::Lamarckian,
                hill_climbing: HillClimbingConfig {
                    step_size: 0.5,
                    max_iterations: max_iter,
                },
            })
            .build()
            .expect("GA build should succeed")
    };

    // With max_iterations = 0, no local search evaluations
    let mut ga0 = make_ga(0);
    ga0.run().expect("GA run should succeed");
    let evals_0 = evaluations.load(Ordering::SeqCst);

    // Reset counter
    evaluations.store(0, Ordering::SeqCst);

    // With max_iterations = 7, each of 2 couples produces 2 offspring = 4 offspring per gen
    // AllOffspring applies to all 4 offspring, each doing 7 iterations = 28 evaluations
    let mut ga7 = make_ga(7);
    ga7.run().expect("GA run should succeed");
    let evals_7 = evaluations.load(Ordering::SeqCst);

    // Difference should be exactly 7 * offspring_per_generation * generations
    // Offspring per generation = number_of_couples * 2 (default crossover prob 1.0)
    // Default number_of_couples = population_size / 2 = 2
    // So offspring = 4 per generation, 1 generation = 4 * 7 = 28
    let expected_diff = 7 * 4; // 7 iterations * 4 offspring
    assert_eq!(
        evals_7 - evals_0,
        expected_diff,
        "expected {} additional evaluations from hill climbing config, got {}",
        expected_diff,
        evals_7 - evals_0
    );
}

#[test]
fn ls_build_accepts_range_f32() {
    use genetic_algorithms::chromosomes::Range as RangeChromosomeF32;
    use genetic_algorithms::genotypes::Range as RangeGeneF32;

    let alleles = vec![RangeGeneF32::new(0, vec![(-5.0_f32, 5.0_f32)], 0.0_f32)];
    let mut ga = Ga::<RangeChromosomeF32<f32>>::new()
        .with_population_size(10)
        .with_chromosome_length(genetic_algorithms::ChromosomeLength::Fixed(4))
        .with_max_generations(2)
        .with_problem_solving(ProblemSolving::Minimization)
        .with_selection_method(Selection::Tournament)
        .with_crossover_method(Crossover::Uniform)
        .with_mutation_method(Mutation::Gaussian(GaussianParams { sigma: Some(0.1) }))
        .with_survivor_method(Survivor::Fitness)
        .with_alleles(alleles)
        .with_initialization_fn(
            genetic_algorithms::initializers::range_random_initialization::<f32>,
        )
        .with_fitness_fn(|dna: &[RangeGeneF32<f32>]| {
            dna.iter()
                .map(|g| (g.value() as f64) * (g.value() as f64))
                .sum::<f64>()
        })
        .with_local_search(LocalSearch::HillClimbing)
        .build()
        .expect("Range<f32> GA with HillClimbing should build");

    let population = ga.run().expect("GA run should succeed");

    // All genes finite and in bounds
    for chromo in &population.chromosomes {
        for gene in chromo.dna() {
            assert!(
                gene.value().is_finite(),
                "gene value not finite: {}",
                gene.value()
            );
            assert!(
                gene.value() >= -5.0 && gene.value() <= 5.0,
                "gene out of bounds: {}",
                gene.value()
            );
        }
    }
}

#[test]
fn ls_build_rejects_unsupported_numeric_types() {
    use genetic_algorithms::chromosomes::MultiRangeChromosome;
    use genetic_algorithms::chromosomes::Range as RangeChromosome;
    use genetic_algorithms::genotypes::Range as RangeGene;

    // Range<i32>
    let result = Ga::<RangeChromosome<i32>>::new()
        .with_population_size(10)
        .with_chromosome_length(genetic_algorithms::ChromosomeLength::Fixed(4))
        .with_max_generations(2)
        .with_problem_solving(ProblemSolving::Minimization)
        .with_selection_method(Selection::Tournament)
        .with_crossover_method(Crossover::Uniform)
        .with_mutation_method(Mutation::Gaussian(GaussianParams { sigma: Some(0.1) }))
        .with_survivor_method(Survivor::Fitness)
        .with_alleles(vec![RangeGene::new(0, vec![(-5, 5)], 0)])
        .with_initialization_fn(
            genetic_algorithms::initializers::range_random_initialization::<i32>,
        )
        .with_fitness_fn(|dna: &[RangeGene<i32>]| dna.iter().map(|g| g.value() as f64).sum::<f64>())
        .with_local_search(LocalSearch::HillClimbing)
        .build();

    match result {
        Err(GaError::ConfigurationError(msg)) => {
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
        other => panic!(
            "Range<i32> expected ConfigurationError, got {:?}",
            other.err()
        ),
    }

    // MultiRangeChromosome<f64>
    use genetic_algorithms::genotypes::MultiRangeGenotype;
    let alleles: Vec<MultiRangeGenotype<f64>> = (0..4)
        .map(|i| MultiRangeGenotype::new(i, -5.0, 5.0, 0.0, 0.1))
        .collect();
    let bounds: Vec<(f64, f64)> = alleles.iter().map(|g| (g.lo, g.hi)).collect();
    let rates: Vec<f64> = alleles.iter().map(|g| g.mutation_rate).collect();
    let result = Ga::<MultiRangeChromosome<f64>>::new()
        .with_population_size(10)
        .with_chromosome_length(genetic_algorithms::ChromosomeLength::Fixed(4))
        .with_max_generations(2)
        .with_problem_solving(ProblemSolving::Minimization)
        .with_selection_method(Selection::Tournament)
        .with_crossover_method(Crossover::Uniform)
        .with_mutation_method(Mutation::Gaussian(GaussianParams { sigma: Some(0.1) }))
        .with_survivor_method(Survivor::Fitness)
        .with_alleles(alleles)
        .with_initialization_fn(move |_, _| {
            genetic_algorithms::initializers::multi_range_random_initialization::<f64>(
                &bounds, &rates,
            )
        })
        .with_fitness_fn(|dna: &[MultiRangeGenotype<f64>]| {
            dna.iter().map(|g| g.value() * g.value()).sum::<f64>()
        })
        .with_local_search(LocalSearch::HillClimbing)
        .build();

    match result {
        Err(GaError::ConfigurationError(msg)) => {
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
        other => panic!(
            "MultiRangeChromosome<f64> expected ConfigurationError, got {:?}",
            other.err()
        ),
    }
}

// ---------------------------------------------------------------------------
// Permutation guard (PLS-05): permutation operators are rejected at build()
// on chromosomes that are not a single permutation.
// ---------------------------------------------------------------------------

mod permutation_guard {
    use super::*;
    use genetic_algorithms::chromosomes::{Binary as Bin, MultiUniqueChromosome, UniqueChromosome};
    use genetic_algorithms::genotypes::UniqueGenotype;
    use genetic_algorithms::initializers::unique_random_initialization;
    use genetic_algorithms::operations::local_search::{
        PermutationHillClimbing, PermutationHillClimbingConfig, SimulatedAnnealingConfig,
    };
    use genetic_algorithms::traits::OperatorCompat;

    /// Circular distance between neighbouring values of an 8-city tour.
    fn tour_cost(dna: &[UniqueGenotype<i32>]) -> f64 {
        let n = dna.len();
        (0..n)
            .map(|i| {
                let d = (dna[i].value - dna[(i + 1) % n].value).abs() as f64;
                d.min(n as f64 - d)
            })
            .sum()
    }

    fn unique_ga() -> Ga<UniqueChromosome<i32>> {
        let alphabet: Vec<i32> = (0..8).collect();
        Ga::<UniqueChromosome<i32>>::new()
            .with_population_size(20)
            .with_max_generations(4)
            .with_rng_seed(7)
            .with_problem_solving(ProblemSolving::Minimization)
            .with_selection_method(Selection::Tournament)
            .with_crossover_method(Crossover::Order)
            .with_mutation_method(Mutation::Swap)
            .with_survivor_method(Survivor::Fitness)
            .with_initialization_fn(move |_n, _| unique_random_initialization(&alphabet))
            .with_fitness_fn(tour_cost)
    }

    fn permutation_variants() -> [LocalSearch; 2] {
        [
            LocalSearch::PermutationHillClimbing(PermutationHillClimbingConfig::default()),
            LocalSearch::SimulatedAnnealing(SimulatedAnnealingConfig::default()),
        ]
    }

    #[test]
    fn permutation_guard_rejects_range_for_enum_variants() {
        for variant in permutation_variants() {
            let result = make_ga().with_local_search(variant).build();
            match result {
                Err(GaError::ConfigurationError(message)) => {
                    assert!(message.contains("Range"), "{message}");
                    assert!(message.contains("UniqueChromosome"), "{message}");
                }
                other => panic!("expected ConfigurationError, got {:?}", other.err()),
            }
        }
    }

    #[test]
    fn permutation_guard_rejects_multi_unique() {
        for variant in permutation_variants() {
            let result = Ga::<MultiUniqueChromosome<i32>>::new()
                .with_population_size(10)
                .with_max_generations(2)
                .with_selection_method(Selection::Tournament)
                .with_crossover_method(Crossover::MultiGroupOx)
                .with_mutation_method(Mutation::Swap)
                .with_survivor_method(Survivor::Fitness)
                .with_fitness_fn(|dna: &[UniqueGenotype<i32>]| dna.len() as f64)
                .with_local_search(variant)
                .build();
            match result {
                Err(GaError::ConfigurationError(message)) => {
                    assert!(message.contains("MultiUnique"), "{message}");
                }
                other => panic!("expected ConfigurationError, got {:?}", other.err()),
            }
        }
    }

    #[test]
    fn permutation_guard_accepts_unique_and_runs() {
        for variant in permutation_variants() {
            let mut ga = unique_ga()
                .with_local_search(variant)
                .build()
                .expect("a permutation variant builds on UniqueChromosome");
            ga.run().expect("the run succeeds");
            let applied: u64 = ga
                .stats()
                .iter()
                .filter_map(|s| s.local_search.as_ref())
                .map(|ls| ls.applied)
                .sum();
            assert!(applied > 0, "{variant:?} never ran");
        }
    }

    #[test]
    fn permutation_guard_rejects_custom_operator_requiring_permutation() {
        let result = make_ga()
            .with_local_search_operator(Arc::new(PermutationHillClimbing::<RangeGene<f64>>::new(
                PermutationHillClimbingConfig::default(),
            )))
            .build();
        match result {
            Err(GaError::ConfigurationError(message)) => {
                assert!(message.contains("with_local_search_operator"), "{message}");
                assert!(message.contains("UniqueChromosome"), "{message}");
            }
            other => panic!("expected ConfigurationError, got {:?}", other.err()),
        }
    }

    #[test]
    fn permutation_guard_keeps_default_custom_operators_unchecked() {
        let ga = make_ga()
            .with_local_search_operator(Arc::new(DoNothing))
            .build();
        assert!(ga.is_ok(), "{:?}", ga.err());
    }

    #[test]
    fn permutation_guard_rejects_invalid_variant_config() {
        let config = SimulatedAnnealingConfig {
            target_acceptance: 1.5,
            ..SimulatedAnnealingConfig::default()
        };
        let result = unique_ga()
            .with_local_search(LocalSearch::SimulatedAnnealing(config))
            .build();
        match result {
            Err(GaError::ConfigurationError(message)) => {
                assert!(message.contains("target_acceptance"), "{message}");
            }
            other => panic!("expected ConfigurationError, got {:?}", other.err()),
        }
    }

    #[test]
    fn permutation_guard_encoding_flags() {
        assert!(<UniqueChromosome<i32> as OperatorCompat>::is_permutation_encoding());
        assert!(!<MultiUniqueChromosome<i32> as OperatorCompat>::is_permutation_encoding());
        assert!(!<RangeChromosome<f64> as OperatorCompat>::is_permutation_encoding());
        assert!(!<Bin as OperatorCompat>::is_permutation_encoding());
    }

    #[test]
    fn permutation_guard_legacy_improve_errors() {
        let mut chromosome = RangeChromosome::<f64>::default();
        let variants = permutation_variants();
        for variant in variants {
            let result = variant.improve(&mut chromosome, &sphere_fitness);
            assert!(
                matches!(result, Err(GaError::LocalSearchError(_))),
                "{variant:?}: {result:?}"
            );
        }
    }

    #[cfg(feature = "serde")]
    #[test]
    fn permutation_guard_serde_round_trip() {
        assert_eq!(
            serde_json::to_string(&LocalSearch::HillClimbing).unwrap(),
            "\"HillClimbing\""
        );
        assert_eq!(
            serde_json::from_str::<LocalSearch>("\"HillClimbing\"").unwrap(),
            LocalSearch::HillClimbing
        );
        for variant in permutation_variants() {
            let json = serde_json::to_string(&variant).unwrap();
            let back: LocalSearch = serde_json::from_str(&json).unwrap();
            assert_eq!(back, variant);
        }
    }
}
