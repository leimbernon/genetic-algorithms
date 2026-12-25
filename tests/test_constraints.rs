use genetic_algorithms::chromosomes::Range as RangeChromosome;
use genetic_algorithms::configuration::ProblemSolving;
use genetic_algorithms::constraints::{
    apply_dynamic_penalty, apply_static_penalty, total_violation, validate_penalty_strategy,
    PenaltyStrategy,
};
use genetic_algorithms::error::GaError;
use genetic_algorithms::ga::Ga;
use genetic_algorithms::genotypes::Range as RangeGene;
use genetic_algorithms::initializers::range_random_initialization;
use genetic_algorithms::operations::{Crossover, Mutation, Selection, Survivor};
use genetic_algorithms::traits::{
    ConfigurationT, CrossoverConfig, LinearChromosome, MutationConfig, SelectionConfig,
    StoppingConfig,
};
use std::borrow::Cow;

#[test]
fn test_total_violation() {
    assert_eq!(total_violation(&[]), 0.0);
    assert_eq!(total_violation(&[1.0, 2.0, 3.0]), 6.0);
    assert_eq!(total_violation(&[0.0, 0.0, 0.0]), 0.0);
}

#[test]
fn test_static_penalty() {
    let penalized = apply_static_penalty(10.0, 5.0, 2.0);
    assert!((penalized - 20.0).abs() < 1e-10);
}

#[test]
fn test_dynamic_penalty() {
    let penalized = apply_dynamic_penalty(10.0, 5.0, 10, 0.5, 2.0, 1.0);
    // (0.5 * 10)^2 * 5 = 25 * 5 = 125, plus 10 = 135
    assert!((penalized - 135.0).abs() < 1e-10);
}

#[test]
fn test_validate_penalty_strategy() {
    assert!(validate_penalty_strategy(&PenaltyStrategy::None).is_ok());
    assert!(validate_penalty_strategy(&PenaltyStrategy::Static { coefficient: 10.0 }).is_ok());
    assert!(validate_penalty_strategy(&PenaltyStrategy::Static { coefficient: -1.0 }).is_err());
    assert!(validate_penalty_strategy(&PenaltyStrategy::Adaptive {
        initial_coefficient: 1.0,
        window_size: 5
    })
    .is_ok());
    assert!(validate_penalty_strategy(&PenaltyStrategy::Adaptive {
        initial_coefficient: 1.0,
        window_size: 0
    })
    .is_err());
}

#[test]
fn test_constraint_handling_ga_with_static_penalty() {
    let n: i32 = 8;
    let alleles = vec![RangeGene::new(0, vec![(0, n - 1)], 0)];
    let alleles_clone = alleles.clone();

    // Constraint: solution sum must be >= 24 (violation = max(0, 24 - sum))
    let constraint = |dna: &[RangeGene<i32>]| {
        let sum: i32 = dna.iter().map(|g| g.value()).sum();
        (24.0 - sum as f64).max(0.0)
    };

    let mut ga: Ga<RangeChromosome<i32>> = Ga::new()
        .with_chromosome_length(genetic_algorithms::ChromosomeLength::Fixed(
            n.try_into().unwrap(),
        ))
        .with_population_size(50)
        .with_initialization_fn(move |genes_per_chromosome, _| {
            range_random_initialization(genes_per_chromosome, Some(&alleles_clone))
        })
        .with_fitness_fn(|dna: &[RangeGene<i32>]| {
            let sum: i32 = dna.iter().map(|g| g.value()).sum();
            -(sum as f64) // Minimization: lower absolute sum = better
        })
        .with_selection_method(Selection::Tournament)
        .with_crossover_method(Crossover::Uniform)
        .with_mutation_method(Mutation::Swap)
        .with_problem_solving(ProblemSolving::Minimization)
        .with_survivor_method(Survivor::Fitness)
        .with_max_generations(50)
        .with_constraint_fns(vec![constraint])
        .with_penalty_strategy(PenaltyStrategy::Static { coefficient: 100.0 })
        .build()
        .expect("Failed to build GA");

    let _population = ga.run().expect("GA run failed");
}

#[test]
fn test_repair_operator() {
    let n: i32 = 8;
    let alleles = vec![RangeGene::new(0, vec![(0, n - 1)], 0)];
    let alleles_clone = alleles.clone();

    // Repair operator: clamp all gene values to max of 3
    let repair = move |c: &mut RangeChromosome<i32>| -> Result<(), GaError> {
        let dna = c.dna().to_vec();
        let clamped: Vec<RangeGene<i32>> = dna
            .into_iter()
            .map(|g| {
                let val = g.value();
                let clamped_val = val.min(3);
                RangeGene::new(0, vec![(0, n - 1)], clamped_val)
            })
            .collect();
        c.set_dna(Cow::Owned(clamped));
        Ok(())
    };

    let mut ga: Ga<RangeChromosome<i32>> = Ga::new()
        .with_chromosome_length(genetic_algorithms::ChromosomeLength::Fixed(
            n.try_into().unwrap(),
        ))
        .with_population_size(30)
        .with_initialization_fn(move |genes_per_chromosome, _| {
            range_random_initialization(genes_per_chromosome, Some(&alleles_clone))
        })
        .with_fitness_fn(|dna: &[RangeGene<i32>]| {
            let sum: i32 = dna.iter().map(|g| g.value()).sum();
            -sum as f64
        })
        .with_selection_method(Selection::Tournament)
        .with_crossover_method(Crossover::Uniform)
        .with_mutation_method(Mutation::Swap)
        .with_problem_solving(ProblemSolving::Minimization)
        .with_survivor_method(Survivor::Fitness)
        .with_max_generations(10)
        .with_repair_operator(repair)
        .build()
        .expect("Failed to build GA with repair");

    let _population = ga.run().expect("GA run failed");
}

#[test]
fn test_constraint_handling_adaptive_penalty() {
    let n: i32 = 8;
    let alleles = vec![RangeGene::new(0, vec![(0, n - 1)], 0)];
    let alleles_clone = alleles.clone();

    // Constraint: sum must be >= 20 (violation = max(0, 20 - sum))
    let constraint = |dna: &[RangeGene<i32>]| {
        let sum: i32 = dna.iter().map(|g| g.value()).sum();
        (20.0 - sum as f64).max(0.0)
    };

    let mut ga: Ga<RangeChromosome<i32>> = Ga::new()
        .with_chromosome_length(genetic_algorithms::ChromosomeLength::Fixed(
            n.try_into().unwrap(),
        ))
        .with_population_size(50)
        .with_initialization_fn(move |genes_per_chromosome, _| {
            range_random_initialization(genes_per_chromosome, Some(&alleles_clone))
        })
        .with_fitness_fn(|dna: &[RangeGene<i32>]| {
            let sum: i32 = dna.iter().map(|g| g.value()).sum();
            -(sum as f64)
        })
        .with_selection_method(Selection::Tournament)
        .with_crossover_method(Crossover::Uniform)
        .with_mutation_method(Mutation::Swap)
        .with_problem_solving(ProblemSolving::Minimization)
        .with_survivor_method(Survivor::Fitness)
        .with_max_generations(50)
        .with_constraint_fns(vec![constraint])
        .with_penalty_strategy(PenaltyStrategy::Adaptive {
            initial_coefficient: 50.0,
            window_size: 10,
        })
        .build()
        .expect("Failed to build GA with adaptive penalty");

    let result = ga.run();
    assert!(
        result.is_ok(),
        "GA with adaptive penalty should succeed, got: {:?}",
        result.err()
    );
}

#[test]
fn test_constraint_handling_feasibility_rules() {
    use genetic_algorithms::constraints::ConstraintHandling;

    let n: i32 = 8;
    let alleles = vec![RangeGene::new(0, vec![(0, n - 1)], 0)];
    let alleles_clone = alleles.clone();

    // Constraint: sum must be >= 24 (violation = max(0, 24 - sum))
    let constraint = |dna: &[RangeGene<i32>]| {
        let sum: i32 = dna.iter().map(|g| g.value()).sum();
        (24.0 - sum as f64).max(0.0)
    };

    let mut ga: Ga<RangeChromosome<i32>> = Ga::new()
        .with_chromosome_length(genetic_algorithms::ChromosomeLength::Fixed(
            n.try_into().unwrap(),
        ))
        .with_population_size(50)
        .with_initialization_fn(move |genes_per_chromosome, _| {
            range_random_initialization(genes_per_chromosome, Some(&alleles_clone))
        })
        .with_fitness_fn(|dna: &[RangeGene<i32>]| {
            let sum: i32 = dna.iter().map(|g| g.value()).sum();
            -(sum as f64)
        })
        .with_selection_method(Selection::Tournament)
        .with_crossover_method(Crossover::Uniform)
        .with_mutation_method(Mutation::Swap)
        .with_problem_solving(ProblemSolving::Minimization)
        .with_survivor_method(Survivor::Fitness)
        .with_max_generations(50)
        .with_constraint_fns(vec![constraint])
        .with_constraint_handling(ConstraintHandling::FeasibilityRules)
        .build()
        .expect("Failed to build GA with feasibility rules");

    let result = ga.run();
    assert!(
        result.is_ok(),
        "GA with feasibility rules should succeed, got: {:?}",
        result.err()
    );
}

// ---------------------------------------------------------------------------
// Penalty direction and local search (Phase 87, plan 05)
// ---------------------------------------------------------------------------

mod penalty_direction {
    use super::*;
    use genetic_algorithms::constraints::ConstraintHandling;
    use genetic_algorithms::operations::LocalSearchContext;
    use genetic_algorithms::traits::{ChromosomeLocalSearch, ChromosomeT};
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::sync::Arc;

    pub(super) type Chrom = RangeChromosome<f64>;
    pub(super) type Gene = RangeGene<f64>;
    type ExpectedFn = Box<dyn Fn(&[Gene]) -> f64 + Send + Sync>;

    pub(super) const BOTH: [ProblemSolving; 2] =
        [ProblemSolving::Minimization, ProblemSolving::Maximization];

    pub(super) fn sphere(dna: &[Gene]) -> f64 {
        dna.iter().map(|g| g.value * g.value).sum()
    }

    fn zero(_dna: &[Gene]) -> f64 {
        0.0
    }

    /// How far each gene's magnitude exceeds 1.
    pub(super) fn excess(dna: &[Gene]) -> f64 {
        dna.iter().map(|g| (g.value.abs() - 1.0).max(0.0)).sum()
    }

    /// The common setup, without a fitness function and without constraint functions.
    pub(super) fn base(problem_solving: ProblemSolving, generations: usize) -> Ga<Chrom> {
        Ga::new()
            .with_population_size(30)
            .with_chromosome_length(genetic_algorithms::ChromosomeLength::Fixed(5))
            .with_max_generations(generations)
            .with_problem_solving(problem_solving)
            .with_selection_method(Selection::Tournament)
            .with_crossover_method(Crossover::Uniform)
            .with_mutation_method(Mutation::Gaussian(
                genetic_algorithms::operations::GaussianParams { sigma: None },
            ))
            .with_survivor_method(Survivor::Fitness)
            .with_alleles(vec![RangeGene::new(0, vec![(-10.0_f64, 10.0)], 0.0)])
            .with_initialization_fn(range_random_initialization::<f64>)
    }

    pub(super) fn builder(
        problem_solving: ProblemSolving,
        generations: usize,
        fitness: fn(&[Gene]) -> f64,
    ) -> Ga<Chrom> {
        base(problem_solving, generations)
            .with_fitness_fn(fitness)
            .with_constraint_fns(vec![excess])
    }

    /// Raw fitness plus (minimising) or minus (maximising) `coefficient * violation`.
    fn expected(
        raw: f64,
        violation: f64,
        coefficient: f64,
        problem_solving: ProblemSolving,
    ) -> f64 {
        if violation <= 0.0 {
            return raw;
        }
        match problem_solving {
            ProblemSolving::Maximization => raw - coefficient * violation,
            _ => raw + coefficient * violation,
        }
    }

    /// Checks (and optionally moves) every candidate it receives.
    struct Probe {
        /// Compare `fitness_fn(dna)` with the fitness stored on entry.
        compare_stored: bool,
        /// Compare `fitness_fn(dna)` with this function of the DNA.
        expected: Option<ExpectedFn>,
        /// Halve every gene and store the fitness the function returned.
        moves: bool,
        calls: AtomicUsize,
        moved: AtomicBool,
    }

    impl Probe {
        fn new(compare_stored: bool, expected: Option<ExpectedFn>, moves: bool) -> Arc<Self> {
            Arc::new(Self {
                compare_stored,
                expected,
                moves,
                calls: AtomicUsize::new(0),
                moved: AtomicBool::new(false),
            })
        }

        fn calls(&self) -> usize {
            self.calls.load(Ordering::SeqCst)
        }
    }

    impl ChromosomeLocalSearch<Chrom> for Probe {
        fn improve(
            &self,
            individual: &mut Chrom,
            fitness_fn: &(dyn Fn(&[Gene]) -> f64 + Sync),
            _ctx: &mut LocalSearchContext<'_>,
        ) -> Result<usize, GaError> {
            self.calls.fetch_add(1, Ordering::SeqCst);
            let seen = fitness_fn(individual.dna());
            if self.compare_stored && seen.to_bits() != individual.fitness().to_bits() {
                return Err(GaError::LocalSearchError(format!(
                    "fitness_fn gave {seen}, stored fitness is {}",
                    individual.fitness()
                )));
            }
            if let Some(expected) = &self.expected {
                let want = expected(individual.dna());
                if seen.to_bits() != want.to_bits() {
                    return Err(GaError::LocalSearchError(format!(
                        "fitness_fn gave {seen}, expected {want}"
                    )));
                }
            }
            if !self.moves {
                return Ok(0);
            }
            for gene in individual.dna_mut() {
                gene.value *= 0.5;
            }
            self.moved.store(true, Ordering::SeqCst);
            individual.set_fitness(fitness_fn(individual.dna()));
            Ok(1)
        }
    }

    #[test]
    fn direction_initial_population_penalty() {
        let strategies = [
            (PenaltyStrategy::Static { coefficient: 3.0 }, 3.0),
            (
                PenaltyStrategy::Adaptive {
                    initial_coefficient: 4.0,
                    window_size: 10,
                },
                4.0,
            ),
        ];
        for problem_solving in BOTH {
            for (strategy, coefficient) in &strategies {
                let mut ga = builder(problem_solving, 0, sphere)
                    .with_penalty_strategy(strategy.clone())
                    .build()
                    .expect("build");
                let population = ga.run().expect("run");

                let mut infeasible = 0;
                for c in &population.chromosomes {
                    let violation = excess(c.dna());
                    infeasible += usize::from(violation > 0.0);
                    assert_eq!(
                        c.fitness(),
                        expected(sphere(c.dna()), violation, *coefficient, problem_solving),
                        "{problem_solving:?}/{strategy:?}"
                    );
                }
                assert!(infeasible > 0, "the test needs infeasible individuals");
            }
        }
    }

    #[test]
    fn direction_offspring_penalty() {
        for problem_solving in BOTH {
            let mut ga = builder(problem_solving, 5, sphere)
                .with_penalty_strategy(PenaltyStrategy::Static { coefficient: 2.5 })
                .build()
                .expect("build");
            let population = ga.run().expect("run");

            for c in &population.chromosomes {
                assert_eq!(
                    c.fitness(),
                    expected(sphere(c.dna()), excess(c.dna()), 2.5, problem_solving),
                    "{problem_solving:?}"
                );
            }
        }
    }

    fn strategies_for_probe() -> [PenaltyStrategy; 3] {
        [
            PenaltyStrategy::Static { coefficient: 2.0 },
            PenaltyStrategy::Dynamic {
                c: 1.0,
                alpha: 1.0,
                beta: 1.0,
            },
            PenaltyStrategy::Adaptive {
                initial_coefficient: 5.0,
                window_size: 10,
            },
        ]
    }

    #[test]
    fn ls_penalty_operator_sees_penalised_fitness() {
        for problem_solving in BOTH {
            for strategy in strategies_for_probe() {
                for moves in [false, true] {
                    let probe = Probe::new(true, None, moves);
                    let mut ga = builder(problem_solving, 6, sphere)
                        .with_penalty_strategy(strategy.clone())
                        .with_local_search_operator(probe.clone())
                        .build()
                        .expect("build");

                    ga.run().unwrap_or_else(|e| {
                        panic!("{problem_solving:?}/{strategy:?}/moves={moves}: {e}")
                    });
                    assert!(probe.calls() > 0, "the operator never ran");
                }
            }
        }
    }

    #[test]
    fn ls_penalty_is_applied_once() {
        for problem_solving in BOTH {
            let probe = Probe::new(true, None, true);
            let mut ga = builder(problem_solving, 5, sphere)
                .with_penalty_strategy(PenaltyStrategy::Static { coefficient: 2.5 })
                .with_local_search_operator(probe.clone())
                .build()
                .expect("build");
            let population = ga.run().expect("run");

            assert!(
                probe.moved.load(Ordering::SeqCst),
                "the operator never moved"
            );
            for c in &population.chromosomes {
                assert_eq!(
                    c.fitness(),
                    expected(sphere(c.dna()), excess(c.dna()), 2.5, problem_solving),
                    "{problem_solving:?}: penalty not applied exactly once"
                );
            }
        }
    }

    #[test]
    fn ls_penalty_infeasible_stays_worse() {
        let strategies = [
            PenaltyStrategy::Static { coefficient: 10.0 },
            PenaltyStrategy::Adaptive {
                initial_coefficient: 10.0,
                window_size: 10,
            },
        ];
        for problem_solving in BOTH {
            for strategy in &strategies {
                let probe = Probe::new(true, None, true);
                let mut ga = builder(problem_solving, 2, zero)
                    .with_penalty_strategy(strategy.clone())
                    .with_local_search_operator(probe.clone())
                    .build()
                    .expect("build");
                let population = ga.run().expect("run");

                let mut infeasible = 0;
                for c in &population.chromosomes {
                    if excess(c.dna()) > 0.0 {
                        infeasible += 1;
                        let worse = match problem_solving {
                            ProblemSolving::Maximization => c.fitness() < 0.0,
                            _ => c.fitness() > 0.0,
                        };
                        assert!(
                            worse,
                            "{problem_solving:?}/{strategy:?}: infeasible fitness {}",
                            c.fitness()
                        );
                    } else {
                        assert_eq!(c.fitness(), 0.0);
                    }
                }
                assert!(infeasible > 0, "the test needs infeasible survivors");
            }
        }
    }

    #[test]
    fn ls_penalty_ignores_feasibility_rules() {
        // Feasibility rules and no penalty strategy: the operator sees raw fitness.
        let probe = Probe::new(false, Some(Box::new(sphere)), false);
        let mut ga = builder(ProblemSolving::Minimization, 4, sphere)
            .with_constraint_handling(ConstraintHandling::FeasibilityRules)
            .with_local_search_operator(probe.clone())
            .build()
            .expect("build");
        ga.run().expect("the operator saw a penalised fitness");
        assert!(probe.calls() > 0);

        // Feasibility rules and a Static penalty: the operator sees the penalised value.
        let penalised = |dna: &[Gene]| sphere(dna) + 3.0 * excess(dna);
        let probe = Probe::new(false, Some(Box::new(penalised)), false);
        let mut ga = builder(ProblemSolving::Minimization, 4, sphere)
            .with_constraint_handling(ConstraintHandling::FeasibilityRules)
            .with_penalty_strategy(PenaltyStrategy::Static { coefficient: 3.0 })
            .with_local_search_operator(probe.clone())
            .build()
            .expect("build");
        ga.run().expect("the operator saw an unpenalised fitness");
        assert!(probe.calls() > 0);
    }

    /// Evaluates a sentinel DNA 10 times per call.
    struct Evaluator {
        calls: AtomicUsize,
    }

    const SENTINEL: f64 = 12345.678;

    impl ChromosomeLocalSearch<Chrom> for Evaluator {
        fn improve(
            &self,
            individual: &mut Chrom,
            fitness_fn: &(dyn Fn(&[Gene]) -> f64 + Sync),
            _ctx: &mut LocalSearchContext<'_>,
        ) -> Result<usize, GaError> {
            self.calls.fetch_add(1, Ordering::SeqCst);
            let mut dna = individual.dna().to_vec();
            dna[0].value = SENTINEL;
            for _ in 0..10 {
                fitness_fn(&dna);
            }
            Ok(0)
        }
    }

    #[test]
    fn ls_raw_fitness_bypasses_cache() {
        static SENTINEL_EVALUATIONS: AtomicUsize = AtomicUsize::new(0);
        fn counting(dna: &[Gene]) -> f64 {
            if dna[0].value == SENTINEL {
                SENTINEL_EVALUATIONS.fetch_add(1, Ordering::SeqCst);
            }
            sphere(dna)
        }

        let operator = Arc::new(Evaluator {
            calls: AtomicUsize::new(0),
        });
        let mut ga = builder(ProblemSolving::Minimization, 3, counting)
            .with_fitness_cache_size(1000)
            .with_local_search_operator(operator.clone())
            .build()
            .expect("build");
        ga.run().expect("run");

        let calls = operator.calls.load(Ordering::SeqCst);
        assert!(calls > 0);
        assert_eq!(
            SENTINEL_EVALUATIONS.load(Ordering::SeqCst),
            10 * calls,
            "a cached fitness function would be evaluated far less often"
        );
    }
}

// ---------------------------------------------------------------------------
// Feasibility rules in every generation (Phase 91, plan 01, #297)
// ---------------------------------------------------------------------------

mod feasibility_rules {
    use super::penalty_direction::{builder, excess, sphere, Chrom, Gene, BOTH};
    use super::*;
    use genetic_algorithms::constraints::ConstraintHandling;
    use genetic_algorithms::ga::TerminationCause;
    use genetic_algorithms::operations::Extension;
    use genetic_algorithms::population::Population;
    use genetic_algorithms::stats::GenerationStats;
    use genetic_algorithms::traits::{ChromosomeT, ExtensionConfig, NichingConfig};
    use std::ops::ControlFlow;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Mutex;

    pub(super) fn neg_sphere(dna: &[Gene]) -> f64 {
        -sphere(dna)
    }

    /// Initialization closure that hands out the values in turn, one per individual.
    pub(super) fn cycling(
        values: Vec<f64>,
    ) -> impl Fn(usize, Option<&[Gene]>) -> Vec<Gene> + Send + Sync + 'static {
        let next = AtomicUsize::new(0);
        move |len, _alleles| {
            let v = values[next.fetch_add(1, Ordering::SeqCst) % values.len()];
            (0..len)
                .map(|i| Gene::new(i as i32, vec![(-10.0, 10.0)], v))
                .collect()
        }
    }

    /// True when `worse` ranks strictly below `better` for the direction.
    fn ranks_below(problem_solving: ProblemSolving, worse: f64, better: f64) -> bool {
        match problem_solving {
            ProblemSolving::Maximization => worse < better,
            _ => worse > better,
        }
    }

    /// The worst feasible fitness and the best infeasible fitness of a population,
    /// when it holds both kinds.
    pub(super) fn feasible_vs_infeasible(
        problem_solving: ProblemSolving,
        chromosomes: &[Chrom],
    ) -> Option<(f64, f64)> {
        let mut worst_feasible: Option<f64> = None;
        let mut best_infeasible: Option<f64> = None;
        for c in chromosomes {
            let f = c.fitness();
            if excess(c.dna()) > 0.0 {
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
        worst_feasible.zip(best_infeasible)
    }

    /// Runs 10 generations with three quarters of the population infeasible and a better raw
    /// objective in the infeasible region, and checks every generation.
    pub(super) fn check_every_generation(
        problem_solving: ProblemSolving,
        fitness: fn(&[Gene]) -> f64,
    ) {
        check_with(
            problem_solving,
            fitness,
            cycling(vec![0.5, 5.0, 5.0, 5.0]),
            |ga| ga,
        );
    }

    /// Runs 10 generations of the rules from `init` and checks every generation.
    /// `configure` adds whatever the case under test needs (niching, extension).
    pub(super) fn check_with(
        problem_solving: ProblemSolving,
        fitness: fn(&[Gene]) -> f64,
        init: impl Fn(usize, Option<&[Gene]>) -> Vec<Gene> + Send + Sync + 'static,
        configure: impl FnOnce(Ga<Chrom>) -> Ga<Chrom>,
    ) {
        let mut ga = configure(
            builder(problem_solving, 10, fitness)
                .with_initialization_fn(init)
                .with_constraint_handling(ConstraintHandling::FeasibilityRules),
        )
        .build()
        .expect("build");

        let mixed = AtomicUsize::new(0);
        let failure: Mutex<Option<String>> = Mutex::new(None);
        let callback = |generation: &usize,
                        population: &Population<Chrom>,
                        _stats: &GenerationStats,
                        _cause: &TerminationCause| {
            if let Some((worst_feasible, best_infeasible)) =
                feasible_vs_infeasible(problem_solving, &population.chromosomes)
            {
                mixed.fetch_add(1, Ordering::SeqCst);
                if !ranks_below(problem_solving, best_infeasible, worst_feasible) {
                    failure.lock().unwrap().get_or_insert(format!(
                        "generation {generation}: worst feasible {worst_feasible}, \
                         best infeasible {best_infeasible}"
                    ));
                }
            }
            ControlFlow::Continue(())
        };
        let best = ga
            .run_with_callback(Some(callback), 1)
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
            excess(best.dna()),
            0.0,
            "{problem_solving:?}: the final best is infeasible"
        );
    }

    #[test]
    fn max_worst_feasible_is_the_lowest() {
        let mut ga = builder(ProblemSolving::Maximization, 0, sphere)
            .with_initialization_fn(cycling(vec![0.1, 0.9, 1.1]))
            .with_constraint_handling(ConstraintHandling::FeasibilityRules)
            .build()
            .expect("build");
        let population = ga.run().expect("run");

        let (worst_feasible, best_infeasible) =
            feasible_vs_infeasible(ProblemSolving::Maximization, &population.chromosomes)
                .expect("the population must hold both kinds");
        assert!(
            worst_feasible > best_infeasible,
            "worst feasible {worst_feasible} must exceed best infeasible {best_infeasible}"
        );
    }

    #[test]
    fn feasible_outranks_infeasible_every_generation_max() {
        check_every_generation(ProblemSolving::Maximization, sphere);
    }

    #[test]
    fn feasible_outranks_infeasible_every_generation_min() {
        check_every_generation(ProblemSolving::Minimization, neg_sphere);
    }

    fn constant_two(_dna: &[Gene]) -> f64 {
        2.0
    }

    fn constant_tiny(_dna: &[Gene]) -> f64 {
        1e-12
    }

    #[test]
    fn rules_infeasible_cannot_reach_the_target() {
        // Maximization: every individual is infeasible, and its rule fitness (-2.0)
        // is above the target.
        let mut ga = builder(ProblemSolving::Maximization, 5, sphere)
            .with_constraint_fns(vec![constant_two])
            .with_fitness_target(-10.0)
            .with_constraint_handling(ConstraintHandling::FeasibilityRules)
            .build()
            .expect("build");
        ga.run().expect("run");
        assert_eq!(
            ga.termination_cause,
            TerminationCause::GenerationLimitReached,
            "an infeasible individual stopped the Maximization run"
        );

        // Minimization: the rule fitness (1e-12) is within the 1e-9 stop band.
        let mut ga = builder(ProblemSolving::Minimization, 5, sphere)
            .with_constraint_fns(vec![constant_tiny])
            .with_constraint_handling(ConstraintHandling::FeasibilityRules)
            .build()
            .expect("build");
        ga.run().expect("run");
        assert_eq!(
            ga.termination_cause,
            TerminationCause::GenerationLimitReached,
            "an infeasible individual stopped the Minimization run"
        );
    }

    #[test]
    fn target_without_rules_still_stops_the_run() {
        let mut ga = builder(ProblemSolving::Maximization, 5, sphere)
            .with_constraint_fns(vec![constant_two])
            .with_fitness_target(-10.0)
            .build()
            .expect("build");
        ga.run().expect("run");
        assert_eq!(ga.termination_cause, TerminationCause::FitnessTargetReached);
    }

    #[test]
    fn rules_feasible_individual_reaches_the_target() {
        // Feasible genes 0.5 score 1.25 >= 1.0; the infeasible ones rank below it.
        let mut ga = builder(ProblemSolving::Maximization, 5, sphere)
            .with_initialization_fn(cycling(vec![0.5, 5.0]))
            .with_fitness_target(1.0)
            .with_constraint_handling(ConstraintHandling::FeasibilityRules)
            .build()
            .expect("build");
        ga.run().expect("run");
        assert_eq!(ga.termination_cause, TerminationCause::FitnessTargetReached);
    }

    /// 100 minus the sphere: with minimisation the infeasible region is better.
    pub(super) fn shifted(dna: &[Gene]) -> f64 {
        100.0 - sphere(dna)
    }

    /// Like `cycling`, with a gene id offset per value, so that the engine's
    /// niching distance (count of differing gene ids) separates the kinds.
    fn cycling_ids(
        values: Vec<(f64, i32)>,
    ) -> impl Fn(usize, Option<&[Gene]>) -> Vec<Gene> + Send + Sync + 'static {
        let next = AtomicUsize::new(0);
        move |len, _alleles| {
            let (v, offset) = values[next.fetch_add(1, Ordering::SeqCst) % values.len()];
            (0..len)
                .map(|i| Gene::new(offset + i as i32, vec![(-10.0, 10.0)], v))
                .collect()
        }
    }

    #[test]
    fn rules_hold_with_niching() {
        // One feasible individual with its own gene ids, 29 slightly infeasible ones
        // sharing ids. Sharing divides the feasible fitness by 1 and the infeasible
        // ones by about 29, which turns the order round unless the rules run again.
        let mut values = vec![(0.9, 100)];
        values.extend(std::iter::repeat_n((1.1, 0), 29));
        for (problem_solving, fitness) in [
            (
                ProblemSolving::Maximization,
                neg_sphere as fn(&[Gene]) -> f64,
            ),
            (ProblemSolving::Minimization, shifted),
        ] {
            check_with(
                problem_solving,
                fitness,
                cycling_ids(values.clone()),
                |ga| {
                    ga.with_niching_enabled(true)
                        .with_niching_sigma_share(1.0)
                        .with_niching_alpha(1.0)
                },
            );
        }
    }

    /// `fitness == raw + (min) / - (max) coefficient * violation`.
    fn expected_static(dna: &[Gene], coefficient: f64, problem_solving: ProblemSolving) -> f64 {
        let (raw, violation) = (sphere(dna), excess(dna));
        if violation <= 0.0 {
            return raw;
        }
        match problem_solving {
            ProblemSolving::Maximization => raw - coefficient * violation,
            _ => raw + coefficient * violation,
        }
    }

    /// NaN above 9.0 and infinite below -9.0: the constraint cannot be measured there.
    pub(super) fn unmeasurable(dna: &[Gene]) -> f64 {
        if dna[0].value > 9.0 {
            f64::NAN
        } else if dna[0].value < -9.0 {
            f64::INFINITY
        } else {
            0.0
        }
    }

    fn one_plus_sphere(dna: &[Gene]) -> f64 {
        1.0 + sphere(dna)
    }

    #[test]
    fn rules_unmeasurable_violation_keeps_selection_and_stats_alive() {
        for method in [
            Selection::RouletteWheel,
            Selection::StochasticUniversalSampling,
        ] {
            for problem_solving in BOTH {
                for bad in [9.5, -9.5] {
                    let calls = std::sync::Arc::new(AtomicUsize::new(0));
                    let counter = calls.clone();
                    let mut values = vec![bad];
                    values.extend([0.5; 29]);
                    let mut ga = builder(problem_solving, 10, one_plus_sphere)
                        .with_fitness_fn(move |dna: &[Gene]| {
                            counter.fetch_add(1, Ordering::SeqCst);
                            one_plus_sphere(dna)
                        })
                        .with_selection_method(method)
                        .with_initialization_fn(cycling(values))
                        .with_constraint_fns(vec![unmeasurable])
                        .with_constraint_handling(ConstraintHandling::FeasibilityRules)
                        .build()
                        .expect("build");
                    let context = format!("{method:?}/{problem_solving:?}/{bad}");
                    ga.run().expect("run");
                    assert!(
                        calls.load(Ordering::SeqCst) > 30,
                        "{context}: no offspring were produced"
                    );
                    assert!(
                        ga.population
                            .chromosomes
                            .iter()
                            .all(|c| c.fitness().is_finite()),
                        "{context}"
                    );
                    assert!(
                        ga.stats().iter().all(|s| s.diversity.is_finite()),
                        "{context}"
                    );
                    assert_eq!(unmeasurable(ga.population.best_chromosome.dna()), 0.0);
                }
            }
        }
    }

    /// Without an evaluated generation the best is picked from an infeasible, a NaN
    /// and a finite individual, in this order.
    #[test]
    fn rules_never_report_a_nan_best() {
        fn nan_at_half(dna: &[Gene]) -> f64 {
            if dna[0].value == 0.5 {
                f64::NAN
            } else {
                sphere(dna)
            }
        }
        for problem_solving in BOTH {
            let mut ga = builder(problem_solving, 0, nan_at_half)
                .with_initialization_fn(cycling(vec![5.0, 0.5, 0.25]))
                .with_constraint_handling(ConstraintHandling::FeasibilityRules)
                .build()
                .expect("build");
            let best = &ga.run().expect("run").best_chromosome;
            assert_eq!(best.fitness(), 5.0 * 0.25 * 0.25, "{problem_solving:?}");
        }
    }

    /// Violation of 2.0 at genes 1.0 and more for larger genes, so everyone is infeasible.
    pub(super) fn never_feasible(dna: &[Gene]) -> f64 {
        1.0 + dna[0].value.abs()
    }

    /// The fitness the rules give an infeasible individual when nobody is feasible.
    pub(super) fn rule_fitness(dna: &[Gene], problem_solving: ProblemSolving) -> f64 {
        match problem_solving {
            ProblemSolving::Maximization => -never_feasible(dna),
            _ => never_feasible(dna),
        }
    }

    #[test]
    fn second_run_scores_an_infeasible_best_by_the_rules() {
        for problem_solving in BOTH {
            let mut ga = builder(problem_solving, 3, |dna| 100.0 + sphere(dna))
                .with_constraint_fns(vec![never_feasible])
                .with_penalty_strategy(PenaltyStrategy::Static { coefficient: 3.0 })
                .with_constraint_handling(ConstraintHandling::FeasibilityRules)
                .build()
                .expect("build");
            for generations in [3, 0, 2] {
                ga = ga.with_max_generations(generations);
                let best = &ga.run().expect("run").best_chromosome;
                assert_eq!(
                    best.fitness(),
                    rule_fitness(best.dna(), problem_solving),
                    "{problem_solving:?}, run of {generations} generations"
                );
            }
        }
    }

    #[test]
    fn extension_scores_new_individuals_once() {
        for method in [Extension::MassGenesis, Extension::MassDegeneration] {
            for problem_solving in BOTH {
                let mut ga = builder(problem_solving, 6, sphere)
                    .with_penalty_strategy(PenaltyStrategy::Static { coefficient: 2.5 })
                    .with_extension_method(method)
                    .with_extension_diversity_threshold(1e9)
                    .build()
                    .expect("build");

                let failure: Mutex<Option<String>> = Mutex::new(None);
                let checked = AtomicUsize::new(0);
                let callback = |generation: &usize,
                                population: &Population<Chrom>,
                                _stats: &GenerationStats,
                                _cause: &TerminationCause| {
                    for c in &population.chromosomes {
                        checked.fetch_add(1, Ordering::SeqCst);
                        let want = expected_static(c.dna(), 2.5, problem_solving);
                        if c.fitness() != want {
                            failure.lock().unwrap().get_or_insert(format!(
                                "generation {generation}: fitness {}, expected {want}",
                                c.fitness()
                            ));
                        }
                    }
                    ControlFlow::Continue(())
                };
                ga.run_with_callback(Some(callback), 1).expect("run");

                assert_eq!(
                    *failure.lock().unwrap(),
                    None,
                    "{method:?}/{problem_solving:?}: an individual was not scored exactly once"
                );
                assert!(checked.load(Ordering::SeqCst) > 0);
            }
        }
    }

    /// Niching shares the fitness and an extension strategy then reorders the
    /// population: everyone must be back on the real price before that.
    #[test]
    fn extension_after_niching_keeps_exact_prices() {
        for method in [Extension::MassGenesis, Extension::MassDegeneration] {
            for problem_solving in BOTH {
                let mut ga = builder(problem_solving, 6, sphere)
                    .with_penalty_strategy(PenaltyStrategy::Static { coefficient: 2.5 })
                    .with_niching_enabled(true)
                    .with_niching_sigma_share(100.0)
                    .with_extension_method(method)
                    .with_extension_diversity_threshold(1e9)
                    .build()
                    .expect("build");

                let mispriced = AtomicUsize::new(0);
                let callback = |_: &usize,
                                population: &Population<Chrom>,
                                _: &GenerationStats,
                                _: &TerminationCause| {
                    let wrong =
                        |c: &&Chrom| c.fitness() != expected_static(c.dna(), 2.5, problem_solving);
                    let count = population.chromosomes.iter().filter(wrong).count();
                    mispriced.fetch_add(count, Ordering::SeqCst);
                    ControlFlow::Continue(())
                };
                ga.run_with_callback(Some(callback), 1).expect("run");
                let mispriced = mispriced.load(Ordering::SeqCst);
                assert_eq!(mispriced, 0, "{method:?}/{problem_solving:?}");
            }
        }
    }

    /// `count` individuals with equal genes, evaluated by hand.
    pub(super) fn equal_genes(count: usize, value: f64, fitness: f64) -> Vec<Chrom> {
        let genes = (0..5).map(|i| Gene::new(i, vec![(-10.0, 10.0)], value));
        let mut c = Chrom::new();
        c.set_dna(Cow::Owned(genes.collect()));
        c.set_fitness(fitness);
        vec![c; count]
    }

    /// The first feasible individual is a new best, although its fitness is a worse
    /// number than the violation the infeasible best was scored by.
    #[test]
    fn rules_first_feasible_best_is_progress() {
        for (problem_solving, sign) in [
            (ProblemSolving::Minimization, 1.0),
            (ProblemSolving::Maximization, -1.0),
        ] {
            let mut ga = builder(problem_solving, 20, sphere)
                .with_fitness_fn(move |dna: &[Gene]| sign * (100.0 + sphere(dna)))
                .with_repair_operator(|c: &mut Chrom| {
                    c.dna_mut().iter_mut().for_each(|g| g.value = 0.5);
                    Ok(())
                })
                .with_constraint_handling(ConstraintHandling::FeasibilityRules)
                .with_stagnation_limit(3)
                .build()
                .expect("build");
            // Everyone starts infeasible, and the repair makes every offspring feasible.
            ga.population = Population::new(equal_genes(30, 1.1, sign * 106.05));
            ga.run().expect("run");
            assert_eq!(ga.termination_cause, TerminationCause::StagnationReached);
            // One generation of progress and three without.
            assert_eq!(ga.stats().len(), 4, "{problem_solving:?}");
        }
    }

    #[test]
    fn rules_hold_after_extension() {
        for method in [Extension::MassGenesis, Extension::MassDegeneration] {
            for (problem_solving, fitness) in [
                (ProblemSolving::Maximization, sphere as fn(&[Gene]) -> f64),
                (ProblemSolving::Minimization, neg_sphere),
            ] {
                check_with(
                    problem_solving,
                    fitness,
                    cycling(vec![0.5, 5.0, 5.0, 5.0]),
                    |ga| {
                        ga.with_extension_method(method)
                            .with_extension_diversity_threshold(1e9)
                    },
                );
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Resumed and reused populations enter the run with exactly one penalty
// (Phase 91, plan 01)
// ---------------------------------------------------------------------------

#[cfg(feature = "serde")]
mod resume {
    use super::feasibility_rules::{
        cycling, feasible_vs_infeasible, neg_sphere, never_feasible, rule_fitness, unmeasurable,
    };
    use super::penalty_direction::{base, builder, excess, sphere, Chrom, Gene, BOTH};
    use super::*;
    use genetic_algorithms::checkpoint::{load_checkpoint, save_checkpoint, Checkpoint};
    use genetic_algorithms::constraints::ConstraintHandling;
    use genetic_algorithms::fitness::BatchFitnessEvaluator;
    use genetic_algorithms::population::Population;
    use genetic_algorithms::traits::{ChromosomeT, NichingConfig};
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;

    const STATIC_2: PenaltyStrategy = PenaltyStrategy::Static { coefficient: 2.0 };

    pub(super) fn save(name: &str, ga: &Ga<Chrom>, generation: usize) -> PathBuf {
        let path =
            std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("phase91_{name}.json"));
        let checkpoint = Checkpoint {
            population: ga.population.clone(),
            configuration: ga.configuration.clone(),
            generation,
            stats: ga.stats().to_vec(),
        };
        save_checkpoint(&checkpoint, &path).expect("save the checkpoint");
        path
    }

    /// Raw fitness (`sphere`) moved by exactly one penalty of `strategy` at `generation`.
    fn priced(
        dna: &[Gene],
        strategy: &PenaltyStrategy,
        generation: usize,
        problem_solving: ProblemSolving,
    ) -> f64 {
        let (raw, violation) = (sphere(dna), excess(dna));
        if violation <= 0.0 {
            return raw;
        }
        let amount = match strategy {
            PenaltyStrategy::Static { coefficient } => coefficient * violation,
            PenaltyStrategy::Dynamic { c, alpha, beta } => {
                (c * generation as f64).powf(*alpha) * violation.powf(*beta)
            }
            other => panic!("not priced by this helper: {other:?}"),
        };
        match problem_solving {
            ProblemSolving::Maximization => raw - amount,
            _ => raw + amount,
        }
    }

    /// Every individual and the stored best carry one penalty; some are infeasible.
    fn assert_one_penalty(
        population: &Population<Chrom>,
        strategy: &PenaltyStrategy,
        generation: usize,
        problem_solving: ProblemSolving,
    ) {
        let mut infeasible = 0;
        for c in population
            .chromosomes
            .iter()
            .chain(std::iter::once(&population.best_chromosome))
        {
            infeasible += usize::from(excess(c.dna()) > 0.0);
            assert_eq!(
                c.fitness(),
                priced(c.dna(), strategy, generation, problem_solving),
                "{problem_solving:?}/{strategy:?}: not exactly one penalty"
            );
        }
        assert!(infeasible > 0, "the test needs infeasible individuals");
    }

    /// Resumes from `path` with 0 generations and returns the population.
    fn resume_with(
        path: &Path,
        problem_solving: ProblemSolving,
        strategy: PenaltyStrategy,
        configure: impl FnOnce(Ga<Chrom>) -> Ga<Chrom>,
    ) -> Population<Chrom> {
        let mut ga = configure(
            builder(problem_solving, 0, sphere)
                .with_penalty_strategy(strategy)
                .with_checkpoint(path),
        )
        .build()
        .expect("build");
        ga.run().expect("resume").clone()
    }

    fn unconstrained(problem_solving: ProblemSolving, generations: usize) -> Ga<Chrom> {
        let mut ga = base(problem_solving, generations)
            .with_fitness_fn(sphere)
            .build()
            .expect("build");
        ga.run().expect("run");
        ga
    }

    #[test]
    fn resume_does_not_penalise_twice() {
        for problem_solving in BOTH {
            let mut first = builder(problem_solving, 3, sphere)
                .with_penalty_strategy(STATIC_2)
                .build()
                .expect("build");
            first.run().expect("run");
            let path = save(&format!("twice_{problem_solving:?}"), &first, 3);

            let strategy = PenaltyStrategy::Static { coefficient: 7.0 };
            let population = resume_with(&path, problem_solving, strategy.clone(), |ga| ga);
            assert_one_penalty(&population, &strategy, 1, problem_solving);
        }
    }

    #[test]
    fn resume_prices_an_unconstrained_checkpoint() {
        let strategies = [
            PenaltyStrategy::Static { coefficient: 4.0 },
            PenaltyStrategy::Dynamic {
                c: 1.0,
                alpha: 1.0,
                beta: 1.0,
            },
        ];
        for problem_solving in BOTH {
            let first = unconstrained(problem_solving, 3);
            let path = save(&format!("raw_{problem_solving:?}"), &first, 3);
            for strategy in &strategies {
                let population = resume_with(&path, problem_solving, strategy.clone(), |ga| ga);
                // Dynamic prices generation 1 of the resuming run, not generation 0.
                assert_one_penalty(&population, strategy, 1, problem_solving);
            }
        }
    }

    #[test]
    fn resume_ranks_an_unconstrained_checkpoint_by_the_rules() {
        for (problem_solving, fitness) in [
            (ProblemSolving::Maximization, sphere as fn(&[Gene]) -> f64),
            (ProblemSolving::Minimization, neg_sphere),
        ] {
            // Both kinds in the file; the raw best is infeasible.
            let mut first = base(problem_solving, 0)
                .with_initialization_fn(cycling(vec![0.5, 5.0, 5.0, 5.0]))
                .with_fitness_fn(fitness)
                .build()
                .expect("build");
            first.run().expect("run");
            assert!(excess(first.population.best_chromosome.dna()) > 0.0);
            let path = save(&format!("rules_{problem_solving:?}"), &first, 0);

            let mut ga = builder(problem_solving, 0, fitness)
                .with_constraint_handling(ConstraintHandling::FeasibilityRules)
                .with_checkpoint(path)
                .build()
                .expect("build");
            let population = ga.run().expect("resume");

            let (worst_feasible, best_infeasible) =
                feasible_vs_infeasible(problem_solving, &population.chromosomes)
                    .expect("both kinds expected");
            let ordered = match problem_solving {
                ProblemSolving::Maximization => worst_feasible > best_infeasible,
                _ => worst_feasible < best_infeasible,
            };
            assert!(
                ordered,
                "{problem_solving:?}: {worst_feasible} vs {best_infeasible}"
            );
            assert_eq!(
                excess(population.best_chromosome.dna()),
                0.0,
                "{problem_solving:?}: the best is infeasible"
            );
        }
    }

    struct SphereBatch;

    impl BatchFitnessEvaluator<Chrom> for SphereBatch {
        fn evaluate_batch(&self, chromosomes: &[Chrom]) -> Vec<f64> {
            chromosomes.iter().map(|c| sphere(c.dna())).collect()
        }
    }

    #[test]
    fn resume_modes() {
        let strategy = PenaltyStrategy::Static { coefficient: 3.0 };
        for problem_solving in BOTH {
            let mut first = builder(problem_solving, 3, sphere)
                .with_penalty_strategy(STATIC_2)
                .build()
                .expect("build");
            first.run().expect("run");
            let path = save(&format!("modes_{problem_solving:?}"), &first, 3);

            // The fitness cache.
            let population = resume_with(&path, problem_solving, strategy.clone(), |ga| {
                ga.with_fitness_cache_size(100)
            });
            assert_one_penalty(&population, &strategy, 1, problem_solving);

            // A batch evaluator, with and without the cache.
            for cache in [None, Some(100)] {
                let mut ga = base(problem_solving, 0)
                    .with_batch_evaluator(Arc::new(SphereBatch))
                    .with_constraint_fns(vec![excess])
                    .with_penalty_strategy(strategy.clone())
                    .with_checkpoint(path.clone());
                if let Some(size) = cache {
                    ga = ga.with_fitness_cache_size(size);
                }
                let mut ga = ga.build().expect("build");
                let population = ga.run().expect("resume");
                assert_one_penalty(population, &strategy, 1, problem_solving);
            }

            // A checkpoint saved by a run with niching on holds shared fitness.
            let mut niched = builder(problem_solving, 3, sphere)
                .with_penalty_strategy(STATIC_2)
                .with_niching_enabled(true)
                .with_niching_sigma_share(100.0)
                .build()
                .expect("build");
            niched.run().expect("run");
            let path = save(&format!("niched_{problem_solving:?}"), &niched, 3);
            let population = resume_with(&path, problem_solving, strategy.clone(), |ga| ga);
            assert_one_penalty(&population, &strategy, 1, problem_solving);
        }
    }

    static CALLS: AtomicUsize = AtomicUsize::new(0);

    fn counting(dna: &[Gene]) -> f64 {
        CALLS.fetch_add(1, Ordering::SeqCst);
        sphere(dna)
    }

    #[test]
    fn resume_costs_one_evaluation_per_individual_plus_the_best() {
        let mut first = builder(ProblemSolving::Minimization, 3, sphere)
            .with_penalty_strategy(STATIC_2)
            .build()
            .expect("build");
        first.run().expect("run");
        let size = first.population.chromosomes.len();
        let path = save("count", &first, 3);

        CALLS.store(0, Ordering::SeqCst);
        let mut ga = builder(ProblemSolving::Minimization, 0, counting)
            .with_penalty_strategy(STATIC_2)
            .with_checkpoint(path.clone())
            .build()
            .expect("build");
        ga.run().expect("resume");
        assert_eq!(CALLS.load(Ordering::SeqCst), size + 1);

        // Without constraint functions the resume evaluates nothing.
        CALLS.store(0, Ordering::SeqCst);
        let mut ga = base(ProblemSolving::Minimization, 0)
            .with_fitness_fn(counting)
            .with_checkpoint(path)
            .build()
            .expect("build");
        ga.run().expect("resume");
        assert_eq!(CALLS.load(Ordering::SeqCst), 0);
    }

    /// A chromosome with five equal genes and the given fitness.
    fn chromosome(value: f64, fitness: f64) -> Chrom {
        let mut c = Chrom::new();
        let genes = (0..5)
            .map(|i| Gene::new(i, vec![(-10.0, 10.0)], value))
            .collect::<Vec<_>>();
        c.set_dna(Cow::Owned(genes));
        c.set_fitness(fitness);
        c
    }

    #[test]
    fn resume_keeps_an_absent_best() {
        let mut first = unconstrained(ProblemSolving::Maximization, 0);
        // 5 individuals at genes 0.5 (feasible) and 5 at 1.5 (infeasible); a stored
        // best at genes 1.0 that is none of them and beats all of them once penalised.
        first.population.chromosomes = (0..10)
            .map(|i| {
                let value = if i < 5 { 0.5 } else { 1.5 };
                let genes = [value; 5];
                chromosome(value, genes.iter().map(|v| v * v).sum())
            })
            .collect();
        first.population.best_chromosome = chromosome(1.0, 5.0);
        let path = save("absent", &first, 0);

        let strategy = PenaltyStrategy::Static { coefficient: 10.0 };
        let population = resume_with(
            &path,
            ProblemSolving::Maximization,
            strategy.clone(),
            |ga| ga,
        );
        assert_one_penalty(&population, &strategy, 1, ProblemSolving::Maximization);
        assert_eq!(population.best_chromosome.dna()[0].value, 1.0);
        assert_eq!(population.best_chromosome.fitness(), 5.0);
    }

    #[test]
    fn resume_scores_an_infeasible_best_by_the_rules() {
        for problem_solving in BOTH {
            let rules = |generations| {
                builder(problem_solving, generations, sphere)
                    .with_constraint_fns(vec![never_feasible])
                    .with_constraint_handling(ConstraintHandling::FeasibilityRules)
            };
            let mut first = rules(3).build().expect("build");
            first.run().expect("run");
            let path = save(&format!("rules_best_{problem_solving:?}"), &first, 3);
            let mut ga = rules(0).with_checkpoint(path).build().expect("build");
            let best = &ga.run().expect("resume").best_chromosome;
            assert_eq!(best.fitness(), rule_fitness(best.dna(), problem_solving));
        }
    }

    #[test]
    fn unmeasurable_violation_checkpoint_loads_again() {
        for problem_solving in BOTH {
            for bad in [9.5, -9.5] {
                let mut ga = builder(problem_solving, 0, sphere)
                    .with_initialization_fn(cycling(vec![bad, 0.5]))
                    .with_constraint_fns(vec![unmeasurable])
                    .with_constraint_handling(ConstraintHandling::FeasibilityRules)
                    .build()
                    .expect("build");
                ga.run().expect("run");
                let path = save(&format!("unmeasurable_{problem_solving:?}"), &ga, 0);
                let loaded = load_checkpoint::<Chrom>(&path).expect("load the checkpoint");
                assert_eq!(
                    loaded.population.chromosomes.len(),
                    ga.population.chromosomes.len()
                );
            }
        }
    }

    #[test]
    fn second_run_does_not_penalise_twice() {
        let strategy = PenaltyStrategy::Static { coefficient: 2.5 };
        for problem_solving in BOTH {
            for first_generations in [3, 0] {
                let mut ga = builder(problem_solving, first_generations, sphere)
                    .with_penalty_strategy(strategy.clone())
                    .build()
                    .expect("build");
                ga.run().expect("first run");
                ga = ga.with_max_generations(0);
                ga.run().expect("second run");
                assert_one_penalty(&ga.population, &strategy, 1, problem_solving);
            }
        }
    }

    #[test]
    fn replaced_population_is_penalised() {
        let strategy = PenaltyStrategy::Static { coefficient: 2.5 };
        for problem_solving in BOTH {
            let mut ga = builder(problem_solving, 3, sphere)
                .with_penalty_strategy(strategy.clone())
                .build()
                .expect("build");
            ga.run().expect("first run");
            ga = ga.with_max_generations(0);

            // A new population with raw fitness.
            let mut raw = ga.population.chromosomes.clone();
            for c in &mut raw {
                c.set_fitness(sphere(c.dna()));
            }
            ga.population = Population::new(raw);
            ga.run().expect("run on the new population");
            assert_one_penalty(&ga.population, &strategy, 0, problem_solving);

            // A clone of the population of an unconstrained run.
            ga.population = unconstrained(problem_solving, 3).population.clone();
            ga.run().expect("run on the cloned population");
            assert_one_penalty(&ga.population, &strategy, 1, problem_solving);
        }
    }
}

// ---------------------------------------------------------------------------
// Adaptive penalty during the run (Phase 91, plan 02, #297)
// ---------------------------------------------------------------------------

mod adaptive_penalty {
    use super::feasibility_rules::equal_genes;
    use super::penalty_direction::{builder, excess, sphere, Chrom, Gene, BOTH};
    use super::*;
    use genetic_algorithms::ga::TerminationCause;
    use genetic_algorithms::population::Population;
    use genetic_algorithms::stats::GenerationStats;
    use genetic_algorithms::traits::{ChromosomeT, ElitismConfig, NichingConfig};
    use std::ops::ControlFlow;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Mutex;

    /// A violation of at least 1.0 for every DNA, so every individual is infeasible.
    pub(super) fn always_violated(dna: &[Gene]) -> f64 {
        1.0 + dna.iter().map(|g| g.value.abs()).sum::<f64>() * 0.01
    }

    /// A constant objective that never reaches the stop target.
    fn five(_dna: &[Gene]) -> f64 {
        5.0
    }

    /// A violation that never changes.
    fn one(_dna: &[Gene]) -> f64 {
        1.0
    }

    pub(super) fn adaptive(initial: f64, window: usize) -> PenaltyStrategy {
        PenaltyStrategy::Adaptive {
            initial_coefficient: initial,
            window_size: window,
        }
    }

    /// The coefficient a fitness is priced on, given the raw fitness and the violation.
    fn implied_by(raw: f64, violation: f64, fitness: f64, problem_solving: ProblemSolving) -> f64 {
        match problem_solving {
            ProblemSolving::Maximization => (raw - fitness) / violation,
            _ => (fitness - raw) / violation,
        }
    }

    /// The coefficient a chromosome is priced on, for the `sphere` objective and `always_violated`.
    pub(super) fn implied(c: &Chrom, problem_solving: ProblemSolving) -> f64 {
        implied_by(
            sphere(c.dna()),
            always_violated(c.dna()),
            c.fitness(),
            problem_solving,
        )
    }

    fn close(got: f64, want: f64) -> bool {
        (got - want).abs() <= want.abs() * 1e-9
    }

    /// Checks the stored best and, unless `best_only`, the whole population
    /// against `want`; the first mismatch is returned as text.
    pub(super) fn off_coefficient(
        population: &Population<Chrom>,
        want: f64,
        problem_solving: ProblemSolving,
        best_only: bool,
    ) -> Option<String> {
        let everyone: &[Chrom] = if best_only {
            &[]
        } else {
            &population.chromosomes
        };
        everyone
            .iter()
            .chain(std::iter::once(&population.best_chromosome))
            .find_map(|c| {
                let got = implied(c, problem_solving);
                (!close(got, want)).then(|| format!("priced on {got}, expected {want}"))
            })
    }

    /// `initial` raised once per completed window of `window` generations.
    pub(super) fn raised(initial: f64, window: usize, generation: usize) -> f64 {
        initial * 1.1_f64.powi((generation / window) as i32)
    }

    /// Runs `ga` with a callback after every generation. `want` maps the
    /// callback's generation index to the coefficient everyone is priced on.
    /// Returns the number of callbacks.
    pub(super) fn run_checked(
        ga: &mut Ga<Chrom>,
        generations: usize,
        problem_solving: ProblemSolving,
        best_only: bool,
        want: impl Fn(usize) -> f64,
    ) -> usize {
        let failure: Mutex<Option<String>> = Mutex::new(None);
        let seen = AtomicUsize::new(0);
        let callback = |index: &usize,
                        population: &Population<Chrom>,
                        _stats: &GenerationStats,
                        _cause: &TerminationCause| {
            // The call after the last generation repeats it with the generation limit as index.
            if *index == generations {
                return ControlFlow::Continue(());
            }
            seen.fetch_add(1, Ordering::SeqCst);
            if let Some(problem) =
                off_coefficient(population, want(*index), problem_solving, best_only)
            {
                failure
                    .lock()
                    .unwrap()
                    .get_or_insert(format!("generation {index}: {problem}"));
            }
            ControlFlow::Continue(())
        };
        ga.run_with_callback(Some(callback), 1).expect("run");
        assert_eq!(*failure.lock().unwrap(), None, "{problem_solving:?}");
        seen.load(Ordering::SeqCst)
    }

    fn always_infeasible(problem_solving: ProblemSolving, generations: usize) -> Ga<Chrom> {
        builder(problem_solving, generations, sphere).with_constraint_fns(vec![always_violated])
    }

    #[test]
    fn adaptive_infeasible_best_raises_the_coefficient() {
        for problem_solving in BOTH {
            let mut ga = always_infeasible(problem_solving, 7)
                .with_penalty_strategy(adaptive(4.0, 3))
                .build()
                .expect("build");
            // The engine counts windows in generations, which start at 1.
            let seen = run_checked(&mut ga, 7, problem_solving, false, |index| {
                raised(4.0, 3, index + 1)
            });
            assert!(seen >= 7, "{problem_solving:?}: {seen} callbacks");
            assert!(close(raised(4.0, 3, 7), 4.84));
        }
    }

    #[test]
    fn adaptive_feasible_best_lowers_the_coefficient() {
        for problem_solving in BOTH {
            // Half of the initial population is feasible; one couple per generation
            // keeps the infeasible individuals around for a while.
            let mut ga = builder(problem_solving, 8, five)
                .with_initialization_fn(super::feasibility_rules::cycling(vec![0.5, 5.0]))
                .with_number_of_couples(1)
                .with_penalty_strategy(adaptive(4.0, 1))
                .build()
                .expect("build");

            let failure: Mutex<Option<String>> = Mutex::new(None);
            let checked = AtomicUsize::new(0);
            let callback = |index: &usize,
                            population: &Population<Chrom>,
                            _stats: &GenerationStats,
                            _cause: &TerminationCause| {
                if *index == 8 {
                    return ControlFlow::Continue(());
                }
                let want = 4.0 / 1.1_f64.powi(*index as i32 + 1);
                for c in &population.chromosomes {
                    let violation = excess(c.dna());
                    if violation <= 0.0 {
                        continue;
                    }
                    checked.fetch_add(1, Ordering::SeqCst);
                    let got = implied_by(5.0, violation, c.fitness(), problem_solving);
                    if !close(got, want) {
                        failure.lock().unwrap().get_or_insert(format!(
                            "generation {index}: priced on {got}, expected {want}"
                        ));
                    }
                }
                ControlFlow::Continue(())
            };
            ga.run_with_callback(Some(callback), 1).expect("run");

            assert_eq!(*failure.lock().unwrap(), None, "{problem_solving:?}");
            assert!(
                checked.load(Ordering::SeqCst) > 0,
                "{problem_solving:?}: no infeasible individual after a change"
            );
        }
    }

    #[test]
    fn adaptive_reprices_elites_and_best() {
        for problem_solving in BOTH {
            let mut ga = always_infeasible(problem_solving, 6)
                .with_elitism(2)
                .with_penalty_strategy(adaptive(4.0, 2))
                .build()
                .expect("build");
            let seen = run_checked(&mut ga, 6, problem_solving, false, |index| {
                raised(4.0, 2, index + 1)
            });
            assert!(seen >= 6);
        }
    }

    static COUNTED: AtomicUsize = AtomicUsize::new(0);

    fn counting(dna: &[Gene]) -> f64 {
        COUNTED.fetch_add(1, Ordering::SeqCst);
        sphere(dna)
    }

    #[test]
    fn adaptive_repricing_makes_no_fitness_call() {
        // No crossover, so no offspring: the only evaluations are the initial ones.
        let mut ga = builder(ProblemSolving::Minimization, 6, counting)
            .with_constraint_fns(vec![always_violated])
            .with_crossover_probability_max(0.0)
            .with_penalty_strategy(adaptive(4.0, 1))
            .build()
            .expect("build");
        COUNTED.store(0, Ordering::SeqCst);
        let seen = run_checked(&mut ga, 6, ProblemSolving::Minimization, false, |index| {
            raised(4.0, 1, index + 1)
        });
        assert!(seen >= 6);
        assert_eq!(
            COUNTED.load(Ordering::SeqCst),
            30,
            "one call per individual"
        );
    }

    #[test]
    fn adaptive_repricing_is_not_progress() {
        for problem_solving in BOTH {
            let mut ga = builder(problem_solving, 50, five)
                .with_constraint_fns(vec![one])
                .with_penalty_strategy(adaptive(4.0, 1))
                .with_stagnation_limit(4)
                .build()
                .expect("build");
            ga.run().expect("run");
            assert_eq!(
                ga.termination_cause,
                TerminationCause::StagnationReached,
                "{problem_solving:?}"
            );
            assert_eq!(ga.stats().len(), 4, "{problem_solving:?}");
        }
    }

    /// A falling coefficient makes an infeasible stored best look better every
    /// generation while the population, all feasible, stays the same.
    #[test]
    fn adaptive_lowering_is_not_progress() {
        // Genes below 0.5 violate the constraint.
        fn low(dna: &[Gene]) -> f64 {
            f64::from(dna[0].value < 0.5)
        }
        for (problem_solving, sign) in [
            (ProblemSolving::Minimization, 1.0),
            (ProblemSolving::Maximization, -1.0),
        ] {
            let mut ga = builder(problem_solving, 20, sphere)
                .with_fitness_fn(move |dna: &[Gene]| sign * (1.0 + sphere(dna)))
                .with_constraint_fns(vec![low])
                .with_crossover_probability_max(0.0)
                .with_penalty_strategy(adaptive(1.0, 1))
                .with_stagnation_limit(3)
                .build()
                .expect("build");
            ga.population = Population::new(equal_genes(30, 0.9, 0.0));
            ga.population
                .decide_best_chromosome(&equal_genes(1, 0.1, 0.0)[0], problem_solving);
            ga.run().expect("run");
            assert_eq!(ga.population.best_chromosome.dna()[0].value, 0.1);
            assert_eq!(ga.stats().len(), 3, "{problem_solving:?}");
        }
    }

    /// A run that stops in the middle of a window leaves nothing for the next run.
    #[test]
    fn adaptive_window_starts_anew_in_a_second_run() {
        for problem_solving in BOTH {
            let mut ga = always_infeasible(problem_solving, 1)
                .with_penalty_strategy(adaptive(4.0, 2))
                .build()
                .expect("build");
            ga.run().expect("first run");
            ga = ga.with_max_generations(3);
            let seen = run_checked(&mut ga, 3, problem_solving, false, |index| {
                raised(4.0, 2, index + 1)
            });
            assert!(seen >= 3);
        }
    }

    /// The stored best is priced by a chain of re-pricings and a new offspring in
    /// one step. The two differ in the last bits, and that is not progress either.
    #[test]
    fn adaptive_rounding_is_not_progress() {
        fn third(_dna: &[Gene]) -> f64 {
            1.0 / 3.0
        }
        fn seven_tenths(_dna: &[Gene]) -> f64 {
            0.7
        }
        for problem_solving in BOTH {
            for (window, limit, starts) in [(5, 20, 100), (1, 300, 10)] {
                for start in 1..=starts {
                    let initial = 0.37 * start as f64;
                    let mut ga = builder(problem_solving, 2 * limit, third)
                        .with_constraint_fns(vec![seven_tenths])
                        .with_penalty_strategy(adaptive(initial, window))
                        .with_stagnation_limit(limit)
                        .build()
                        .expect("build");
                    ga.run().expect("run");
                    assert_eq!(
                        ga.stats().len(),
                        limit,
                        "{problem_solving:?}, initial {initial}, window {window}"
                    );
                }
            }
        }
    }

    #[test]
    fn adaptive_with_niching_stays_exact() {
        for problem_solving in BOTH {
            let mut ga = always_infeasible(problem_solving, 6)
                .with_niching_enabled(true)
                .with_niching_sigma_share(5.0)
                .with_niching_alpha(1.0)
                .with_penalty_strategy(adaptive(4.0, 2))
                .build()
                .expect("build");
            let seen = run_checked(&mut ga, 6, problem_solving, true, |index| {
                raised(4.0, 2, index + 1)
            });
            assert!(seen >= 6);
        }
    }

    #[test]
    fn adaptive_second_run_is_exact() {
        for problem_solving in BOTH {
            let mut ga = always_infeasible(problem_solving, 3)
                .with_niching_enabled(true)
                .with_niching_sigma_share(5.0)
                .with_niching_alpha(1.0)
                .with_penalty_strategy(adaptive(4.0, 1))
                .build()
                .expect("build");
            ga.run().expect("first run");

            // The first run raised the coefficient three times; the second continues from there.
            ga = ga.with_max_generations(4);
            let seen = run_checked(&mut ga, 4, problem_solving, true, |index| {
                4.0 * 1.1_f64.powi(3 + index as i32 + 1)
            });
            assert!(
                seen >= 4,
                "{problem_solving:?}: {seen} callbacks, {:?}",
                ga.termination_cause
            );
        }
    }

    #[cfg(feature = "serde")]
    #[test]
    fn adaptive_resume_follows_the_windows() {
        for problem_solving in BOTH {
            let mut first = always_infeasible(problem_solving, 5)
                .with_penalty_strategy(adaptive(4.0, 1))
                .build()
                .expect("build");
            first.run().expect("first run");
            let path = super::resume::save(&format!("adaptive_{problem_solving:?}"), &first, 5);
            // The saved prices are on about 6.44.
            assert!(close(
                implied(&first.population.chromosomes[0], problem_solving),
                4.0 * 1.1_f64.powi(5)
            ));

            // The resumed run starts again at 4.0 with a new window of 2.
            let mut ga = always_infeasible(problem_solving, 4)
                .with_penalty_strategy(adaptive(4.0, 2))
                .with_checkpoint(path)
                .build()
                .expect("build");
            // The callback receives the absolute generation index, 5 on entry.
            let seen = run_checked(&mut ga, 4, problem_solving, false, |index| {
                raised(4.0, 2, index - 5 + 1)
            });
            assert!(seen >= 4);
        }
    }

    /// A checkpoint restarts the coefficient and the window also on an engine that
    /// already moved them; a plain second run keeps the coefficient.
    #[cfg(feature = "serde")]
    #[test]
    fn adaptive_resume_restarts_on_a_used_engine() {
        for problem_solving in BOTH {
            let mut ga = always_infeasible(problem_solving, 5)
                .with_penalty_strategy(adaptive(4.0, 2))
                .build()
                .expect("build");
            // Two raises and one generation into the third window.
            ga.run().expect("first run");
            let path = super::resume::save(&format!("used_{problem_solving:?}"), &ga, 5);

            ga = ga.with_max_generations(0);
            ga.run().expect("second run");
            assert_eq!(
                off_coefficient(&ga.population, raised(4.0, 2, 5), problem_solving, false),
                None,
                "a second run keeps the coefficient"
            );

            ga = ga.with_max_generations(3).with_checkpoint(path);
            let seen = run_checked(&mut ga, 3, problem_solving, false, |index| {
                raised(4.0, 2, index - 5 + 1)
            });
            assert!(seen >= 3);
        }
    }
}

// ---------------------------------------------------------------------------
// Baldwinian local search with constraint penalties (Phase 91, D-12)
// ---------------------------------------------------------------------------

mod baldwinian {
    use super::adaptive_penalty::{adaptive, always_violated, raised};
    use super::feasibility_rules::cycling;
    use super::penalty_direction::{builder, excess, sphere, Chrom, Gene, BOTH};
    use super::*;
    use genetic_algorithms::configuration::LocalSearchConfiguration;
    use genetic_algorithms::constraints::ConstraintHandling;
    use genetic_algorithms::ga::TerminationCause;
    use genetic_algorithms::operations::local_search::LocalSearchMode;
    use genetic_algorithms::operations::LocalSearchContext;
    use genetic_algorithms::population::Population;
    use genetic_algorithms::stats::GenerationStats;
    use genetic_algorithms::traits::{ChromosomeLocalSearch, ChromosomeT, LocalSearchConfig};
    use std::ops::ControlFlow;
    use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex};

    /// Applies a function to every gene value and stores the matching fitness.
    struct MapGenes(fn(f64) -> f64);

    impl ChromosomeLocalSearch<Chrom> for MapGenes {
        fn improve(
            &self,
            individual: &mut Chrom,
            fitness_fn: &(dyn Fn(&[Gene]) -> f64 + Sync),
            _ctx: &mut LocalSearchContext<'_>,
        ) -> Result<usize, GaError> {
            for gene in individual.dna_mut() {
                gene.value = (self.0)(gene.value);
            }
            individual.set_fitness(fitness_fn(individual.dna()));
            Ok(1)
        }
    }

    fn mapped(dna: &[Gene], map: fn(f64) -> f64) -> Vec<Gene> {
        let mut dna = dna.to_vec();
        for gene in &mut dna {
            gene.value = map(gene.value);
        }
        dna
    }

    fn clamp(value: f64) -> f64 {
        value.clamp(-1.0, 1.0)
    }

    fn ten_plus(dna: &[Gene]) -> f64 {
        10.0 + sphere(dna)
    }

    fn minus_ten_plus(dna: &[Gene]) -> f64 {
        -ten_plus(dna)
    }

    type Objective = fn(&[Gene]) -> f64;

    /// The direction with an objective that the operators of these tests improve.
    fn cases() -> [(ProblemSolving, Objective); 2] {
        [
            (ProblemSolving::Minimization, ten_plus),
            (ProblemSolving::Maximization, minus_ten_plus),
        ]
    }

    fn with_baldwinian(ga: Ga<Chrom>, map: fn(f64) -> f64) -> Ga<Chrom> {
        ga.with_local_search_configuration(LocalSearchConfiguration {
            mode: LocalSearchMode::Baldwinian,
            ..Default::default()
        })
        .with_local_search_operator(Arc::new(MapGenes(map)))
    }

    /// The stored best, with the age the population gave to the member it was copied from.
    ///
    /// The stored best is a copy and its age stopped when the copy was made. Still the best
    /// of the initial population, it was copied before generation 0 aged anybody: it has age
    /// 0, like an offspring, although it was never refined (#313). The member it was copied
    /// from has the same DNA and the same fitness, and has aged with the others.
    fn aged_with_population(population: &Population<Chrom>) -> Chrom {
        let mut best = population.best_chromosome.clone();
        let twin = population.chromosomes.iter().find(|c| {
            c.dna() == best.dna()
                && (c.fitness() - best.fitness()).abs() <= best.fitness().abs() * 1e-9
        });
        if let Some(twin) = twin {
            best.set_age(twin.age());
        }
        best
    }

    /// Runs `ga` and checks everyone, the stored best included, after every generation with
    /// `check(generation index, chromosome)`, which returns the expected fitness.
    fn run_checked(ga: Ga<Chrom>, check: impl Fn(usize, &Chrom) -> Option<f64>) -> Ga<Chrom> {
        let mut ga = ga.build().expect("build");
        let failure: Mutex<Option<String>> = Mutex::new(None);
        let checked = AtomicUsize::new(0);
        let callback = |index: &usize,
                        population: &Population<Chrom>,
                        _stats: &GenerationStats,
                        cause: &TerminationCause| {
            if *cause != TerminationCause::NotTerminated {
                return ControlFlow::Continue(());
            }
            let best = aged_with_population(population);
            let everyone = population.chromosomes.iter();
            for c in everyone.chain(std::iter::once(&best)) {
                let Some(want) = check(*index, c) else {
                    continue;
                };
                checked.fetch_add(1, Ordering::SeqCst);
                if (c.fitness() - want).abs() > want.abs() * 1e-9 {
                    failure.lock().unwrap().get_or_insert(format!(
                        "generation {index}: fitness {}, expected {want}",
                        c.fitness()
                    ));
                }
            }
            ControlFlow::Continue(())
        };
        ga.run_with_callback(Some(callback), 1).expect("run");
        assert_eq!(*failure.lock().unwrap(), None);
        assert!(checked.load(Ordering::SeqCst) > 0, "nothing was checked");
        ga
    }

    /// Everybody ages by 1 in every generation, and the offspring are born at age 0.
    fn is_initial(index: usize, c: &RangeChromosome<f64>) -> bool {
        c.age() > index
    }

    fn sign(problem_solving: ProblemSolving) -> f64 {
        match problem_solving {
            ProblemSolving::Maximization => -1.0,
            _ => 1.0,
        }
    }

    /// The fitness an individual has under `adaptive(4.0, 2)` and `always_violated`: the
    /// refined objective (the initial population was never refined) plus the penalty of
    /// the individual's own DNA, on the current coefficient.
    fn adaptive_fitness(
        problem_solving: ProblemSolving,
        fitness: Objective,
        map: fn(f64) -> f64,
    ) -> impl Fn(usize, &Chrom) -> Option<f64> {
        move |index, c| {
            let raw = if is_initial(index, c) {
                fitness(c.dna())
            } else {
                fitness(&mapped(c.dna(), map))
            };
            let penalty = raised(4.0, 2, index + 1) * always_violated(c.dna());
            Some(raw + sign(problem_solving) * penalty)
        }
    }

    /// The refined objective carries the penalty of the individual's own DNA, on
    /// the current coefficient, in every generation and through every window.
    #[test]
    fn adaptive_prices_the_refined_objective_on_the_own_violation() {
        for (problem_solving, fitness) in cases() {
            for map in [clamp as fn(f64) -> f64, |v| v * 0.5] {
                let ga = builder(problem_solving, 9, fitness)
                    .with_constraint_fns(vec![always_violated])
                    .with_penalty_strategy(adaptive(4.0, 2));
                run_checked(
                    with_baldwinian(ga, map),
                    adaptive_fitness(problem_solving, fitness, map),
                );
            }
        }
    }

    /// The stored best is a copy and its age stopped when the copy was made. While nothing
    /// beats the best of the initial population, that copy is the one made before generation
    /// 0 aged anybody: it has age 0, like an offspring, but it was never refined (#313).
    ///
    /// Without crossover nothing is ever born, so in every run the stored best is still the
    /// best of the initial population, which the reported failure reached only now and then.
    #[test]
    fn adaptive_prices_the_stored_best_of_the_initial_population_as_initial() {
        for (problem_solving, fitness) in cases() {
            let halve: fn(f64) -> f64 = |v| v * 0.5;
            let ga = builder(problem_solving, 3, fitness)
                .with_constraint_fns(vec![always_violated])
                .with_penalty_strategy(adaptive(4.0, 2))
                .with_crossover_probability_max(0.0);
            let ga = run_checked(
                with_baldwinian(ga, halve),
                adaptive_fitness(problem_solving, fitness, halve),
            );
            // Three generations have passed and everybody is from the initial population.
            assert!(ga.population.chromosomes.iter().all(|c| c.age() == 3));
        }
    }

    /// The reported case of the review: nobody can score below 10.
    #[test]
    fn adaptive_never_goes_past_the_attainable_objective() {
        for (problem_solving, fitness) in cases() {
            for _ in 0..5 {
                let ga =
                    builder(problem_solving, 60, fitness).with_penalty_strategy(adaptive(5.0, 2));
                let sign = sign(problem_solving);
                let ga = run_checked(with_baldwinian(ga, clamp), |_, c| {
                    Some(sign * (sign * c.fitness()).max(10.0))
                });
                let best = &ga.population.best_chromosome;
                assert!(sign * best.fitness() >= 10.0 - 1e-9);
            }
        }
    }

    #[test]
    fn adaptive_learning_makes_no_extra_fitness_call() {
        let calls = Arc::new(AtomicU64::new(0));
        let counter = calls.clone();
        let ga = builder(ProblemSolving::Minimization, 5, sphere)
            .with_fitness_fn(move |dna: &[Gene]| {
                counter.fetch_add(1, Ordering::SeqCst);
                ten_plus(dna)
            })
            .with_penalty_strategy(adaptive(4.0, 1));
        let mut ga = with_baldwinian(ga, clamp).build().expect("build");
        ga.run().expect("run");
        let applied: u64 = ga
            .stats()
            .iter()
            .map(|s| s.local_search.as_ref().expect("stats").applied)
            .sum();
        // Per offspring: its own evaluation, the operator's, and in debug builds the
        // engine's check for a stale fitness.
        let per_offspring = if cfg!(debug_assertions) { 3 } else { 2 };
        assert!(applied > 0);
        assert_eq!(calls.load(Ordering::SeqCst), 30 + applied * per_offspring);
    }

    /// Outside the active Adaptive penalty the individual stores what the operator
    /// found: the penalised fitness of the refined DNA.
    #[test]
    fn other_strategies_store_the_operator_fitness() {
        for (problem_solving, fitness) in cases() {
            let dynamic = PenaltyStrategy::Dynamic {
                c: 0.0,
                alpha: 1.0,
                beta: 1.0,
            };
            for (strategy, coefficient) in [
                (PenaltyStrategy::Static { coefficient: 2.5 }, 2.5),
                (dynamic, 0.0),
            ] {
                let ga = builder(problem_solving, 5, fitness)
                    .with_constraint_fns(vec![always_violated])
                    .with_penalty_strategy(strategy);
                run_checked(with_baldwinian(ga, clamp), |index, c| {
                    (!is_initial(index, c)).then(|| {
                        let refined = mapped(c.dna(), clamp);
                        fitness(&refined)
                            + sign(problem_solving) * coefficient * always_violated(&refined)
                    })
                });
            }
        }
    }

    /// With the feasibility rules on the coefficient never moves, so nothing is
    /// re-priced and a feasible individual keeps the operator's fitness.
    #[test]
    fn adaptive_under_the_rules_stores_the_operator_fitness() {
        // Going out to 1.5 costs a violation of 2.5 and gains more than that.
        fn far_out(dna: &[Gene]) -> f64 {
            100.0 - 10.0 * sphere(dna)
        }
        fn minus_far_out(dna: &[Gene]) -> f64 {
            -far_out(dna)
        }
        for (problem_solving, fitness) in BOTH
            .into_iter()
            .zip([far_out as fn(&[Gene]) -> f64, minus_far_out])
        {
            let ga = builder(problem_solving, 5, fitness)
                .with_initialization_fn(cycling(vec![0.5, 0.6, 0.7]))
                .with_mutation_method(Mutation::Swap)
                .with_penalty_strategy(adaptive(1.0, 1))
                .with_constraint_handling(ConstraintHandling::FeasibilityRules);
            run_checked(with_baldwinian(ga, |_| 1.5), |index, c| {
                (!is_initial(index, c) && excess(c.dna()) <= 0.0)
                    .then(|| fitness(&mapped(c.dna(), |_| 1.5)) + sign(problem_solving) * 2.5)
            });
        }
    }
}
