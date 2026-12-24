//! The mutations that need engine state (`Differential`, `NonUniform`, `Insertion` and
//! `Deletion`) work in the engines, and not only through a direct call.

use genetic_algorithms::alps::{AlpsConfiguration, AlpsEngine};
use genetic_algorithms::cellular::{CellularConfiguration, CellularEngine};
use genetic_algorithms::chromosomes::{ChromosomeLength, Range as RangeChromosome};
use genetic_algorithms::configuration::{GaConfiguration, ProblemSolving};
use genetic_algorithms::error::GaError;
use genetic_algorithms::ga::Ga;
use genetic_algorithms::genotypes::Range as RangeGene;
use genetic_algorithms::ibea::{configuration::IbeaConfiguration, IbeaGa};
use genetic_algorithms::initializers::range_random_initialization;
use genetic_algorithms::island::{
    configuration::IslandConfiguration, nsga2::IslandNsga2Ga, IslandGa,
};
use genetic_algorithms::moead::{configuration::MoeaDConfiguration, MoeaDGa};
use genetic_algorithms::nsga2::{configuration::Nsga2Configuration, Nsga2Ga};
use genetic_algorithms::nsga3::{configuration::Nsga3Configuration, Nsga3Ga};
use genetic_algorithms::operations::{
    AlignmentStrategy, Crossover, DifferentialParams, Mutation, NonUniformParams,
};
use genetic_algorithms::population::Population;
use genetic_algorithms::sms_emoa::{configuration::SmsEmoaConfiguration, SmsEmoaGa};
use genetic_algorithms::spea2::{configuration::Spea2Configuration, Spea2Ga};
use genetic_algorithms::traits::{
    ChromosomeT, ConfigurationT, CrossoverConfig, LinearChromosome, MutationConfig,
    SelectionConfig, StoppingConfig, SurvivorConfig, VectorFitness,
};
use std::borrow::Cow;
use std::sync::atomic::{AtomicUsize, Ordering};

type Gene = RangeGene<f64>;

const DIFFERENTIAL: Mutation = Mutation::Differential(DifferentialParams { f: None });
const NON_UNIFORM: Mutation = Mutation::NonUniform(NonUniformParams { b: None });

/// Every initial gene is one of these, so any other value comes from the mutation: the
/// crossover (`Clone`) only copies.
const START: [f64; 3] = [1.0, 2.5, 4.75];

fn start(genes: usize, _: Option<&[Gene]>) -> Vec<Gene> {
    use rand::Rng;
    let mut rng = genetic_algorithms::rng::make_rng();
    (0..genes)
        .map(|i| RangeGene::new(i as i32, vec![(-5.0, 5.0)], START[rng.random_range(0..3)]))
        .collect()
}

fn sphere(dna: &[Gene]) -> f64 {
    dna.iter().map(|g| g.value * g.value).sum()
}

fn mutated(dna: &[Gene]) -> bool {
    assert!(dna.iter().all(|g| (-5.0..=5.0).contains(&g.value)));
    dna.iter().any(|g| !START.contains(&g.value))
}

/// Two objectives on a chromosome type of its own, as multi-objective problems have.
#[derive(Clone, Debug, Default)]
struct TwoObjectives {
    dna: Vec<Gene>,
    fitness: f64,
    values: Vec<f64>,
}

impl ChromosomeT for TwoObjectives {
    type Gene = Gene;
    fn fitness(&self) -> f64 {
        self.fitness
    }
    fn set_fitness(&mut self, fitness: f64) -> &mut Self {
        self.fitness = fitness;
        self
    }
    fn set_age(&mut self, _: usize) -> &mut Self {
        self
    }
    fn age(&self) -> usize {
        0
    }
    fn calculate_fitness(&mut self) {
        let shifted: f64 = self.dna.iter().map(|g| (g.value - 2.0).powi(2)).sum();
        self.values = vec![sphere(&self.dna), shifted];
        self.fitness = self.values.iter().sum();
    }
}

impl LinearChromosome for TwoObjectives {
    fn dna(&self) -> &[Gene] {
        &self.dna
    }
    fn dna_mut(&mut self) -> &mut [Gene] {
        &mut self.dna
    }
    fn set_dna<'a>(&mut self, dna: Cow<'a, [Gene]>) -> &mut Self {
        self.dna = dna.into_owned();
        self
    }
    fn set_fitness_fn<F>(&mut self, _: F) -> &mut Self
    where
        F: Fn(&[Gene]) -> f64 + Send + Sync + 'static,
    {
        self
    }
}

impl VectorFitness for TwoObjectives {
    fn fitness_values(&self) -> &[f64] {
        &self.values
    }
    fn set_fitness_values(&mut self, values: Vec<f64>) {
        self.values = values;
    }
}

impl genetic_algorithms::operations::mutation::ValueMutable for TwoObjectives {}
impl genetic_algorithms::traits::OperatorCompat for TwoObjectives {}
impl genetic_algorithms::traits::RealValuedMutation for TwoObjectives {}

fn config(mutation: Mutation) -> GaConfiguration {
    GaConfiguration::new()
        .with_population_size(12)
        .with_number_of_couples(6)
        .with_chromosome_length(ChromosomeLength::Fixed(4))
        .with_crossover_method(Crossover::Clone)
        .with_mutation_method(mutation)
        .with_mutation_probability_max(1.0)
        .with_max_generations(15)
        .with_rng_seed(7)
}

#[test]
fn single_objective_engines_apply_them() {
    for mutation in [DIFFERENTIAL, NON_UNIFORM] {
        let mut ga: Ga<RangeChromosome<f64>> = Ga::new()
            .with_population_size(12)
            .with_chromosome_length(ChromosomeLength::Fixed(4))
            .with_crossover_method(Crossover::Clone)
            .with_mutation_method(mutation)
            .with_mutation_probability_max(1.0)
            .with_max_generations(15)
            .with_rng_seed(7)
            .with_initialization_fn(start)
            .with_fitness_fn(sphere)
            .build()
            .expect("valid configuration");
        let population = ga.run().expect("Ga should run");
        assert!(population.chromosomes.iter().any(|c| mutated(c.dna())));

        let mut islands = IslandGa::<RangeChromosome<f64>>::new(
            IslandConfiguration::new().with_num_islands(2),
            config(mutation),
        )
        .with_initialization_fn(start)
        .with_fitness_fn(sphere)
        .build()
        .expect("valid configuration");
        islands.run().expect("IslandGa should run");
        assert!(islands
            .islands
            .iter()
            .flat_map(|island| &island.chromosomes)
            .any(|c| mutated(c.dna())));

        let init = |count: usize| -> Vec<RangeChromosome<f64>> {
            (0..count)
                .map(|_| {
                    let mut c = RangeChromosome::new();
                    c.set_dna(Cow::Owned(start(4, None)));
                    c
                })
                .collect()
        };
        // Both engines ignore an error of the mutation, so an unmutated best is the failure.
        let result = CellularEngine::new(
            CellularConfiguration::default()
                .with_grid(4, 4)
                .with_max_generations(30)
                .with_crossover(Crossover::Clone)
                .with_mutation(mutation),
            init,
            sphere,
        )
        .expect("valid configuration")
        .run();
        assert!(mutated(result.best.dna()), "Cellular, {mutation:?}");

        let result = AlpsEngine::new(
            AlpsConfiguration::default()
                .with_n_layers(2)
                .with_layer_size(10)
                .with_max_generations(30)
                .with_crossover(Crossover::Clone)
                .with_mutation(mutation),
            init,
            sphere,
        )
        .expect("valid configuration")
        .run();
        assert!(mutated(result.best.dna()), "ALPS, {mutation:?}");
    }
}

#[test]
fn multi_objective_engines_apply_them_to_custom_chromosomes() {
    for mutation in [DIFFERENTIAL, NON_UNIFORM] {
        macro_rules! check {
            ($engine:ident, $config:expr) => {{
                let front = $engine::<TwoObjectives>::new($config, config(mutation))
                    .with_initialization_fn(start)
                    .run()
                    .unwrap_or_else(|e| panic!("{}: {e:?}", stringify!($engine)));
                assert!(
                    front.individuals.iter().any(|i| mutated(&i.chromosome.dna)),
                    "{}, {mutation:?}",
                    stringify!($engine)
                );
            }};
        }
        macro_rules! settings {
            ($config:ident, $generations:expr) => {
                $config::new()
                    .with_num_objectives(2)
                    .with_population_size(12)
                    .with_max_generations($generations)
            };
        }
        check!(Nsga2Ga, settings!(Nsga2Configuration, 15));
        check!(
            Nsga3Ga,
            settings!(Nsga3Configuration, 15).with_reference_points_auto(11)
        );
        check!(
            MoeaDGa,
            settings!(MoeaDConfiguration, 15).with_weight_vectors_auto(11)
        );
        check!(
            Spea2Ga,
            settings!(Spea2Configuration, 15).with_archive_size(12)
        );
        check!(
            SmsEmoaGa,
            settings!(SmsEmoaConfiguration, 150).with_hypervolume_reference_point(vec![1e3, 1e3])
        );
        check!(IbeaGa, settings!(IbeaConfiguration, 15));

        let mut islands = IslandNsga2Ga::<TwoObjectives>::new(
            IslandConfiguration::new().with_num_islands(2),
            settings!(Nsga2Configuration, 15),
            config(mutation),
        )
        .with_initialization_fn(start);
        islands.run().expect("IslandNsga2Ga should run");
        assert!(islands
            .islands
            .iter()
            .flatten()
            .any(|i| mutated(&i.chromosome.dna)));
    }
}

/// `NonUniform` gets the real generation: its steps shrink to almost nothing by the end.
#[test]
fn non_uniform_steps_shrink_with_the_generation() {
    let evaluations = AtomicUsize::new(0);
    let generations = std::sync::Mutex::new(vec![vec![0.0; 20]]);
    let mut ga: Ga<RangeChromosome<f64>> = Ga::new()
        .with_population_size(20)
        .with_chromosome_length(ChromosomeLength::Fixed(1))
        .with_crossover_method(Crossover::Clone)
        .with_mutation_method(NON_UNIFORM)
        .with_mutation_probability_max(1.0)
        .with_max_generations(200)
        .with_problem_solving(ProblemSolving::Maximization)
        .with_rng_seed(3)
        .with_initialization_fn(|_, _| vec![RangeGene::new(0, vec![(-5.0, 5.0)], 0.0)])
        // The newest are the fittest, so the children always replace their parents.
        .with_fitness_fn(move |_: &[Gene]| evaluations.fetch_add(1, Ordering::Relaxed) as f64)
        .build()
        .expect("valid configuration");
    ga.run_with_callback(
        Some(|_: &usize, population: &Population<_>, _: &_, _: &_| {
            let values = population.chromosomes.iter();
            let values = values.map(|c: &RangeChromosome<f64>| c.dna()[0].value);
            generations.lock().unwrap().push(values.collect());
            std::ops::ControlFlow::Continue(())
        }),
        1,
    )
    .expect("Ga should run");

    // The longest way from a child to the closest individual of the previous generation.
    let step = |parents: &[f64], children: &[f64]| {
        let closest = |c: &f64| {
            let distances = parents.iter().map(|p| (p - c).abs());
            distances.fold(f64::INFINITY, f64::min)
        };
        children.iter().map(closest).fold(0.0, f64::max)
    };
    let g = generations.into_inner().unwrap();
    assert!(step(&g[0], &g[1]) > 1.0, "full steps at the start");
    assert!(step(&g[199], &g[200]) < 0.01, "tiny steps at the end");
}

fn variable_island(length: ChromosomeLength, mutation: Mutation) -> IslandGa<RangeChromosome<f64>> {
    let config = GaConfiguration::new()
        .with_population_size(12)
        .with_number_of_couples(6)
        .with_chromosome_length(length)
        .with_crossover_method(Crossover::VariableLength(AlignmentStrategy::Pad))
        .with_mutation_method(mutation)
        .with_mutation_probability_max(1.0)
        .with_length_penalty(0.01)
        .with_max_generations(20)
        // Growing pays off with Insertion, shrinking with Deletion.
        .with_problem_solving(if mutation == Mutation::Insertion {
            ProblemSolving::Maximization
        } else {
            ProblemSolving::Minimization
        })
        .with_rng_seed(11);
    IslandGa::<RangeChromosome<f64>>::new(IslandConfiguration::new().with_num_islands(2), config)
        .with_alleles(vec![RangeGene::new(0, vec![(0.0, 1.0)], 0.0)])
        .with_initialization_fn(range_random_initialization::<f64>)
        .with_fitness_fn(|dna: &[Gene]| dna.len() as f64)
}

#[test]
fn island_ga_grows_and_shrinks_chromosomes() {
    let length = ChromosomeLength::Variable { min: 3, max: 9 };
    for (mutation, expected) in [(Mutation::Insertion, 9), (Mutation::Deletion, 3)] {
        let mut islands = variable_island(length, mutation);
        let best = islands.run().expect("IslandGa should run");
        assert_eq!(best.dna().len(), expected, "{mutation:?}");
        for c in islands.islands.iter().flat_map(|i| &i.chromosomes) {
            assert!((3..=9).contains(&c.dna().len()));
            assert_eq!(c.fitness(), c.dna().len() as f64, "the penalty is undone");
        }
    }
}

#[test]
fn island_ga_rejects_bad_length_limits() {
    for (min, max) in [(0, 4), (5, 4)] {
        let mut islands =
            variable_island(ChromosomeLength::Variable { min, max }, Mutation::Insertion);
        assert!(matches!(
            islands.run(),
            Err(GaError::InvalidIslandConfiguration(_))
        ));
    }
}
