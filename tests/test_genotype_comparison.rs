//! Solutions with the same gene ids and different values are different solutions.

use genetic_algorithms::chromosomes::{Binary, Range as RangeChromosome};
use genetic_algorithms::configuration::{LimitConfiguration, ProblemSolving};
use genetic_algorithms::ga::Ga;
use genetic_algorithms::genotypes::{Binary as Bit, Range as Gene};
use genetic_algorithms::hall_of_fame::{DistanceMetric, HallOfFame, HallOfFameConfig};
use genetic_algorithms::initializers::binary_random_initialization;
use genetic_algorithms::operations::extension::mass_deduplication::mass_deduplication;
use genetic_algorithms::operations::{survivor, Mutation, Survivor};
use genetic_algorithms::traits::{
    ChromosomeT, ConfigurationT, LinearChromosome, MutationConfig, StoppingConfig,
};
use genetic_algorithms::ChromosomeLength;
use std::borrow::Cow;

fn range(values: &[f64], fitness: f64, age: usize) -> RangeChromosome<f64> {
    let genes = values.iter().map(|&v| Gene::new(0, vec![(0.0, 9.0)], v));
    let mut c = RangeChromosome::new();
    c.set_dna(Cow::Owned(genes.collect()));
    c.set_fitness(fitness);
    c.set_age(age);
    c
}

fn bits(values: [bool; 3], fitness: f64) -> Binary {
    let genes = values.into_iter().enumerate();
    let mut c = Binary::new();
    c.set_dna(Cow::Owned(
        genes
            .map(|(i, value)| Bit {
                id: i as i32,
                value,
            })
            .collect(),
    ));
    c.set_fitness(fitness);
    c
}

#[test]
fn mass_deduplication_removes_only_real_duplicates() {
    let mut chromosomes = vec![
        range(&[1.0, 2.0], 3.0, 0),
        range(&[1.0, 2.0], 5.0, 0),
        range(&[1.0, 4.0], 4.0, 0),
    ];
    mass_deduplication(&mut chromosomes, ProblemSolving::Maximization);
    let fitness: Vec<f64> = chromosomes.iter().map(|c| c.fitness()).collect();
    assert_eq!(fitness, [5.0, 4.0]);

    let mut chromosomes = vec![
        bits([true, false, true], 1.0),
        bits([true, true, true], 2.0),
        bits([true, true, true], 3.0),
    ];
    mass_deduplication(&mut chromosomes, ProblemSolving::Maximization);
    assert_eq!(chromosomes.len(), 2);
}

fn archive<U: LinearChromosome>(min_distance: f64) -> HallOfFame<U> {
    HallOfFame::new(HallOfFameConfig {
        capacity: 5,
        distance_metric: DistanceMetric::Genotypic { min_distance },
    })
}

#[test]
fn hall_of_fame_keeps_different_values() {
    let mut hall = archive(0.0);
    assert!(hall.try_insert(&range(&[1.0, 2.0], 1.0, 0), 0));
    assert!(hall.try_insert(&range(&[1.0, 3.0], 2.0, 0), 0));
    assert!(!hall.try_insert(&range(&[1.0, 3.0], 2.0, 0), 1));

    let mut hall = archive(0.5);
    assert!(hall.try_insert(&bits([true, true, true], 1.0), 0));
    assert!(
        !hall.try_insert(&bits([true, true, false], 1.0), 0),
        "1 of 3"
    );
    assert!(
        hall.try_insert(&bits([true, false, false], 1.0), 0),
        "2 of 3"
    );
}

#[test]
fn crowding_pairs_the_offspring_with_the_closest_parent() {
    let mut chromosomes = vec![
        range(&[1.0], 5.0, 1),
        range(&[8.0], 5.0, 1),
        range(&[7.5], 9.0, 0),
    ];
    let limits = LimitConfiguration {
        problem_solving: ProblemSolving::Maximization,
        ..Default::default()
    };
    survivor::factory(Survivor::DeterministicCrowding, &mut chromosomes, 2, limits)
        .expect("survivor selection");
    let values: Vec<f64> = chromosomes.iter().map(|c| c.dna()[0].value).collect();
    assert_eq!(values, [1.0, 7.5]);
}

/// The ids of a binary DNA are the positions, so every random individual looked like the seed.
#[test]
fn a_binary_population_can_start_from_a_seed() {
    let mut seed = Binary::new();
    let genes = (0..12).map(|id| Bit { id, value: true });
    seed.set_dna(Cow::Owned(genes.collect()));
    seed.set_fitness(12.0);
    let mut ga = Ga::<Binary>::new()
        .with_chromosome_length(ChromosomeLength::Fixed(12))
        .with_population_size(20)
        .with_initialization_fn(binary_random_initialization)
        .with_fitness_fn(|dna: &[Bit]| dna.iter().filter(|g| g.value).count() as f64)
        .with_seeds(vec![seed])
        .with_problem_solving(ProblemSolving::Maximization)
        .with_max_generations(1)
        .build()
        .expect("build");
    assert_eq!(ga.run().expect("run").chromosomes.len(), 20);
}

/// The archive of a run holds the best solutions of the problem, best first and at the
/// configured distance.
#[test]
fn the_hall_of_fame_of_a_run_follows_the_problem() {
    for (problem_solving, best) in [
        (ProblemSolving::Minimization, 0.0),
        (ProblemSolving::Maximization, 12.0),
        (ProblemSolving::FixedFitness, 7.0),
    ] {
        let mut ga = Ga::<Binary>::new()
            .with_chromosome_length(ChromosomeLength::Fixed(12))
            .with_population_size(60)
            .with_initialization_fn(binary_random_initialization)
            .with_fitness_fn(|dna: &[Bit]| dna.iter().filter(|g| g.value).count() as f64)
            .with_mutation_method(Mutation::BitFlip)
            .with_problem_solving(problem_solving)
            .with_hall_of_fame(HallOfFameConfig {
                capacity: 3,
                distance_metric: DistanceMetric::Fitness { min_distance: 0.5 },
            })
            .with_max_generations(60)
            .with_rng_seed(3);
        if problem_solving == ProblemSolving::FixedFitness {
            ga = ga.with_fitness_target(7.0);
        }
        let mut ga = ga.build().expect("build");
        ga.run().expect("run");
        let hall = ga.hall_of_fame().expect("configured");
        let error: Vec<f64> = hall
            .solutions()
            .iter()
            .map(|e| (e.fitness_at_addition - best).abs())
            .collect();
        assert_eq!(error[0], 0.0, "{problem_solving:?}: {error:?}");
        assert!(error.is_sorted() && error.len() == 3, "{error:?}");
        assert!(error[2] <= 3.0, "{problem_solving:?}: {error:?}");
        let mut fitness: Vec<f64> = hall.iter().map(|e| e.fitness_at_addition).collect();
        fitness.dedup();
        assert_eq!(fitness.len(), 3, "min_distance keeps equal fitness out");
    }
}
