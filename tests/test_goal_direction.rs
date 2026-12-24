//! Parent selection, survivors, niching and the adaptive probabilities work in the direction
//! of `ProblemSolving`, and the ages tell offspring from parents.

use genetic_algorithms::chromosomes::Range as RangeChromosome;
use genetic_algorithms::configuration::{GaConfiguration, ProblemSolving};
use genetic_algorithms::ga::Ga;
use genetic_algorithms::genotypes::Range as Gene;
use genetic_algorithms::initializers::range_random_initialization;
use genetic_algorithms::island::configuration::IslandConfiguration;
use genetic_algorithms::island::IslandGa;
use genetic_algorithms::operations::{Crossover, GaussianParams, Mutation, Selection, Survivor};
use genetic_algorithms::traits::{
    ChromosomeT, ConfigurationT, CrossoverConfig, LinearChromosome, MutationConfig, NichingConfig,
    SelectionConfig, StoppingConfig,
};
use genetic_algorithms::ChromosomeLength;

const SURVIVORS: [Survivor; 3] = [
    Survivor::Age,
    Survivor::MuCommaLambda,
    Survivor::DeterministicCrowding,
];

fn sphere(dna: &[Gene<f64>]) -> f64 {
    dna.iter().map(|g| g.value * g.value).sum()
}

fn builder(problem_solving: ProblemSolving, survivor: Survivor) -> Ga<RangeChromosome<f64>> {
    let sign = if problem_solving == ProblemSolving::Maximization {
        -1.0
    } else {
        1.0
    };
    let alleles = vec![Gene::new(0, vec![(-5.0, 5.0)], 0.0)];
    Ga::new()
        .with_chromosome_length(ChromosomeLength::Fixed(4))
        .with_population_size(40)
        .with_initialization_fn(move |n, _| range_random_initialization(n, Some(&alleles)))
        .with_fitness_fn(move |dna: &[Gene<f64>]| sign * sphere(dna))
        .with_selection_method(Selection::Tournament)
        .with_crossover_method(Crossover::Uniform)
        .with_mutation_method(Mutation::Gaussian(GaussianParams { sigma: Some(0.2) }))
        .with_mutation_probability_max(0.3)
        .with_survivor_method(survivor)
        .with_problem_solving(problem_solving)
        .with_rng_seed(11)
}

fn mean(chromosomes: &[RangeChromosome<f64>]) -> f64 {
    chromosomes.iter().map(|c| sphere(c.dna())).sum::<f64>() / chromosomes.len() as f64
}

/// The average of the sphere over the population after `generations`.
fn mean_after(ga: Ga<RangeChromosome<f64>>, generations: usize) -> f64 {
    let mut ga = ga.with_max_generations(generations).build().expect("build");
    mean(&ga.run().expect("run").chromosomes)
}

/// With `Age` and `MuCommaLambda` the survivors do not look at the fitness of the parents, so
/// the population only improves if the selection picks the right parents.
#[test]
fn ga_improves_in_both_directions_with_every_age_based_survivor() {
    for problem_solving in [ProblemSolving::Minimization, ProblemSolving::Maximization] {
        for survivor in SURVIVORS {
            let first = mean_after(builder(problem_solving, survivor), 1);
            let last = mean_after(builder(problem_solving, survivor), 60);
            assert!(
                last < first / 4.0,
                "{problem_solving:?} {survivor:?}: {first} -> {last}"
            );
        }
    }
}

/// The number of couples is not configured, so it is half the population.
#[test]
fn islands_improve_with_every_age_based_survivor() {
    for survivor in SURVIVORS {
        let run = |generations: usize| {
            let alleles = vec![Gene::new(0, vec![(-5.0, 5.0)], 0.0)];
            let config = IslandConfiguration::new()
                .with_num_islands(2)
                .with_migration_interval(10);
            let limits = GaConfiguration::new()
                .with_chromosome_length(ChromosomeLength::Fixed(4))
                .with_population_size(40)
                .with_max_generations(generations)
                .with_selection_method(Selection::Tournament)
                .with_crossover_method(Crossover::Uniform)
                .with_mutation_method(Mutation::Gaussian(GaussianParams { sigma: Some(0.2) }))
                .with_mutation_probability_max(0.3)
                .with_survivor_method(survivor)
                .with_problem_solving(ProblemSolving::Minimization)
                .with_rng_seed(11);
            let mut islands = IslandGa::<RangeChromosome<f64>>::new(config, limits)
                .with_initialization_fn(move |n: usize, _: Option<&[Gene<f64>]>| {
                    range_random_initialization(n, Some(&alleles))
                })
                .with_fitness_fn(sphere)
                .build()
                .expect("build");
            islands.run().expect("run");
            mean(&islands.islands[0].chromosomes)
        };
        let (first, last) = (run(1), run(60));
        assert!(last < first / 4.0, "{survivor:?}: {first} -> {last}");
    }
}

/// Few couples cross, so the offspring never fill the population.
#[test]
fn mu_comma_lambda_keeps_the_population_size() {
    let mut ga = builder(ProblemSolving::Minimization, Survivor::MuCommaLambda)
        .with_crossover_probability_max(0.3)
        .with_max_generations(80)
        .build()
        .expect("build");
    let population = ga.run().expect("run");
    assert_eq!(population.chromosomes.len(), 40);
    assert!(population.chromosomes.iter().any(|c| c.age() == 0));
    assert!(population.chromosomes.iter().any(|c| c.age() > 0));
}

/// Two equal optima, at -3 and 3: the population stays on both, in both directions.
#[test]
fn niching_keeps_both_optima_in_both_directions() {
    for problem_solving in [ProblemSolving::Minimization, ProblemSolving::Maximization] {
        let near = |x: f64| (-(x.abs() - 3.0).powi(2)).exp();
        // How many of the population of 40 are around the less crowded optimum, for 10 seeds.
        let run = |niching: bool| {
            (1..=10)
                .map(|seed| {
                    let mut ga = builder(problem_solving, Survivor::Fitness)
                        .with_chromosome_length(ChromosomeLength::Fixed(1))
                        .with_fitness_fn(move |dna: &[Gene<f64>]| {
                            let height = near(dna[0].value);
                            if problem_solving == ProblemSolving::Maximization {
                                height
                            } else {
                                2.0 - height
                            }
                        })
                        .with_niching_enabled(niching)
                        .with_niching_sigma_share(2.0)
                        .with_niching_alpha(1.0)
                        .with_rng_seed(seed)
                        .with_max_generations(100)
                        .build()
                        .expect("build");
                    let population = &ga.run().expect("run").chromosomes;
                    let right = population.iter().filter(|c| c.dna()[0].value > 0.0);
                    let right = right.count();
                    right.min(population.len() - right)
                })
                .collect::<Vec<_>>()
        };
        let (without, with) = (run(false), run(true));
        assert!(
            with.iter().all(|&n| n >= 5),
            "{problem_solving:?}: {with:?}, without niching {without:?}"
        );
        assert!(without.contains(&0), "{without:?}");
    }
}

/// The adaptive probabilities see the same scores in both directions, and so does every other
/// step, so a mirrored problem gives the mirrored run.
#[test]
fn a_mirrored_problem_gives_the_same_run() {
    for selection in [Selection::Tournament, Selection::Rank, Selection::Boltzmann] {
        let run = |problem_solving| {
            let mut ga = builder(problem_solving, Survivor::DeterministicCrowding)
                .with_selection_method(selection)
                .with_adaptive_ga(true)
                .with_crossover_probability_max(0.9)
                .with_crossover_probability_min(0.4)
                .with_mutation_probability_max(0.5)
                .with_mutation_probability_min(0.1)
                .with_max_generations(25)
                .build()
                .expect("build");
            let population = ga.run().expect("run");
            population
                .chromosomes
                .iter()
                .flat_map(|c| c.dna().iter().map(|g| g.value.to_bits()))
                .collect::<Vec<_>>()
        };
        assert_eq!(
            run(ProblemSolving::Minimization),
            run(ProblemSolving::Maximization),
            "{selection:?}"
        );
    }
}
