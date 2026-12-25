//! `ProblemSolving::FixedFitness`: the best fitness is the one closest to the target, from
//! either side, in every part of a run.

use genetic_algorithms::chromosomes::{ChromosomeLength, Range as RangeChromosome};
use genetic_algorithms::configuration::{
    GaConfiguration, LimitConfiguration, LocalSearchConfiguration, ProblemSolving,
};
use genetic_algorithms::ga::Ga;
use genetic_algorithms::genotypes::Range as RangeGene;
use genetic_algorithms::hill_climb::{HillClimbConfiguration, HillClimbEngine};
use genetic_algorithms::island::{configuration::IslandConfiguration, IslandGa};
use genetic_algorithms::observer::GaObserver;
use genetic_algorithms::operations::{
    Crossover, Extension, LocalSearchContext, Mutation, Survivor,
};
use genetic_algorithms::permutate::{PermutateConfiguration, PermutateEngine};
use genetic_algorithms::population::Population;
use genetic_algorithms::traits::{
    ChromosomeT, ConfigurationT, CrossoverConfig, ExtensionConfig, LinearChromosome,
    LocalSearchConfig, MutationConfig, SelectionConfig, StoppingConfig,
};
use std::borrow::Cow;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

const TARGET: f64 = 10.0;

fn first_gene(dna: &[RangeGene<f64>]) -> f64 {
    dna[0].value
}

fn individual(value: f64) -> RangeChromosome<f64> {
    let mut c = RangeChromosome::new();
    c.set_dna(Cow::Owned(vec![RangeGene::new(
        0,
        vec![(0.0, 100.0)],
        value,
    )]));
    c.set_fitness_fn(first_gene);
    c.set_fitness(value);
    c
}

/// Hands out 0, 100, 13, 6, 8.5 and 40 in turn: 8.5 is the closest to the target, and
/// neither the lowest nor the highest.
fn init() -> impl Fn(usize, Option<&[RangeGene<f64>]>) -> Vec<RangeGene<f64>> + Send + Sync {
    let next = Arc::new(AtomicUsize::new(0));
    move |_, _| {
        let values = [0.0, 100.0, 13.0, 6.0, 8.5, 40.0];
        let i = next.fetch_add(1, Ordering::Relaxed);
        vec![RangeGene::new(
            0,
            vec![(0.0, 100.0)],
            values[i % values.len()],
        )]
    }
}

fn ga() -> Ga<RangeChromosome<f64>> {
    Ga::new()
        .with_population_size(6)
        .with_chromosome_length(ChromosomeLength::Fixed(1))
        .with_problem_solving(ProblemSolving::FixedFitness)
        .with_fitness_target(TARGET)
        // Nothing changes a value, so the best stays the best of the initial population.
        .with_crossover_method(Crossover::Clone)
        .with_mutation_method(Mutation::Swap)
        .with_max_generations(5)
        .with_rng_seed(1)
        .with_initialization_fn(init())
        .with_fitness_fn(first_gene)
}

#[test]
fn ga_reports_the_closest_as_best() {
    let mut ga = ga().build().expect("valid configuration");
    ga.run().expect("run should succeed");

    assert_eq!(ga.population.best_chromosome.fitness(), 8.5);
    assert!(ga.population.chromosomes.iter().any(|c| c.fitness() == 8.5));
    for stats in ga.stats() {
        assert_eq!(stats.best_fitness, 8.5);
        assert!((stats.worst_fitness - TARGET).abs() >= 1.5);
    }
}

#[test]
fn ga_extension_protects_the_closest() {
    for extension in [Extension::MassGenesis, Extension::MassExtinction] {
        let mut ga = ga()
            .with_extension_method(extension)
            .with_extension_diversity_threshold(1e9)
            .with_extension_elite_count(1)
            .build()
            .expect("valid configuration");
        ga.run().expect("run should succeed");
        assert!(ga.population.chromosomes.iter().any(|c| c.fitness() == 8.5));
    }
}

#[test]
fn local_search_moves_towards_the_target() {
    let mut ga = ga()
        .with_max_generations(30)
        .with_local_search_configuration(LocalSearchConfiguration::default())
        .build()
        .expect("valid configuration");
    ga.run().expect("run should succeed");
    let best = ga.population.best_chromosome.fitness();
    assert!((best - TARGET).abs() < 1.5, "got {best}");
}

#[test]
fn local_search_context_measures_the_distance_to_its_target() {
    let mut rng = genetic_algorithms::rng::make_rng();
    let ctx = LocalSearchContext::new(&mut rng, 0, None, ProblemSolving::FixedFitness)
        .with_fitness_target(TARGET);
    assert!(ctx.is_better(9.0, 5.0));
    assert!(ctx.is_better(9.0, 12.0));
    assert!(!ctx.is_better(5.0, 9.0));
    assert!(!ctx.is_better(8.0, 12.0), "equally far");
    assert!(!ctx.is_better(f64::NAN, 12.0));
}

#[test]
fn islands_return_and_migrate_the_closest() {
    let config = GaConfiguration::new()
        .with_population_size(6)
        .with_number_of_couples(3)
        .with_chromosome_length(ChromosomeLength::Fixed(1))
        .with_problem_solving(ProblemSolving::FixedFitness)
        .with_fitness_target(TARGET)
        .with_crossover_method(Crossover::Clone)
        .with_mutation_method(Mutation::Swap)
        .with_max_generations(4)
        .with_rng_seed(1);
    // Island 0 starts with 0, 100, 13, 6, 8.5 and 40, island 1 with zeros only.
    let starts = init();
    let calls = AtomicUsize::new(0);
    let mut islands = IslandGa::<RangeChromosome<f64>>::new(
        IslandConfiguration::new()
            .with_num_islands(2)
            .with_migration_interval(1)
            .with_migration_count(1),
        config,
    )
    .with_initialization_fn(move |n: usize, a: Option<&[RangeGene<f64>]>| {
        if calls.fetch_add(1, Ordering::Relaxed) < 6 {
            starts(n, a)
        } else {
            vec![RangeGene::new(0, vec![(0.0, 100.0)], 0.0)]
        }
    })
    .with_fitness_fn(first_gene)
    .build()
    .expect("valid configuration");
    let best = islands.run().expect("run should succeed");
    assert_eq!(best.fitness(), 8.5);
    for island in &islands.islands {
        assert!(island.chromosomes.iter().any(|c| c.fitness() == 8.5));
    }
}

#[test]
fn parsimony_pushes_long_chromosomes_away_from_the_target() {
    // Both are 2 below the target; the longer one must lose, and nobody keeps the penalty.
    let short = individual(8.0);
    let mut long = individual(8.0);
    long.set_dna(Cow::Owned(vec![long.dna()[0].clone(); 5]));
    long.set_fitness(8.0);
    let mut chromosomes = vec![long, short];
    genetic_algorithms::operations::survivor::apply_parsimony_pressure(
        Survivor::Fitness,
        &mut chromosomes,
        1,
        LimitConfiguration {
            problem_solving: ProblemSolving::FixedFitness,
            fitness_target: Some(TARGET),
            ..LimitConfiguration::default()
        },
        0.25,
    )
    .expect("selection should succeed");
    assert_eq!(chromosomes[0].dna().len(), 1);
    assert_eq!(chromosomes[0].fitness(), 8.0);
}

/// Without a target there is no distance: the lowest value wins, as everywhere else.
#[test]
fn a_population_without_target_prefers_the_lowest() {
    let mut population = Population::new(vec![individual(3.0), individual(1.0), individual(2.0)]);
    population.fitness_calculation(1, ProblemSolving::FixedFitness);
    assert_eq!(population.best_chromosome.fitness(), 1.0);
    population.decide_best_chromosome(&individual(0.5), ProblemSolving::FixedFitness);
    assert_eq!(population.best_chromosome.fitness(), 0.5);
    population.decide_best_chromosome(&individual(4.0), ProblemSolving::FixedFitness);
    assert_eq!(population.best_chromosome.fitness(), 0.5);
}

/// Reaching the target ends the search, although nothing is strictly better than the target.
#[test]
fn hill_climbing_and_permutate_stop_at_the_target() {
    let calls = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&calls);
    let mut climber = HillClimbEngine::new(
        HillClimbConfiguration::default()
            .with_problem_solving(ProblemSolving::FixedFitness)
            .with_fitness_target(TARGET),
        individual(8.0),
        move |c: &RangeChromosome<f64>| {
            counter.fetch_add(1, Ordering::Relaxed);
            vec![individual(c.fitness() + 1.0)]
        },
    );
    climber.run().expect("run should succeed");
    assert_eq!(climber.best().map(|c| c.fitness()), Some(TARGET));
    assert_eq!(calls.load(Ordering::Relaxed), 2, "8 -> 9 -> 10 and stop");

    let evaluated = Arc::new(Evaluated::default());
    let mut search = PermutateEngine::new(
        PermutateConfiguration::default()
            .with_problem_solving(ProblemSolving::FixedFitness)
            .with_fitness_target(TARGET),
        [3.0, 10.0, 20.0, 30.0].map(individual).into(),
    )
    .with_observer(evaluated.clone());
    search.run().expect("run should succeed");
    assert_eq!(search.best().map(|c| c.fitness()), Some(TARGET));
    assert_eq!(evaluated.0.load(Ordering::Relaxed), 2);
}

/// Counts the generations: `PermutateEngine` has one per candidate.
#[derive(Default)]
struct Evaluated(AtomicUsize);

impl GaObserver<RangeChromosome<f64>> for Evaluated {
    fn on_generation_start(&self, _: usize) {
        self.0.fetch_add(1, Ordering::Relaxed);
    }
}
