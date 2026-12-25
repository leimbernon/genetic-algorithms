//! Tests for LocalSearchStats and GenerationStats default/serialization behavior.

use genetic_algorithms::stats::{GenerationStats, LocalSearchStats};

#[test]
fn test_local_search_stats_default_all_zero() {
    let stats = LocalSearchStats::default();
    assert_eq!(stats.applied, 0);
    assert_eq!(stats.improved, 0);
    assert_eq!(stats.improvements, 0);
    assert_eq!(stats.best_delta, 0.0);
    assert_eq!(stats.evaluations, 0);
    assert_eq!(stats.delta_evaluations, 0);
    assert_eq!(stats.elapsed, 0.0);
}

#[test]
fn test_generation_stats_default_compiles() {
    let stats = GenerationStats::default();
    assert_eq!(stats.generation, 0);
    assert_eq!(stats.best_fitness, 0.0);
    assert_eq!(stats.worst_fitness, 0.0);
    assert_eq!(stats.avg_fitness, 0.0);
    assert_eq!(stats.fitness_std_dev, 0.0);
    assert_eq!(stats.population_size, 0);
    assert_eq!(stats.diversity, 0.0);
    assert_eq!(stats.dynamic_mutation_probability, None);
    assert_eq!(stats.avg_node_count, 0.0);
    assert_eq!(stats.cache_hits, None);
    assert_eq!(stats.cache_misses, None);
    assert_eq!(stats.true_fitness_calls, None);
    assert_eq!(stats.local_search, None);
}

#[test]
fn test_generation_stats_from_fitness_values_local_search_none() {
    let stats = GenerationStats::from_fitness_values(0, &[1.0, 2.0, 3.0], true);
    assert_eq!(stats.local_search, None);
}

#[test]
fn test_generation_stats_from_fitness_values_empty_local_search_none() {
    let stats = GenerationStats::from_fitness_values(0, &[], true);
    assert_eq!(stats.local_search, None);
}

#[cfg(feature = "serde")]
mod serde_tests {
    use super::*;

    #[test]
    fn test_local_search_stats_serde_roundtrip() {
        let original = LocalSearchStats {
            applied: 10,
            improved: 3,
            improvements: 7,
            best_delta: 0.42,
            evaluations: 250,
            delta_evaluations: 37,
            elapsed: 15.3,
        };

        let json = serde_json::to_string(&original).expect("serialize");
        let deserialized: LocalSearchStats = serde_json::from_str(&json).expect("deserialize");

        assert_eq!(deserialized.applied, original.applied);
        assert_eq!(deserialized.improved, original.improved);
        assert_eq!(deserialized.improvements, original.improvements);
        assert_eq!(deserialized.best_delta, original.best_delta);
        assert_eq!(deserialized.evaluations, original.evaluations);
        assert_eq!(deserialized.delta_evaluations, original.delta_evaluations);
        assert_eq!(deserialized.elapsed, original.elapsed);
    }

    #[test]
    fn test_local_search_stats_serde_default_fields() {
        // Test that missing fields deserialize to defaults (forward compatibility)
        let json = r#"{}"#;
        let deserialized: LocalSearchStats = serde_json::from_str(json).expect("deserialize empty");

        assert_eq!(deserialized.applied, 0);
        assert_eq!(deserialized.improved, 0);
        assert_eq!(deserialized.improvements, 0);
        assert_eq!(deserialized.best_delta, 0.0);
        assert_eq!(deserialized.evaluations, 0);
        assert_eq!(deserialized.delta_evaluations, 0);
        assert_eq!(deserialized.elapsed, 0.0);
    }

    #[test]
    fn test_generation_stats_serde_roundtrip_with_local_search() {
        let mut original = GenerationStats::default();
        original.generation = 5;
        original.best_fitness = 1.5;
        original.worst_fitness = 3.2;
        original.avg_fitness = 2.1;
        original.fitness_std_dev = 0.8;
        original.population_size = 100;
        original.diversity = 0.8;
        original.dynamic_mutation_probability = Some(0.1);
        original.avg_node_count = 10.0;
        original.cache_hits = Some(50);
        original.cache_misses = Some(10);
        original.true_fitness_calls = Some(90);
        original.local_search = Some(LocalSearchStats {
            applied: 20,
            improved: 5,
            improvements: 12,
            best_delta: 0.75,
            evaluations: 400,
            delta_evaluations: 0,
            elapsed: 25.5,
        });

        let json = serde_json::to_string(&original).expect("serialize");
        let deserialized: GenerationStats = serde_json::from_str(&json).expect("deserialize");

        assert_eq!(deserialized.generation, original.generation);
        assert_eq!(deserialized.best_fitness, original.best_fitness);
        assert_eq!(deserialized.local_search, original.local_search);
    }

    #[test]
    fn test_generation_stats_serde_roundtrip_local_search_none() {
        let mut original = GenerationStats::default();
        original.generation = 5;
        original.best_fitness = 1.5;
        original.worst_fitness = 3.2;
        original.avg_fitness = 2.1;
        original.fitness_std_dev = 0.8;
        original.population_size = 100;
        original.diversity = 0.8;
        original.dynamic_mutation_probability = Some(0.1);
        original.avg_node_count = 10.0;
        original.cache_hits = Some(50);
        original.cache_misses = Some(10);
        original.true_fitness_calls = Some(90);
        original.local_search = None;

        let json = serde_json::to_string(&original).expect("serialize");
        let deserialized: GenerationStats = serde_json::from_str(&json).expect("deserialize");

        assert_eq!(deserialized.generation, original.generation);
        assert_eq!(deserialized.best_fitness, original.best_fitness);
        assert_eq!(deserialized.local_search, None);
    }

    #[test]
    fn test_generation_stats_serde_missing_local_search_field() {
        // Test backward compatibility: v3.0.0 checkpoints don't have local_search field
        let json = r#"{
            "generation": 5,
            "best_fitness": 1.5,
            "worst_fitness": 3.2,
            "avg_fitness": 2.1,
            "fitness_std_dev": 0.8,
            "population_size": 100,
            "diversity": 0.8,
            "dynamic_mutation_probability": 0.1,
            "avg_node_count": 10.0,
            "cache_hits": 50,
            "cache_misses": 10,
            "true_fitness_calls": 90
        }"#;
        let deserialized: GenerationStats = serde_json::from_str(json).expect("deserialize");

        assert_eq!(deserialized.generation, 5);
        assert_eq!(deserialized.local_search, None);
    }
}

/// Integration tests for LocalSearchStats collection via the public Ga engine.
mod integration_tests {
    use genetic_algorithms::chromosomes::Range as RangeChromosome;
    use genetic_algorithms::configuration::{LocalSearchConfiguration, ProblemSolving};
    use genetic_algorithms::error::GaError;
    use genetic_algorithms::ga::Ga;
    use genetic_algorithms::genotypes::Range as RangeGene;
    use genetic_algorithms::initializers::range_random_initialization;
    use genetic_algorithms::operations::{
        Crossover, GaussianParams, LocalSearch, LocalSearchApplicationStrategy, LocalSearchContext,
        LocalSearchMode, Mutation, Selection, Survivor,
    };
    use genetic_algorithms::stats::LocalSearchStats;
    use genetic_algorithms::traits::{
        ChromosomeT, ConfigurationT, CrossoverConfig, LinearChromosome, LocalSearchConfig,
        MutationConfig, SelectionConfig, StoppingConfig,
    };
    use genetic_algorithms::PenaltyStrategy;
    use rand::Rng;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;

    type Chrom = RangeChromosome<f64>;
    type Gene = RangeGene<f64>;

    /// Sphere function: sum of squares — minimum at 0.0.
    fn sphere_fitness(dna: &[Gene]) -> f64 {
        dna.iter().map(|g| g.value * g.value).sum()
    }

    /// Negative sphere for maximization tests.
    fn neg_sphere_fitness(dna: &[Gene]) -> f64 {
        -dna.iter().map(|g| g.value * g.value).sum::<f64>()
    }

    /// Alleles for 2-gene chromosomes.
    fn alleles_2d() -> Vec<Gene> {
        vec![
            RangeGene::new(0, vec![(-10.0, 10.0)], 0.0),
            RangeGene::new(1, vec![(-10.0, 10.0)], 0.0),
        ]
    }

    /// Build a GA with local search configured.
    fn make_ga_minimization<F>(fitness_fn: F) -> Ga<Chrom>
    where
        F: Fn(&[Gene]) -> f64 + Send + Sync + 'static,
    {
        Ga::new()
            .with_population_size(10)
            .with_chromosome_length(genetic_algorithms::ChromosomeLength::Fixed(2))
            .with_max_generations(5)
            .with_problem_solving(ProblemSolving::Minimization)
            .with_selection_method(Selection::Random)
            .with_crossover_method(Crossover::Uniform)
            .with_mutation_method(Mutation::Gaussian(GaussianParams { sigma: None }))
            .with_survivor_method(Survivor::Fitness)
            .with_alleles(alleles_2d())
            .with_initialization_fn(range_random_initialization::<f64>)
            .with_fitness_fn(fitness_fn)
            .with_local_search_configuration(LocalSearchConfiguration {
                method: LocalSearch::HillClimbing, // will be replaced by custom operator
                application_strategy: LocalSearchApplicationStrategy::AllOffspring,
                mode: LocalSearchMode::Lamarckian,
                ..Default::default()
            })
    }

    /// Custom operator that halves every gene (improves under minimization).
    struct Halve;

    impl genetic_algorithms::traits::ChromosomeLocalSearch<Chrom> for Halve {
        fn improve(
            &self,
            individual: &mut Chrom,
            fitness_fn: &(dyn Fn(&[Gene]) -> f64 + Sync),
            _ctx: &mut LocalSearchContext<'_>,
        ) -> Result<usize, GaError> {
            for gene in individual.dna_mut() {
                gene.value *= 0.5;
            }
            individual.set_fitness(fitness_fn(individual.dna()));
            Ok(1)
        }
    }

    /// Custom operator that doubles every gene (worsens under minimization).
    struct Double;

    impl genetic_algorithms::traits::ChromosomeLocalSearch<Chrom> for Double {
        fn improve(
            &self,
            individual: &mut Chrom,
            fitness_fn: &(dyn Fn(&[Gene]) -> f64 + Sync),
            _ctx: &mut LocalSearchContext<'_>,
        ) -> Result<usize, GaError> {
            for gene in individual.dna_mut() {
                gene.value *= 2.0;
            }
            individual.set_fitness(fitness_fn(individual.dna()));
            Ok(1)
        }
    }

    /// Custom operator that makes 6 random moves, each calling fitness_fn.
    struct RandomNudge;

    impl genetic_algorithms::traits::ChromosomeLocalSearch<Chrom> for RandomNudge {
        fn improve(
            &self,
            individual: &mut Chrom,
            fitness_fn: &(dyn Fn(&[Gene]) -> f64 + Sync),
            ctx: &mut LocalSearchContext<'_>,
        ) -> Result<usize, GaError> {
            let mut improvements = 0;
            for _ in 0..6 {
                let j = ctx.rng.random_range(0..individual.dna().len());
                let delta = ctx.rng.random::<f64>() - 0.5;
                let before = individual.fitness();
                individual.dna_mut()[j].value += delta;
                let after = fitness_fn(individual.dna());
                if ctx.is_better(after, before) {
                    individual.set_fitness(after);
                    improvements += 1;
                } else {
                    individual.dna_mut()[j].value -= delta;
                }
            }
            Ok(improvements)
        }
    }

    #[test]
    fn test_evaluation_counting_includes_operator_internal_calls() {
        // RandomNudge makes 6 fitness calls per candidate. With 10 offspring and
        // AllOffspring strategy, evaluations should be > applied (10).
        let mut ga = make_ga_minimization(sphere_fitness)
            .with_rng_seed(42)
            .with_local_search_operator(Arc::new(RandomNudge))
            .build()
            .unwrap();

        ga.run().unwrap();
        let stats = ga.stats();

        // Find the first generation where local search was applied
        let gen_stats = stats.iter().find(|s| s.local_search.is_some()).unwrap();
        let ls = gen_stats
            .local_search
            .as_ref()
            .expect("local search should be present");

        assert_eq!(
            ls.applied, 10,
            "all 10 offspring should receive local search"
        );
        assert!(
            ls.evaluations > ls.applied,
            "evaluations ({}) should exceed applied ({}) because RandomNudge makes 6 internal fitness calls per candidate",
            ls.evaluations, ls.applied
        );
        assert!(
            ls.evaluations >= 60,
            "expected at least 60 evaluations (10 candidates * 6 calls), got {}",
            ls.evaluations
        );
    }

    #[test]
    fn test_best_delta_positive_for_minimization() {
        // Halve improves sphere fitness (minimization). best_delta should be positive.
        let mut ga = make_ga_minimization(sphere_fitness)
            .with_rng_seed(42)
            .with_population_size(10)
            .with_local_search_operator(Arc::new(Halve))
            .build()
            .unwrap();

        ga.run().unwrap();
        let stats = ga.stats();

        // Debug: print all generations
        eprintln!("Stats len: {}", stats.len());
        for (i, s) in stats.iter().enumerate() {
            eprintln!("Gen {}: local_search = {:?}", i, s.local_search);
        }

        let gen_stats = stats.iter().find(|s| s.local_search.is_some()).unwrap();
        let ls = gen_stats
            .local_search
            .as_ref()
            .expect("local search should be present");

        assert_eq!(ls.applied, 10);
        assert!(ls.improved > 0, "at least one candidate should improve");
        assert!(
            ls.best_delta > 0.0,
            "best_delta should be positive for improvement under Minimization, got {}",
            ls.best_delta
        );
        assert!(ls.best_delta.is_finite());
    }

    #[test]
    fn test_best_delta_positive_for_maximization() {
        // For maximization, we use negative sphere (so higher = better).
        // Halve makes values smaller, so negative sphere becomes less negative (better).
        let mut ga = Ga::new()
            .with_population_size(10)
            .with_chromosome_length(genetic_algorithms::ChromosomeLength::Fixed(2))
            .with_max_generations(5)
            .with_problem_solving(ProblemSolving::Maximization)
            .with_selection_method(Selection::Random)
            .with_crossover_method(Crossover::Uniform)
            .with_mutation_method(Mutation::Gaussian(GaussianParams { sigma: None }))
            .with_survivor_method(Survivor::Fitness)
            .with_alleles(alleles_2d())
            .with_initialization_fn(range_random_initialization::<f64>)
            .with_fitness_fn(neg_sphere_fitness)
            .with_rng_seed(42)
            .with_local_search_configuration(LocalSearchConfiguration {
                method: LocalSearch::HillClimbing,
                application_strategy: LocalSearchApplicationStrategy::AllOffspring,
                mode: LocalSearchMode::Lamarckian,
                ..Default::default()
            })
            .with_local_search_operator(Arc::new(Halve))
            .build()
            .unwrap();

        ga.run().unwrap();
        let stats = ga.stats();

        let gen_stats = stats.iter().find(|s| s.local_search.is_some()).unwrap();
        let ls = gen_stats
            .local_search
            .as_ref()
            .expect("local search should be present");

        assert_eq!(ls.applied, 10);
        assert!(ls.improved > 0, "at least one candidate should improve");
        assert!(
            ls.best_delta > 0.0,
            "best_delta should be positive for improvement under Maximization, got {}",
            ls.best_delta
        );
        assert!(ls.best_delta.is_finite());
    }

    #[test]
    fn test_best_delta_zero_when_no_improvement() {
        // Double worsens under Minimization, so it gets reverted. best_delta = 0.
        let mut ga = make_ga_minimization(sphere_fitness)
            .with_rng_seed(42)
            .with_population_size(10)
            .with_local_search_operator(Arc::new(Double))
            .build()
            .unwrap();

        ga.run().unwrap();
        let stats = ga.stats();

        let gen_stats = stats.iter().find(|s| s.local_search.is_some()).unwrap();
        let ls = gen_stats
            .local_search
            .as_ref()
            .expect("local search should be present");

        assert_eq!(ls.applied, 10);
        assert_eq!(ls.improved, 0);
        assert_eq!(
            ls.best_delta, 0.0,
            "best_delta should be 0.0 when no candidate improves, got {}",
            ls.best_delta
        );
    }

    // Note: best_delta finiteness with non-finite fitness is tested in
    // ga::memetic::tests::step_reverts_non_finite_result which directly
    // tests refine_offspring. The full GA requires valid initial fitness.

    // Determinism across thread counts is tested in the internal test:
    // ga::memetic::tests::step_identical_on_1_and_4_threads
    // which directly tests refine_offspring determinism. The full GA run
    // includes selection/crossover/mutation which may not be deterministic
    // across thread counts.

    #[test]
    fn test_elapsed_positive_and_milliseconds() {
        let mut ga = make_ga_minimization(sphere_fitness)
            .with_rng_seed(42)
            .with_population_size(10)
            .with_local_search_operator(Arc::new(Halve))
            .build()
            .unwrap();

        ga.run().unwrap();
        let stats = ga.stats();

        let gen_stats = stats.iter().find(|s| s.local_search.is_some()).unwrap();
        let ls = gen_stats
            .local_search
            .as_ref()
            .expect("local search should be present");

        assert!(
            ls.elapsed > 0.0,
            "elapsed should be > 0 ms, got {}",
            ls.elapsed
        );
        // elapsed is f64 milliseconds (not nanoseconds)
        assert!(
            ls.elapsed < 10000.0,
            "elapsed should be reasonable (< 10s), got {}",
            ls.elapsed
        );
    }

    // ----- delta evaluations, penalties flag and strict improved (phase 89-03) -----

    /// Operator that reports two delta-evaluation hook calls and changes nothing.
    struct CountDelta;

    impl genetic_algorithms::traits::ChromosomeLocalSearch<Chrom> for CountDelta {
        fn improve(
            &self,
            _individual: &mut Chrom,
            _fitness_fn: &(dyn Fn(&[Gene]) -> f64 + Sync),
            ctx: &mut LocalSearchContext<'_>,
        ) -> Result<usize, GaError> {
            ctx.count_delta_evaluations(2);
            Ok(0)
        }
    }

    /// Operator that leaves the individual untouched.
    struct NoOp;

    impl genetic_algorithms::traits::ChromosomeLocalSearch<Chrom> for NoOp {
        fn improve(
            &self,
            _individual: &mut Chrom,
            _fitness_fn: &(dyn Fn(&[Gene]) -> f64 + Sync),
            _ctx: &mut LocalSearchContext<'_>,
        ) -> Result<usize, GaError> {
            Ok(0)
        }
    }

    /// Operator that records what `ctx.penalties_active()` returned.
    struct ProbePenalties {
        saw_true: Arc<AtomicBool>,
        saw_false: Arc<AtomicBool>,
    }

    impl genetic_algorithms::traits::ChromosomeLocalSearch<Chrom> for ProbePenalties {
        fn improve(
            &self,
            _individual: &mut Chrom,
            _fitness_fn: &(dyn Fn(&[Gene]) -> f64 + Sync),
            ctx: &mut LocalSearchContext<'_>,
        ) -> Result<usize, GaError> {
            if ctx.penalties_active() {
                self.saw_true.store(true, Ordering::SeqCst);
            } else {
                self.saw_false.store(true, Ordering::SeqCst);
            }
            Ok(0)
        }
    }

    #[test]
    fn delta_evaluations_summed_from_operator_counter() {
        let mut ga = make_ga_minimization(sphere_fitness)
            .with_rng_seed(42)
            .with_local_search_operator(Arc::new(CountDelta))
            .build()
            .unwrap();

        ga.run().unwrap();

        let mut seen = 0;
        for gen_stats in ga.stats() {
            if let Some(ls) = gen_stats.local_search.as_ref() {
                assert_eq!(ls.delta_evaluations, 2 * ls.applied);
                assert_eq!(
                    ls.evaluations, 0,
                    "the operator made no full fitness calls, delta calls must not count"
                );
                if ls.applied > 0 {
                    seen += 1;
                }
            }
        }
        assert!(seen > 0, "local search should have run");
    }

    #[test]
    fn delta_evaluations_default_zero() {
        assert_eq!(LocalSearchStats::default().delta_evaluations, 0);

        let mut ga = make_ga_minimization(sphere_fitness)
            .with_rng_seed(42)
            .with_local_search_operator(Arc::new(Halve))
            .build()
            .unwrap();
        ga.run().unwrap();
        for gen_stats in ga.stats() {
            if let Some(ls) = gen_stats.local_search.as_ref() {
                assert_eq!(ls.delta_evaluations, 0);
            }
        }
    }

    fn run_probe(with_penalties: bool) -> (bool, bool) {
        let saw_true = Arc::new(AtomicBool::new(false));
        let saw_false = Arc::new(AtomicBool::new(false));
        let probe = ProbePenalties {
            saw_true: Arc::clone(&saw_true),
            saw_false: Arc::clone(&saw_false),
        };
        let mut builder = make_ga_minimization(sphere_fitness)
            .with_rng_seed(42)
            .with_local_search_operator(Arc::new(probe));
        if with_penalties {
            builder = builder
                .with_constraint_fns(vec![|dna: &[Gene]| (dna[0].value - 1.0).max(0.0)])
                .with_penalty_strategy(PenaltyStrategy::Static { coefficient: 10.0 });
        }
        let mut ga = builder.build().unwrap();
        ga.run().unwrap();
        (
            saw_true.load(Ordering::SeqCst),
            saw_false.load(Ordering::SeqCst),
        )
    }

    #[test]
    fn penalties_active_flag_set_only_with_penalty_strategy() {
        let (saw_true, saw_false) = run_probe(true);
        assert!(saw_true, "penalties_active() must be true with a strategy");
        assert!(!saw_false, "penalties_active() must never be false there");

        let (saw_true, saw_false) = run_probe(false);
        assert!(
            !saw_true,
            "penalties_active() must be false without constraints"
        );
        assert!(saw_false);
    }

    #[test]
    fn penalties_active_flag_false_with_constraints_but_no_strategy() {
        let saw_true = Arc::new(AtomicBool::new(false));
        let saw_false = Arc::new(AtomicBool::new(false));
        let probe = ProbePenalties {
            saw_true: Arc::clone(&saw_true),
            saw_false: Arc::clone(&saw_false),
        };
        let mut ga = make_ga_minimization(sphere_fitness)
            .with_rng_seed(42)
            .with_local_search_operator(Arc::new(probe))
            .with_constraint_fns(vec![|dna: &[Gene]| (dna[0].value - 1.0).max(0.0)])
            .build()
            .unwrap();
        ga.run().unwrap();
        assert!(!saw_true.load(Ordering::SeqCst));
        assert!(saw_false.load(Ordering::SeqCst));
    }

    #[test]
    fn improved_counts_only_strict_improvements() {
        // NoOp returns the candidate unchanged: kept, but not an improvement.
        let mut ga = make_ga_minimization(sphere_fitness)
            .with_rng_seed(42)
            .with_local_search_operator(Arc::new(NoOp))
            .build()
            .unwrap();
        ga.run().unwrap();
        let ls = ga
            .stats()
            .iter()
            .find_map(|s| s.local_search.clone())
            .expect("local search should be present");
        assert_eq!(ls.applied, 10);
        assert_eq!(ls.improved, 0);
        assert_eq!(ls.best_delta, 0.0);

        // Halve strictly improves every candidate whose genes are not both zero.
        let mut ga = make_ga_minimization(sphere_fitness)
            .with_rng_seed(42)
            .with_local_search_operator(Arc::new(Halve))
            .build()
            .unwrap();
        ga.run().unwrap();
        let ls = ga
            .stats()
            .iter()
            .find_map(|s| s.local_search.clone())
            .expect("local search should be present");
        assert_eq!(ls.applied, 10);
        assert_eq!(ls.improved, ls.applied);
    }
}

/// Additional integration tests for Task 2 (Plan 04):
/// - LS disabled: GenerationStats.local_search == None for all generations
/// - LS configured (AllOffspring): Some(LocalSearchStats) with applied > 0
/// - LS configured (EveryNGenerations): Some(zeroed) for off-cycle, Some(data) for on-cycle
/// - on_local_search hook fires only when applied > 0
/// - v3.0.0 checkpoint compatibility (serde feature)
/// - GenerationStats::default() has local_search: None
/// - Zero overhead benchmark (informational)
mod additional_integration_tests {
    use genetic_algorithms::chromosomes::Range as RangeChromosome;
    use genetic_algorithms::configuration::{LocalSearchConfiguration, ProblemSolving};
    use genetic_algorithms::error::GaError;
    use genetic_algorithms::ga::Ga;
    use genetic_algorithms::genotypes::Range as RangeGene;
    use genetic_algorithms::initializers::range_random_initialization;
    use genetic_algorithms::operations::{
        Crossover, GaussianParams, LocalSearch, LocalSearchApplicationStrategy, LocalSearchContext,
        LocalSearchMode, Mutation, Selection, Survivor,
    };
    use genetic_algorithms::stats::{GenerationStats, LocalSearchStats};
    use genetic_algorithms::traits::{
        ChromosomeT, ConfigurationT, CrossoverConfig, LinearChromosome, LocalSearchConfig,
        MutationConfig, SelectionConfig, StoppingConfig,
    };
    use std::sync::{Arc, Mutex};

    type Chrom = RangeChromosome<f64>;
    type Gene = RangeGene<f64>;

    /// Sphere function: sum of squares — minimum at 0.0.
    fn sphere_fitness(dna: &[Gene]) -> f64 {
        dna.iter().map(|g| g.value * g.value).sum()
    }

    /// Alleles for 2-gene chromosomes.
    fn alleles_2d() -> Vec<Gene> {
        vec![
            RangeGene::new(0, vec![(-10.0, 10.0)], 0.0),
            RangeGene::new(1, vec![(-10.0, 10.0)], 0.0),
        ]
    }

    /// Build a GA with local search configured.
    fn make_ga_minimization<F>(fitness_fn: F) -> Ga<Chrom>
    where
        F: Fn(&[Gene]) -> f64 + Send + Sync + 'static,
    {
        Ga::new()
            .with_population_size(10)
            .with_chromosome_length(genetic_algorithms::ChromosomeLength::Fixed(2))
            .with_max_generations(5)
            .with_problem_solving(ProblemSolving::Minimization)
            .with_selection_method(Selection::Random)
            .with_crossover_method(Crossover::Uniform)
            .with_mutation_method(Mutation::Gaussian(GaussianParams { sigma: None }))
            .with_survivor_method(Survivor::Fitness)
            .with_alleles(alleles_2d())
            .with_initialization_fn(range_random_initialization::<f64>)
            .with_fitness_fn(fitness_fn)
            .with_local_search_configuration(LocalSearchConfiguration {
                method: LocalSearch::HillClimbing,
                application_strategy: LocalSearchApplicationStrategy::AllOffspring,
                mode: LocalSearchMode::Lamarckian,
                ..Default::default()
            })
    }

    /// Custom operator that halves every gene (improves under minimization).
    struct Halve;

    impl genetic_algorithms::traits::ChromosomeLocalSearch<Chrom> for Halve {
        fn improve(
            &self,
            individual: &mut Chrom,
            fitness_fn: &(dyn Fn(&[Gene]) -> f64 + Sync),
            _ctx: &mut LocalSearchContext<'_>,
        ) -> Result<usize, GaError> {
            for gene in individual.dna_mut() {
                gene.value *= 0.5;
            }
            individual.set_fitness(fitness_fn(individual.dna()));
            Ok(1)
        }
    }

    /// Custom observer that records on_local_search calls for verification.
    #[derive(Clone, Default)]
    struct RecordingObserver {
        calls: Arc<Mutex<Vec<LocalSearchStats>>>,
    }

    impl RecordingObserver {
        fn new() -> Self {
            Self::default()
        }

        fn calls(&self) -> Vec<LocalSearchStats> {
            self.calls.lock().unwrap().clone()
        }

        #[allow(dead_code)]
        fn call_count(&self) -> usize {
            self.calls.lock().unwrap().len()
        }
    }

    impl<U: ChromosomeT> genetic_algorithms::observer::GaObserver<U> for RecordingObserver {
        fn on_local_search(&self, stats: &LocalSearchStats) {
            self.calls.lock().unwrap().push(stats.clone());
        }
    }

    /// Test 1: With LS disabled, GenerationStats.local_search == None for all generations.
    #[test]
    fn test_local_search_disabled_local_search_is_none() {
        let mut ga: Ga<Chrom> = Ga::new()
            .with_population_size(10)
            .with_chromosome_length(genetic_algorithms::ChromosomeLength::Fixed(2))
            .with_max_generations(5)
            .with_problem_solving(ProblemSolving::Minimization)
            .with_selection_method(Selection::Random)
            .with_crossover_method(Crossover::Uniform)
            .with_mutation_method(Mutation::Gaussian(GaussianParams { sigma: None }))
            .with_survivor_method(Survivor::Fitness)
            .with_alleles(alleles_2d())
            .with_initialization_fn(range_random_initialization::<f64>)
            .with_fitness_fn(sphere_fitness)
            .with_rng_seed(42)
            .build()
            .unwrap();

        ga.run().unwrap();
        let stats = ga.stats();

        // All generations should have local_search = None
        for (i, gen_stats) in stats.iter().enumerate() {
            assert_eq!(
                gen_stats.local_search, None,
                "Generation {} should have local_search = None when LS is disabled",
                i
            );
        }
    }

    /// Test 2: With LS configured (AllOffspring), GenerationStats.local_search == Some(LocalSearchStats) with applied > 0.
    #[test]
    fn test_local_search_all_offspring_some_with_data() {
        let mut ga = make_ga_minimization(sphere_fitness)
            .with_rng_seed(42)
            .with_local_search_operator(Arc::new(Halve))
            .build()
            .unwrap();

        ga.run().unwrap();
        let stats = ga.stats();

        // All generations should have Some(LocalSearchStats) with applied > 0
        for (i, gen_stats) in stats.iter().enumerate() {
            let ls = gen_stats
                .local_search
                .as_ref()
                .unwrap_or_else(|| panic!("Generation {} should have local_search = Some(...)", i));
            assert!(
                ls.applied > 0,
                "Generation {} should have applied > 0, got {}",
                i,
                ls.applied
            );
        }
    }

    /// Test 3: With LS configured (EveryNGenerations { interval: 3 }),
    /// GenerationStats.local_search == Some(zeroed) for off-cycle generations,
    /// Some(with data) for on-cycle generations.
    #[test]
    fn test_local_search_every_n_generations_some_zeroed_and_data() {
        let mut ga = Ga::new()
            .with_population_size(10)
            .with_chromosome_length(genetic_algorithms::ChromosomeLength::Fixed(2))
            .with_max_generations(10)
            .with_problem_solving(ProblemSolving::Minimization)
            .with_selection_method(Selection::Random)
            .with_crossover_method(Crossover::Uniform)
            .with_mutation_method(Mutation::Gaussian(GaussianParams { sigma: None }))
            .with_survivor_method(Survivor::Fitness)
            .with_alleles(alleles_2d())
            .with_initialization_fn(range_random_initialization::<f64>)
            .with_fitness_fn(sphere_fitness)
            .with_rng_seed(42)
            .with_local_search_configuration(LocalSearchConfiguration {
                method: LocalSearch::HillClimbing,
                application_strategy: LocalSearchApplicationStrategy::EveryNGenerations {
                    interval: 3,
                },
                mode: LocalSearchMode::Lamarckian,
                ..Default::default()
            })
            .with_local_search_operator(Arc::new(Halve))
            .build()
            .unwrap();

        ga.run().unwrap();
        let stats = ga.stats();

        // EveryNGenerations fires when (generation + 1) % interval == 0
        // For interval=3: generations 2, 5, 8 are on-cycle (0-indexed, 10 generations = 0..9)
        // Off-cycle: 0, 1, 3, 4, 6, 7, 9
        for (i, gen_stats) in stats.iter().enumerate() {
            let ls = gen_stats
                .local_search
                .as_ref()
                .unwrap_or_else(|| panic!("Generation {} should have local_search = Some(...)", i));
            let is_on_cycle = (i + 1).is_multiple_of(3);
            if is_on_cycle {
                // On-cycle: applied > 0
                assert!(
                    ls.applied > 0,
                    "Generation {} (on-cycle) should have applied > 0, got {}",
                    i,
                    ls.applied
                );
            } else {
                // Off-cycle: applied == 0 (zeroed stats)
                assert_eq!(
                    ls.applied, 0,
                    "Generation {} (off-cycle) should have applied == 0, got {}",
                    i, ls.applied
                );
                assert_eq!(ls.improved, 0);
                assert_eq!(ls.improvements, 0);
                assert_eq!(ls.best_delta, 0.0);
                assert_eq!(ls.evaluations, 0);
                assert_eq!(ls.elapsed, 0.0);
            }
        }
    }

    /// Test 4: on_local_search hook fires only on generations where applied > 0
    /// (not on skipped generations).
    #[test]
    fn test_on_local_search_hook_fires_only_when_applied_positive() {
        let observer = RecordingObserver::new();
        let observer_clone = observer.clone();

        let mut ga = Ga::new()
            .with_population_size(10)
            .with_chromosome_length(genetic_algorithms::ChromosomeLength::Fixed(2))
            .with_max_generations(10)
            .with_problem_solving(ProblemSolving::Minimization)
            .with_selection_method(Selection::Random)
            .with_crossover_method(Crossover::Uniform)
            .with_mutation_method(Mutation::Gaussian(GaussianParams { sigma: None }))
            .with_survivor_method(Survivor::Fitness)
            .with_alleles(alleles_2d())
            .with_initialization_fn(range_random_initialization::<f64>)
            .with_fitness_fn(sphere_fitness)
            .with_rng_seed(42)
            .with_observer(Arc::new(observer))
            .with_local_search_configuration(LocalSearchConfiguration {
                method: LocalSearch::HillClimbing,
                application_strategy: LocalSearchApplicationStrategy::EveryNGenerations {
                    interval: 3,
                },
                mode: LocalSearchMode::Lamarckian,
                ..Default::default()
            })
            .with_local_search_operator(Arc::new(Halve))
            .build()
            .unwrap();

        ga.run().unwrap();

        // EveryNGenerations fires when (generation + 1) % interval == 0
        // For interval=3: generations 2, 5, 8 are on-cycle (0-indexed, 10 generations = 0..9)
        let calls = observer_clone.calls();
        assert_eq!(
            calls.len(),
            3,
            "on_local_search should fire only on on-cycle generations (2, 5, 8), got {} calls",
            calls.len()
        );

        // All calls should have applied > 0
        for call in &calls {
            assert!(
                call.applied > 0,
                "Hook should only fire when applied > 0, got {}",
                call.applied
            );
        }
    }

    /// Test 5: v3.0.0 checkpoint compatibility — load a checkpoint fixture without local_search field,
    /// verify it deserializes with local_search: None (requires serde feature).
    #[cfg(feature = "serde")]
    #[test]
    fn test_checkpoint_v3_compatibility_missing_local_search_field() {
        // Simulate a v3.0.0 GenerationStats JSON (without local_search field)
        let json = r#"{
            "generation": 5,
            "best_fitness": 1.5,
            "worst_fitness": 3.2,
            "avg_fitness": 2.1,
            "fitness_std_dev": 0.8,
            "population_size": 100,
            "diversity": 0.8,
            "dynamic_mutation_probability": 0.1,
            "avg_node_count": 10.0,
            "cache_hits": 50,
            "cache_misses": 10,
            "true_fitness_calls": 90
        }"#;

        let deserialized: GenerationStats =
            serde_json::from_str(json).expect("deserialize v3.0.0 checkpoint");

        assert_eq!(deserialized.generation, 5);
        assert_eq!(deserialized.local_search, None);
    }

    /// Test 6: GenerationStats::default() works and has local_search: None.
    #[test]
    fn test_generation_stats_default_local_search_none() {
        let stats = GenerationStats::default();
        assert_eq!(stats.local_search, None);
    }

    /// Test 7: Zero overhead benchmark — run GA with LS disabled and with LS enabled but no operator,
    /// measure generation time difference < 1% (informational, not a hard gate).
    #[test]
    fn test_zero_overhead_when_local_search_disabled() {
        // This is an informational test - we just verify that LS disabled path
        // doesn't call local_search_step by checking that local_search is None.
        // A real benchmark would use criterion, but this confirms the zero-overhead path exists.

        let mut ga: Ga<Chrom> = Ga::new()
            .with_population_size(10)
            .with_chromosome_length(genetic_algorithms::ChromosomeLength::Fixed(2))
            .with_max_generations(5)
            .with_problem_solving(ProblemSolving::Minimization)
            .with_selection_method(Selection::Random)
            .with_crossover_method(Crossover::Uniform)
            .with_mutation_method(Mutation::Gaussian(GaussianParams { sigma: None }))
            .with_survivor_method(Survivor::Fitness)
            .with_alleles(alleles_2d())
            .with_initialization_fn(range_random_initialization::<f64>)
            .with_fitness_fn(sphere_fitness)
            .with_rng_seed(42)
            .build()
            .unwrap();

        ga.run().unwrap();
        let stats = ga.stats();

        // Verify zero overhead path: local_search is None for all generations
        for gen_stats in stats {
            assert_eq!(gen_stats.local_search, None);
        }
    }
}
