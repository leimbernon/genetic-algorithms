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

    pub(super) fn builder(
        problem_solving: ProblemSolving,
        generations: usize,
        fitness: fn(&[Gene]) -> f64,
    ) -> Ga<Chrom> {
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
    use super::penalty_direction::{builder, excess, sphere, Chrom, Gene};
    use super::*;
    use genetic_algorithms::constraints::ConstraintHandling;
    use genetic_algorithms::ga::TerminationCause;
    use genetic_algorithms::population::Population;
    use genetic_algorithms::stats::GenerationStats;
    use genetic_algorithms::traits::ChromosomeT;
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
        let mut ga = builder(problem_solving, 10, fitness)
            .with_initialization_fn(cycling(vec![0.5, 5.0, 5.0, 5.0]))
            .with_constraint_handling(ConstraintHandling::FeasibilityRules)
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
}
