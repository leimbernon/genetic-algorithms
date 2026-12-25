//! Integration tests proving that `Ga::<MultiCaseChromosome>::run_lexicase()` works
//! end-to-end for both `Selection::Lexicase` and `Selection::EpsilonLexicase`, that
//! the standard `run()` path rejects lexicase variants with a clear error naming
//! `run_lexicase`, and that the scalar-fitness mean-sync invariant (D-04 / TRAITS-01)
//! holds after a lexicase run.
//!
//! Closes: SEL-02, SEL-03, TRAITS-01

use crate::structures::{Gene, MultiCaseChromosome};
use genetic_algorithms::{
    error::GaError,
    ga::Ga,
    operations::Selection,
    traits::{ChromosomeT, ConfigurationT, SelectionConfig, StoppingConfig, VectorFitness},
    ChromosomeLength,
};

/// Build a small `Ga<MultiCaseChromosome>` configured with the given selection method.
/// Population = 20, chromosome length = 4, alleles = Gene ids 1..=8.
/// `MultiCaseChromosome::calculate_fitness()` populates `fitness_values` from gene ids
/// and sets scalar `fitness` to their mean.
///
/// A trivial `with_fitness_fn` is provided so that the initialization path calls
/// `calculate_fitness()` on each chromosome — the fixture's `calculate_fitness()`
/// ignores the fn and derives case scores directly from gene IDs.
fn build_ga(selection: Selection) -> Ga<MultiCaseChromosome> {
    let alleles = vec![
        Gene { id: 1 },
        Gene { id: 2 },
        Gene { id: 3 },
        Gene { id: 4 },
        Gene { id: 5 },
        Gene { id: 6 },
        Gene { id: 7 },
        Gene { id: 8 },
    ];
    Ga::<MultiCaseChromosome>::new()
        .with_rng_seed(42)
        .with_selection_method(selection)
        .with_number_of_couples(10)
        .with_population_size(20)
        .with_chromosome_length(ChromosomeLength::Fixed(4))
        .with_alleles(alleles)
        .with_max_generations(20)
        .with_fitness_fn(|_dna: &[Gene]| 0.0) // triggers calculate_fitness() during init
        .with_initialization_fn(
            genetic_algorithms::initializers::generic_random_initialization::<MultiCaseChromosome>,
        )
}

/// SEL-02: `Ga::<MultiCaseChromosome>` configured with `Selection::Lexicase` runs to
/// completion via `run_lexicase()` and returns a non-empty population.
#[test]
fn test_ga_run_lexicase_completes() {
    let mut ga = build_ga(Selection::Lexicase);
    let result = ga.run_lexicase();
    assert!(
        result.is_ok(),
        "run_lexicase() returned Err: {:?}",
        result.err()
    );
    let population = result.unwrap();
    assert!(
        !population.chromosomes.is_empty(),
        "run_lexicase() produced an empty population"
    );
}

/// SEL-03: `Ga::<MultiCaseChromosome>` configured with `Selection::EpsilonLexicase`
/// runs to completion via `run_lexicase()`.
#[test]
fn test_ga_run_epsilon_lexicase_completes() {
    let alleles = vec![
        Gene { id: 1 },
        Gene { id: 2 },
        Gene { id: 3 },
        Gene { id: 4 },
        Gene { id: 5 },
        Gene { id: 6 },
        Gene { id: 7 },
        Gene { id: 8 },
    ];
    let mut ga = Ga::<MultiCaseChromosome>::new()
        .with_rng_seed(42)
        .with_selection_method(Selection::EpsilonLexicase)
        .with_epsilon_lexicase(0.5)
        .with_number_of_couples(10)
        .with_population_size(20)
        .with_chromosome_length(ChromosomeLength::Fixed(4))
        .with_alleles(alleles)
        .with_max_generations(20)
        .with_fitness_fn(|_dna: &[Gene]| 0.0) // triggers calculate_fitness() during init
        .with_initialization_fn(
            genetic_algorithms::initializers::generic_random_initialization::<MultiCaseChromosome>,
        );
    let result = ga.run_lexicase();
    assert!(
        result.is_ok(),
        "run_lexicase() with EpsilonLexicase returned Err: {:?}",
        result.err()
    );
    let population = result.unwrap();
    assert!(
        !population.chromosomes.is_empty(),
        "run_lexicase() with EpsilonLexicase produced an empty population"
    );
}

/// Proves that calling the STANDARD `run()` path with `Selection::Lexicase` returns
/// `Err(GaError::ConfigurationError)` with a message containing `run_lexicase`.
/// This is the T01 guard from Plan 01: misuse of the standard entry point is
/// rejected with a helpful error regardless of chromosome type.
#[test]
fn test_run_lexicase_on_non_vector_fitness_returns_error() {
    let mut ga = build_ga(Selection::Lexicase);
    let result = ga.run();
    match result {
        Err(GaError::ConfigurationError(msg)) => {
            assert!(
                msg.contains("run_lexicase"),
                "ConfigurationError message does not mention 'run_lexicase': {msg}"
            );
        }
        Err(other) => panic!("Expected ConfigurationError, got: {other:?}"),
        Ok(_) => panic!("Expected Err, but run() returned Ok for Selection::Lexicase"),
    }
}

/// TRAITS-01 / D-04: after a lexicase run every chromosome's scalar `fitness()` equals
/// the mean of its `fitness_values()` (the sync performed inside `factory_lexicase`).
#[test]
fn test_lexicase_mean_sync_in_run() {
    // Use 1 generation so the run is fast and the invariant is easy to check.
    let alleles = vec![
        Gene { id: 1 },
        Gene { id: 2 },
        Gene { id: 3 },
        Gene { id: 4 },
        Gene { id: 5 },
        Gene { id: 6 },
        Gene { id: 7 },
        Gene { id: 8 },
    ];
    let mut ga_1gen = Ga::<MultiCaseChromosome>::new()
        .with_rng_seed(7)
        .with_selection_method(Selection::Lexicase)
        .with_number_of_couples(10)
        .with_population_size(20)
        .with_chromosome_length(ChromosomeLength::Fixed(4))
        .with_alleles(alleles)
        .with_max_generations(1)
        .with_fitness_fn(|_dna: &[Gene]| 0.0) // triggers calculate_fitness() during init
        .with_initialization_fn(
            genetic_algorithms::initializers::generic_random_initialization::<MultiCaseChromosome>,
        );
    let population = ga_1gen.run_lexicase().expect("run_lexicase failed");
    for (i, c) in population.chromosomes.iter().enumerate() {
        let fv = VectorFitness::fitness_values(c);
        if fv.is_empty() {
            continue;
        }
        let mean = fv.iter().sum::<f64>() / fv.len() as f64;
        let diff = (c.fitness() - mean).abs();
        assert!(
            diff < 1e-9,
            "Chromosome {i}: fitness()={} but mean of fitness_values={mean} (diff={diff})",
            c.fitness()
        );
    }
}

/// Proves that a lexicase GA run preserves diversity: after ~20 generations the final
/// population contains at least 2 distinct `fitness_values()` profiles (specialists
/// are not collapsed to a single identical vector).
#[test]
fn test_run_lexicase_diversity() {
    let mut ga = build_ga(Selection::Lexicase);
    let population = ga.run_lexicase().expect("run_lexicase failed");

    // Collect unique fitness_values profiles.
    let mut unique_profiles: Vec<Vec<i64>> = Vec::new();
    for c in &population.chromosomes {
        let fv = c.fitness_values();
        if fv.is_empty() {
            continue;
        }
        // Convert to integer-bits for hashing (values come from gene ids which are integers).
        let profile: Vec<i64> = fv.iter().map(|&v| v.to_bits() as i64).collect();
        if !unique_profiles.contains(&profile) {
            unique_profiles.push(profile);
        }
    }

    // Best chromosome must have non-empty fitness_values (engine is wired correctly).
    assert!(
        !population.best_chromosome.fitness_values().is_empty(),
        "best_chromosome has empty fitness_values after lexicase run"
    );

    // Diversity assertion: at least 2 distinct profiles.
    // With Gene ids 1..=8 and chromosome length 4, the search space is large enough
    // that 20 generations on a population of 20 preserves multiple specialists.
    // Fall back to a weaker assertion (run completes) only if it proves empirically flaky.
    assert!(
        unique_profiles.len() >= 2,
        "Expected >= 2 distinct fitness_values profiles in final population, got {}",
        unique_profiles.len()
    );
}

/// Local search in the lexicase loop gets the penalised fitness (D-01, LS-07):
/// the operator's function returns exactly what the engine stored for the offspring.
#[test]
fn test_lexicase_local_search_sees_penalised_fitness() {
    use genetic_algorithms::{
        configuration::ProblemSolving,
        constraints::PenaltyStrategy,
        operations::LocalSearchContext,
        traits::{ChromosomeLocalSearch, LinearChromosome},
    };
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;

    struct CompareStored {
        calls: AtomicUsize,
    }

    impl ChromosomeLocalSearch<MultiCaseChromosome> for CompareStored {
        fn improve(
            &self,
            individual: &mut MultiCaseChromosome,
            fitness_fn: &(dyn Fn(&[Gene]) -> f64 + Sync),
            _ctx: &mut LocalSearchContext<'_>,
        ) -> Result<usize, GaError> {
            self.calls.fetch_add(1, Ordering::SeqCst);
            let seen = fitness_fn(individual.dna());
            if seen.to_bits() != individual.fitness().to_bits() {
                return Err(GaError::LocalSearchError(format!(
                    "fitness_fn gave {seen}, stored fitness is {}",
                    individual.fitness()
                )));
            }
            Ok(0)
        }
    }

    // Same scalar the fixture's `calculate_fitness` stores: the mean of the gene ids.
    fn mean_id(dna: &[Gene]) -> f64 {
        dna.iter().map(|g| f64::from(g.id)).sum::<f64>() / dna.len() as f64
    }

    // Ids add up to more than 10 for most chromosomes, so most are infeasible.
    fn over_ten(dna: &[Gene]) -> f64 {
        (dna.iter().map(|g| f64::from(g.id)).sum::<f64>() - 10.0).max(0.0)
    }

    let operator = Arc::new(CompareStored {
        calls: AtomicUsize::new(0),
    });
    let mut ga = build_ga(Selection::Lexicase)
        .with_fitness_fn(mean_id)
        .with_problem_solving(ProblemSolving::Maximization)
        .with_constraint_fns(vec![over_ten])
        .with_penalty_strategy(PenaltyStrategy::Static { coefficient: 5.0 })
        .with_local_search_operator(operator.clone())
        .build()
        .expect("build");

    ga.run_lexicase()
        .expect("the operator saw a different fitness than the stored one");
    assert!(operator.calls.load(Ordering::SeqCst) > 0);
}

/// Feasibility rules in the lexicase loop (Phase 91, plan 01, #297).
mod lexicase_feasibility_rules {
    use super::build_ga;
    use crate::structures::{Gene, MultiCaseChromosome};
    use genetic_algorithms::{
        configuration::ProblemSolving,
        constraints::ConstraintHandling,
        ga::{Ga, TerminationCause},
        operations::{Extension, Selection},
        population::Population,
        stats::GenerationStats,
        traits::{
            ChromosomeT, ConfigurationT, ExtensionConfig, LinearChromosome, NichingConfig,
            SelectionConfig, StoppingConfig,
        },
    };
    use std::ops::ControlFlow;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Mutex;

    fn id_sum(dna: &[Gene]) -> f64 {
        dna.iter().map(|g| f64::from(g.id)).sum()
    }

    /// Feasible when the ids add up to at most 14.
    fn above_14(dna: &[Gene]) -> f64 {
        (id_sum(dna) - 14.0).max(0.0)
    }

    /// Feasible when the ids add up to at least 20.
    fn below_20(dna: &[Gene]) -> f64 {
        (20.0 - id_sum(dna)).max(0.0)
    }

    /// Hands out the individuals in turn: one `feasible_id` chromosome for every
    /// three `infeasible_id` ones.
    fn init_with(
        feasible_id: i32,
        infeasible_id: i32,
    ) -> impl Fn(usize, Option<&[Gene]>) -> Vec<Gene> + Send + Sync + 'static {
        init_one_in(4, feasible_id, infeasible_id)
    }

    /// One `feasible_id` chromosome in every `n`, the others `infeasible_id`.
    fn init_one_in(
        n: usize,
        feasible_id: i32,
        infeasible_id: i32,
    ) -> impl Fn(usize, Option<&[Gene]>) -> Vec<Gene> + Send + Sync + 'static {
        let next = AtomicUsize::new(0);
        move |len, _alleles| {
            let id = if next.fetch_add(1, Ordering::SeqCst).is_multiple_of(n) {
                feasible_id
            } else {
                infeasible_id
            };
            vec![Gene { id }; len]
        }
    }

    fn check_every_generation(
        problem_solving: ProblemSolving,
        constraint: fn(&[Gene]) -> f64,
        feasible_id: i32,
        infeasible_id: i32,
    ) {
        check_with(
            problem_solving,
            constraint,
            feasible_id,
            infeasible_id,
            |ga| ga,
        );
    }

    /// `configure` adds whatever the case under test needs (niching, extension).
    fn check_with(
        problem_solving: ProblemSolving,
        constraint: fn(&[Gene]) -> f64,
        feasible_id: i32,
        infeasible_id: i32,
        configure: impl FnOnce(Ga<MultiCaseChromosome>) -> Ga<MultiCaseChromosome>,
    ) {
        // Few couples: the parents are not all replaced, so both kinds survive a while.
        let mut ga = configure(
            build_ga(Selection::Lexicase)
                .with_number_of_couples(2)
                .with_problem_solving(problem_solving)
                .with_initialization_fn(init_with(feasible_id, infeasible_id))
                .with_constraint_fns(vec![constraint])
                .with_constraint_handling(ConstraintHandling::FeasibilityRules),
        )
        .build()
        .expect("build");

        let mixed = AtomicUsize::new(0);
        let failure: Mutex<Option<String>> = Mutex::new(None);
        let callback = |generation: &usize,
                        population: &Population<MultiCaseChromosome>,
                        _stats: &GenerationStats,
                        _cause: &TerminationCause| {
            let mut worst_feasible: Option<f64> = None;
            let mut best_infeasible: Option<f64> = None;
            for c in &population.chromosomes {
                let f = c.fitness();
                if constraint(c.dna()) > 0.0 {
                    best_infeasible = Some(match best_infeasible {
                        Some(b) if ranks_below(problem_solving, f, b) => b,
                        _ => f,
                    });
                } else {
                    worst_feasible = Some(match worst_feasible {
                        Some(w) if ranks_below(problem_solving, f, w) => f,
                        Some(w) => w,
                        None => f,
                    });
                }
            }
            if let (Some(w), Some(b)) = (worst_feasible, best_infeasible) {
                mixed.fetch_add(1, Ordering::SeqCst);
                if !ranks_below(problem_solving, b, w) {
                    failure.lock().unwrap().get_or_insert(format!(
                        "generation {generation}: worst feasible {w}, best infeasible {b}"
                    ));
                }
            }
            ControlFlow::Continue(())
        };
        let best = ga
            .run_lexicase_with_callback(Some(callback), 1)
            .expect("run")
            .best_chromosome
            .clone();

        assert_eq!(
            *failure.lock().unwrap(),
            None,
            "{problem_solving:?}: an infeasible individual outranks a feasible one"
        );
        assert!(
            mixed.load(Ordering::SeqCst) >= 1,
            "{problem_solving:?}: no generation held both kinds"
        );
        assert_eq!(
            constraint(best.dna()),
            0.0,
            "{problem_solving:?}: the final best is infeasible"
        );
    }

    fn ranks_below(problem_solving: ProblemSolving, worse: f64, better: f64) -> bool {
        match problem_solving {
            ProblemSolving::Maximization => worse < better,
            _ => worse > better,
        }
    }

    #[test]
    fn lexicase_feasibility_every_generation_max() {
        check_every_generation(ProblemSolving::Maximization, above_14, 1, 8);
    }

    #[test]
    fn lexicase_feasibility_every_generation_min() {
        check_every_generation(ProblemSolving::Minimization, below_20, 8, 1);
    }

    #[test]
    fn lexicase_feasibility_with_niching() {
        for (problem_solving, constraint, feasible_id, infeasible_id) in [
            (
                ProblemSolving::Maximization,
                above_14 as fn(&[Gene]) -> f64,
                1,
                8,
            ),
            (ProblemSolving::Minimization, below_20, 8, 1),
        ] {
            check_with(
                problem_solving,
                constraint,
                feasible_id,
                infeasible_id,
                |ga| {
                    ga.with_niching_enabled(true)
                        .with_niching_sigma_share(5.0)
                        .with_niching_alpha(1.0)
                },
            );
        }
    }

    /// One feasible individual alone in its niche and 19 infeasible ones in another:
    /// sharing divides their fitness by about 19 and turns the order round unless
    /// the rules run again.
    #[test]
    fn lexicase_feasibility_with_one_crowded_niche() {
        /// Feasible when the ids add up to at most -14.
        fn above_minus_14(dna: &[Gene]) -> f64 {
            (id_sum(dna) + 14.0).max(0.0)
        }
        for (problem_solving, constraint, feasible_id, infeasible_id) in [
            (
                ProblemSolving::Maximization,
                above_minus_14 as fn(&[Gene]) -> f64,
                -4,
                -3,
            ),
            (ProblemSolving::Minimization, below_20, 8, 4),
        ] {
            check_with(
                problem_solving,
                constraint,
                feasible_id,
                infeasible_id,
                |ga| {
                    ga.with_initialization_fn(init_one_in(20, feasible_id, infeasible_id))
                        .with_niching_enabled(true)
                        .with_niching_sigma_share(1.0)
                        .with_niching_alpha(1.0)
                },
            );
        }
    }

    #[test]
    fn lexicase_infeasible_cannot_reach_the_target() {
        // Everyone is infeasible and gets the rule fitness -2.0, above the target.
        let mut ga = build_ga(Selection::Lexicase)
            .with_max_generations(5)
            .with_problem_solving(ProblemSolving::Maximization)
            .with_fitness_target(-10.0)
            .with_constraint_fns(vec![|_: &[Gene]| 2.0])
            .with_constraint_handling(ConstraintHandling::FeasibilityRules)
            .build()
            .expect("build");
        ga.run_lexicase().expect("run");
        assert_eq!(
            ga.termination_cause,
            TerminationCause::GenerationLimitReached
        );
    }

    /// The first feasible individual is a new best, although its fitness is a worse
    /// number than the violation the infeasible best was scored by.
    #[test]
    fn lexicase_first_feasible_best_is_progress() {
        for (problem_solving, constraint, feasible_id, infeasible_id) in [
            (
                ProblemSolving::Maximization,
                above_14 as fn(&[Gene]) -> f64,
                -50,
                4,
            ),
            (ProblemSolving::Minimization, below_20, 8, 4),
        ] {
            let mut ga = build_ga(Selection::Lexicase)
                .with_problem_solving(problem_solving)
                .with_constraint_fns(vec![constraint])
                .with_constraint_handling(ConstraintHandling::FeasibilityRules)
                .with_repair_operator(move |c: &mut MultiCaseChromosome| {
                    c.dna.iter_mut().for_each(|g| g.id = feasible_id);
                    Ok(())
                })
                .with_stagnation_limit(3)
                .build()
                .expect("build");
            // Everyone starts infeasible, and the repair makes every offspring feasible.
            ga.population = Population::new(equal_ids(20, infeasible_id));
            ga.run_lexicase().expect("run");
            // One generation of progress and three without.
            assert_eq!(ga.stats().len(), 4, "{problem_solving:?}");
        }
    }

    /// `count` evaluated individuals with equal genes.
    pub(super) fn equal_ids(count: usize, id: i32) -> Vec<MultiCaseChromosome> {
        let mut c = MultiCaseChromosome::new();
        c.set_dna(vec![Gene { id }; 4].into());
        c.calculate_fitness();
        vec![c; count]
    }

    #[test]
    fn lexicase_feasibility_after_extension() {
        for (problem_solving, constraint, feasible_id, infeasible_id) in [
            (
                ProblemSolving::Maximization,
                above_14 as fn(&[Gene]) -> f64,
                1,
                8,
            ),
            (ProblemSolving::Minimization, below_20, 8, 1),
        ] {
            check_with(
                problem_solving,
                constraint,
                feasible_id,
                infeasible_id,
                |ga| {
                    ga.with_extension_method(Extension::MassGenesis)
                        .with_extension_diversity_threshold(1e9)
                },
            );
        }
    }

    /// A checkpoint of an unconstrained run is priced once by the resuming run.
    #[cfg(feature = "serde")]
    #[test]
    fn lexicase_resume_prices_an_unconstrained_checkpoint() {
        use genetic_algorithms::checkpoint::{save_checkpoint, Checkpoint};
        use genetic_algorithms::constraints::PenaltyStrategy;

        fn mean_id(dna: &[Gene]) -> f64 {
            dna.iter().map(|g| f64::from(g.id)).sum::<f64>() / dna.len() as f64
        }

        let mut first = build_ga(Selection::Lexicase)
            .with_problem_solving(ProblemSolving::Maximization)
            .with_initialization_fn(init_with(1, 8))
            .with_max_generations(3)
            .build()
            .expect("build");
        first.run_lexicase().expect("first run");
        let path =
            std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("phase91_lexicase_resume.json");
        let checkpoint = Checkpoint {
            population: first.population.clone(),
            configuration: first.configuration.clone(),
            generation: 3,
            stats: first.stats().to_vec(),
        };
        save_checkpoint(&checkpoint, &path).expect("save the checkpoint");

        let mut ga = build_ga(Selection::Lexicase)
            .with_problem_solving(ProblemSolving::Maximization)
            .with_max_generations(0)
            .with_constraint_fns(vec![above_14])
            .with_penalty_strategy(PenaltyStrategy::Static { coefficient: 4.0 })
            .with_checkpoint(path)
            .build()
            .expect("build");
        let population = ga.run_lexicase().expect("resume");

        let mut infeasible = 0;
        for c in population
            .chromosomes
            .iter()
            .chain(std::iter::once(&population.best_chromosome))
        {
            let violation = above_14(c.dna());
            infeasible += usize::from(violation > 0.0);
            let want = if violation > 0.0 {
                mean_id(c.dna()) - 4.0 * violation
            } else {
                mean_id(c.dna())
            };
            assert_eq!(c.fitness(), want, "not exactly one penalty");
        }
        assert!(infeasible > 0, "the test needs infeasible individuals");
    }
}

/// Chromosomes that compute their own fitness, in an engine without `with_fitness_fn`.
mod self_evaluating {
    use super::build_ga;
    use crate::structures::{Gene, MultiCaseChromosome};
    use genetic_algorithms::{
        configuration::ProblemSolving,
        constraints::PenaltyStrategy,
        ga::Ga,
        operations::Selection,
        population::Population,
        traits::{ChromosomeT, ConfigurationT, LinearChromosome, StoppingConfig},
    };

    fn id_sum(dna: &[Gene]) -> f64 {
        dna.iter().map(|g| f64::from(g.id)).sum()
    }

    /// Every DNA of these tests is infeasible.
    fn above_6(dna: &[Gene]) -> f64 {
        (id_sum(dna) - 6.0).max(0.0)
    }

    /// Everyone, the stored best included, carries exactly one Static penalty of 10.
    fn assert_one_penalty(population: &Population<MultiCaseChromosome>, context: &str) {
        for c in population
            .chromosomes
            .iter()
            .chain(std::iter::once(&population.best_chromosome))
        {
            assert!(above_6(c.dna()) > 0.0);
            assert_eq!(
                c.fitness(),
                id_sum(c.dna()) / c.dna().len() as f64 - 10.0 * above_6(c.dna()),
                "{context}: not exactly one penalty"
            );
        }
    }

    fn penalised(selection: Selection, generations: usize) -> Ga<MultiCaseChromosome> {
        let mut ga = build_ga(selection)
            .with_max_generations(generations)
            .with_problem_solving(ProblemSolving::Maximization)
            .with_constraint_fns(vec![above_6])
            .with_penalty_strategy(PenaltyStrategy::Static { coefficient: 10.0 });
        ga.fitness_fn = None;
        let individuals = (0..20)
            .map(|i| {
                let mut c = MultiCaseChromosome::new();
                c.set_dna(vec![Gene { id: 3 + i % 4 }; 4].into());
                c.calculate_fitness();
                c
            })
            .collect();
        ga.population = Population::new(individuals);
        ga.build().expect("build")
    }

    #[test]
    fn self_evaluating_second_run_penalises_once() {
        // Runs of 0 generations show the starting prices themselves.
        let (mut ga, mut lexicase) = (
            penalised(Selection::Tournament, 2),
            penalised(Selection::Lexicase, 2),
        );
        for generations in [2, 0, 0, 2] {
            ga = ga.with_max_generations(generations);
            assert_one_penalty(ga.run().expect("run"), "standard");
            lexicase = lexicase.with_max_generations(generations);
            assert_one_penalty(lexicase.run_lexicase().expect("run"), "lexicase");
        }
    }

    #[cfg(feature = "serde")]
    #[test]
    fn self_evaluating_resume_penalises_once() {
        use genetic_algorithms::checkpoint::{save_checkpoint, Checkpoint};

        let mut first = penalised(Selection::Tournament, 2);
        first.run().expect("run");
        let path = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join("phase91_self_evaluating_resume.json");
        let checkpoint = Checkpoint {
            population: first.population.clone(),
            configuration: first.configuration.clone(),
            generation: 2,
            stats: first.stats().to_vec(),
        };
        save_checkpoint(&checkpoint, &path).expect("save the checkpoint");
        let mut ga = penalised(Selection::Tournament, 0).with_checkpoint(path);
        assert_one_penalty(ga.run().expect("resume"), "resume");
    }
}

/// The Adaptive penalty coefficient in the lexicase loop (Phase 91, plan 02, #297).
mod lexicase_adaptive_penalty {
    use super::build_ga;
    use super::lexicase_feasibility_rules::equal_ids;
    use crate::structures::{Gene, MultiCaseChromosome};
    use genetic_algorithms::{
        configuration::ProblemSolving,
        constraints::PenaltyStrategy,
        ga::{Ga, TerminationCause},
        operations::{Extension, Selection},
        population::Population,
        stats::GenerationStats,
        traits::{
            ChromosomeT, ConfigurationT, CrossoverConfig, ExtensionConfig, LinearChromosome,
            NichingConfig, StoppingConfig,
        },
    };
    use std::ops::ControlFlow;
    use std::sync::Mutex;

    const BOTH: [ProblemSolving; 2] = [ProblemSolving::Minimization, ProblemSolving::Maximization];

    /// The scalar the fixture's `calculate_fitness` stores: the mean of the gene ids.
    fn mean_id(dna: &[Gene]) -> f64 {
        dna.iter().map(|g| f64::from(g.id)).sum::<f64>() / dna.len() as f64
    }

    /// A violation of at least 1.0 for every DNA, so every individual is infeasible.
    fn always_violated(dna: &[Gene]) -> f64 {
        1.0 + dna.iter().map(|g| f64::from(g.id)).sum::<f64>() * 0.01
    }

    fn adaptive(initial: f64, window: usize) -> PenaltyStrategy {
        PenaltyStrategy::Adaptive {
            initial_coefficient: initial,
            window_size: window,
        }
    }

    /// `initial` raised once per completed window of `window` generations.
    fn raised(initial: f64, window: usize, generation: usize) -> f64 {
        initial * 1.1_f64.powi((generation / window) as i32)
    }

    fn implied(c: &MultiCaseChromosome, problem_solving: ProblemSolving) -> f64 {
        let (raw, violation) = (mean_id(c.dna()), always_violated(c.dna()));
        match problem_solving {
            ProblemSolving::Maximization => (raw - c.fitness()) / violation,
            _ => (c.fitness() - raw) / violation,
        }
    }

    /// Runs the lexicase loop with a callback after every generation; `want`
    /// maps the generation index to the coefficient everyone (or only the stored
    /// best) is priced on.
    /// Returns the number of generations checked.
    fn run_checked(
        ga: &mut Ga<MultiCaseChromosome>,
        generations: usize,
        problem_solving: ProblemSolving,
        best_only: bool,
        want: impl Fn(usize) -> f64,
    ) -> usize {
        let failure: Mutex<Option<String>> = Mutex::new(None);
        let seen = std::sync::atomic::AtomicUsize::new(0);
        let callback = |index: &usize,
                        population: &Population<MultiCaseChromosome>,
                        _stats: &GenerationStats,
                        _cause: &TerminationCause| {
            // The call after the last generation repeats it with the generation limit as index.
            if *index == generations {
                return ControlFlow::Continue(());
            }
            seen.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            let want = want(*index);
            let everyone: &[_] = if best_only {
                &[]
            } else {
                &population.chromosomes
            };
            for c in everyone
                .iter()
                .chain(std::iter::once(&population.best_chromosome))
            {
                let got = implied(c, problem_solving);
                if (got - want).abs() > want.abs() * 1e-9 {
                    failure.lock().unwrap().get_or_insert(format!(
                        "generation {index}: priced on {got}, expected {want}"
                    ));
                }
            }
            ControlFlow::Continue(())
        };
        ga.run_lexicase_with_callback(Some(callback), 1)
            .expect("run");
        assert_eq!(*failure.lock().unwrap(), None, "{problem_solving:?}");
        seen.load(std::sync::atomic::Ordering::SeqCst)
    }

    fn infeasible_ga(
        problem_solving: ProblemSolving,
        generations: usize,
    ) -> Ga<MultiCaseChromosome> {
        build_ga(Selection::Lexicase)
            .with_max_generations(generations)
            .with_problem_solving(problem_solving)
            .with_constraint_fns(vec![always_violated])
    }

    #[test]
    fn lexicase_adaptive_coefficient_follows_windows() {
        for problem_solving in BOTH {
            let mut ga = infeasible_ga(problem_solving, 7)
                .with_penalty_strategy(adaptive(4.0, 3))
                .build()
                .expect("build");
            let seen = run_checked(&mut ga, 7, problem_solving, false, |index| {
                raised(4.0, 3, index + 1)
            });
            assert!(seen >= 7, "{problem_solving:?}: {seen} generations");
        }
    }

    /// The lexicase selection resets every parent to the raw mean of its case
    /// scores; each one is priced again, so a Static penalty is on every
    /// individual exactly once, also after an extension strategy regrew the
    /// population, and with niching, whose shared fitness must be undone first.
    #[test]
    fn lexicase_extension_scores_each_individual_once() {
        for method in [Extension::MassGenesis, Extension::MassDegeneration] {
            for (problem_solving, niching) in BOTH.into_iter().flat_map(|p| [(p, false), (p, true)])
            {
                let mut ga = infeasible_ga(problem_solving, 6)
                    .with_penalty_strategy(PenaltyStrategy::Static { coefficient: 2.5 })
                    .with_niching_enabled(niching)
                    .with_niching_sigma_share(5.0)
                    .with_extension_method(method)
                    .with_extension_diversity_threshold(1e9)
                    .build()
                    .expect("build");
                let seen = run_checked(&mut ga, 6, problem_solving, false, |_| 2.5);
                assert!(seen >= 1, "{method:?}/{problem_solving:?}");
            }
        }
    }

    /// Sharing divides the fitness by the niche count; the best is judged on the real price.
    #[test]
    fn lexicase_niching_judges_the_best_on_the_unshared_price() {
        for problem_solving in BOTH {
            let mut ga = infeasible_ga(problem_solving, 6)
                .with_penalty_strategy(PenaltyStrategy::Static { coefficient: 2.5 })
                .with_niching_enabled(true)
                .with_niching_sigma_share(5.0)
                .build()
                .expect("build");
            let seen = run_checked(&mut ga, 6, problem_solving, true, |_| 2.5);
            assert!(seen >= 6);
        }
    }

    /// A falling coefficient makes an infeasible stored best look better every
    /// generation while the population, all feasible, stays the same.
    #[test]
    fn lexicase_adaptive_lowering_is_not_progress() {
        let mut ga = build_ga(Selection::Lexicase)
            .with_problem_solving(ProblemSolving::Minimization)
            .with_constraint_fns(vec![|dna: &[Gene]| f64::from(dna[0].id < 2)])
            .with_crossover_probability_max(0.0)
            .with_penalty_strategy(adaptive(1.0, 1))
            .with_stagnation_limit(3)
            .build()
            .expect("build");
        ga.population = Population::new(equal_ids(20, 8));
        ga.population
            .decide_best_chromosome(&equal_ids(1, 1)[0], ProblemSolving::Minimization);
        ga.run_lexicase().expect("run");
        assert_eq!(ga.population.best_chromosome.dna()[0].id, 1);
        assert_eq!(ga.stats().len(), 3);
    }

    #[cfg(feature = "serde")]
    #[test]
    fn lexicase_adaptive_resume() {
        use genetic_algorithms::checkpoint::{save_checkpoint, Checkpoint};

        let problem_solving = ProblemSolving::Maximization;
        let mut first = infeasible_ga(problem_solving, 5)
            .with_penalty_strategy(adaptive(4.0, 1))
            .build()
            .expect("build");
        first.run_lexicase().expect("first run");
        let path = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join("phase91_lexicase_adaptive_resume.json");
        let checkpoint = Checkpoint {
            population: first.population.clone(),
            configuration: first.configuration.clone(),
            generation: 5,
            stats: first.stats().to_vec(),
        };
        save_checkpoint(&checkpoint, &path).expect("save the checkpoint");
        // The saved prices are on about 6.44.
        let saved = implied(&first.population.chromosomes[0], problem_solving);
        assert!((saved - 4.0 * 1.1_f64.powi(5)).abs() < 1e-6, "{saved}");

        // The resumed run starts again at 4.0 with a new window of 2; the callback
        // receives the absolute generation index, 5 on entry.
        let mut ga = infeasible_ga(problem_solving, 4)
            .with_penalty_strategy(adaptive(4.0, 2))
            .with_checkpoint(path)
            .build()
            .expect("build");
        let seen = run_checked(&mut ga, 4, problem_solving, false, |index| {
            raised(4.0, 2, index - 5 + 1)
        });
        assert!(seen >= 4, "{seen} generations");
    }
}

/// A second lexicase run reports its own cause, not the one of the first run.
#[test]
fn second_lexicase_run_reports_its_own_termination_cause() {
    use genetic_algorithms::{
        configuration::ProblemSolving, ga::TerminationCause, population::Population,
        stats::GenerationStats,
    };
    use std::ops::ControlFlow;

    // Maximising without a target, so only the generation limit can end the second run.
    let mut ga = build_ga(Selection::Lexicase).with_problem_solving(ProblemSolving::Maximization);
    ga.run_lexicase_with_callback(
        Some(
            |_: &usize,
             _: &Population<MultiCaseChromosome>,
             _: &GenerationStats,
             _: &TerminationCause| ControlFlow::Break(()),
        ),
        1,
    )
    .unwrap();
    assert_eq!(ga.termination_cause, TerminationCause::CallbackRequested);

    ga.run_lexicase().unwrap();
    assert_eq!(
        ga.termination_cause,
        TerminationCause::GenerationLimitReached
    );
}

/// The template reaches every individual that either run loop creates: the random start
/// (fixed and variable length) and the refill after an extension (Phase 98, DEF-01).
///
/// `MultiCaseChromosome` never reads its own fitness function, so the engine gets none.
/// The template carries one that returns a mark; an individual that did not start from the
/// template carries the default function, which returns zero. The crossover is off because
/// the children of a crossover are built without the template by design.
#[test]
fn template_reaches_refilled_individuals() {
    use genetic_algorithms::{
        fitness::FitnessFnWrapper,
        operations::Extension,
        traits::{CrossoverConfig, ExtensionConfig},
    };

    const MARK: f64 = 777.0;
    let alleles: Vec<Gene> = (1..=8).map(|id| Gene { id }).collect();

    for lexicase in [false, true] {
        for length in [
            ChromosomeLength::Fixed(4),
            ChromosomeLength::Variable { min: 2, max: 6 },
        ] {
            let template = MultiCaseChromosome {
                fitness_fn: FitnessFnWrapper::new(|_| MARK),
                ..Default::default()
            };

            let selection = if lexicase {
                Selection::Lexicase
            } else {
                Selection::Tournament
            };
            let mut ga = Ga::<MultiCaseChromosome>::new()
                .with_rng_seed(42)
                .with_chromosome_template(template)
                .with_selection_method(selection)
                .with_number_of_couples(10)
                .with_population_size(20)
                .with_chromosome_length(length)
                .with_alleles(alleles.clone())
                .with_max_generations(3)
                .with_crossover_probability_max(0.0)
                .with_extension_method(Extension::MassExtinction)
                .with_extension_diversity_threshold(1e9)
                .with_extension_survival_rate(0.5)
                .with_initialization_fn(
                    genetic_algorithms::initializers::generic_random_initialization::<
                        MultiCaseChromosome,
                    >,
                )
                .build()
                .expect("build");

            let population = if lexicase {
                ga.run_lexicase()
            } else {
                ga.run()
            }
            .expect("the run must finish");

            for (i, c) in population.chromosomes.iter().enumerate() {
                assert_eq!(
                    c.fitness_fn.call(&[]),
                    MARK,
                    "individual {i} did not start from the template \
                     (lexicase loop: {lexicase}, length: {length:?})"
                );
            }
        }
    }
}
