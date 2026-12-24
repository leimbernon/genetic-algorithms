//! Every multi-objective engine gives the same run for a problem and for its mirror image,
//! where the objectives change sign and `Minimize` becomes `Maximize`.

use genetic_algorithms::chromosomes::ChromosomeLength;
use genetic_algorithms::configuration::GaConfiguration;
use genetic_algorithms::error::GaError;
use genetic_algorithms::genotypes::Range as Gene;
use genetic_algorithms::ibea::{configuration::IbeaConfiguration, IbeaGa};
use genetic_algorithms::initializers::range_random_initialization;
use genetic_algorithms::moead::{configuration::MoeaDConfiguration, MoeaDGa};
use genetic_algorithms::multi_objective::pareto::ParetoFront;
use genetic_algorithms::nsga2::configuration::{Nsga2Configuration, ObjectiveDirection};
use genetic_algorithms::nsga2::Nsga2Ga;
use genetic_algorithms::nsga3::{configuration::Nsga3Configuration, Nsga3Ga};
use genetic_algorithms::operations::mutation::ValueMutable;
use genetic_algorithms::operations::Mutation;
use genetic_algorithms::sms_emoa::{configuration::SmsEmoaConfiguration, SmsEmoaGa};
use genetic_algorithms::spea2::{configuration::Spea2Configuration, Spea2Ga};
use genetic_algorithms::traits::{
    ChromosomeT, ConfigurationT, LinearChromosome, MutationConfig, OperatorCompat,
    RealValuedMutation, VectorFitness,
};
use std::borrow::Cow;

/// Two objectives over `x` in `[-50, 50]`: `x²` and `(x - 10)²`, times `SIGN`. The Pareto set is
/// `x` in `[0, 10]`.
#[derive(Debug, Clone, Default)]
struct Schaffer<const SIGN: i8> {
    dna: Vec<Gene<f64>>,
    fitness: f64,
    objectives: Vec<f64>,
}

impl<const SIGN: i8> ChromosomeT for Schaffer<SIGN> {
    type Gene = Gene<f64>;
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
        let sign = f64::from(SIGN);
        let x = self.dna.first().map_or(0.0, |g| g.value);
        self.objectives = vec![sign * x * x, sign * (x - 10.0) * (x - 10.0)];
    }
}

impl<const SIGN: i8> LinearChromosome for Schaffer<SIGN> {
    fn dna(&self) -> &[Self::Gene] {
        &self.dna
    }
    fn dna_mut(&mut self) -> &mut [Self::Gene] {
        &mut self.dna
    }
    fn set_dna<'a>(&mut self, dna: Cow<'a, [Self::Gene]>) -> &mut Self {
        self.dna = dna.into_owned();
        self
    }
    fn set_fitness_fn<F>(&mut self, _: F) -> &mut Self
    where
        F: Fn(&[Self::Gene]) -> f64 + Send + Sync + 'static,
    {
        self
    }
}

impl<const SIGN: i8> VectorFitness for Schaffer<SIGN> {
    fn fitness_values(&self) -> &[f64] {
        &self.objectives
    }
    fn set_fitness_values(&mut self, values: Vec<f64>) {
        self.objectives = values;
    }
}

impl<const SIGN: i8> ValueMutable for Schaffer<SIGN> {
    fn creep_mutate(&mut self, step: f64) {
        use rand::Rng;
        let gene = &mut self.dna[0];
        gene.value += genetic_algorithms::rng::make_rng().random_range(-step..step);
    }
}
impl<const SIGN: i8> OperatorCompat for Schaffer<SIGN> {}
impl<const SIGN: i8> RealValuedMutation for Schaffer<SIGN> {}

const POPULATION: usize = 20;

fn front<const SIGN: i8>(engine: &str) -> Result<Vec<f64>, GaError> {
    let directions = if SIGN > 0 {
        vec![ObjectiveDirection::Minimize; 2]
    } else {
        vec![ObjectiveDirection::Maximize; 2]
    };
    let ga = GaConfiguration::default()
        .with_chromosome_length(ChromosomeLength::Fixed(1))
        .with_mutation_method(Mutation::Creep(
            genetic_algorithms::operations::CreepParams { step: Some(20.0) },
        ))
        .with_mutation_probability_max(1.0)
        .with_rng_seed(5);
    let init = |n: usize, _: Option<&[Gene<f64>]>| {
        range_random_initialization(n, Some(&[Gene::new(0, vec![(-50.0, 50.0)], 0.0)]))
    };
    macro_rules! run {
        ($engine:ident, $config:expr) => {
            $engine::<Schaffer<SIGN>>::new(
                $config
                    .with_num_objectives(2)
                    .with_population_size(POPULATION)
                    .with_objective_directions(directions),
                ga,
            )
            .with_initialization_fn(init)
            .build()?
            .run()?
        };
    }
    let front: ParetoFront<Schaffer<SIGN>> = match engine {
        "NSGA-II" => run!(Nsga2Ga, Nsga2Configuration::new().with_max_generations(40)),
        "NSGA-III" => run!(
            Nsga3Ga,
            Nsga3Configuration::new()
                .with_max_generations(40)
                .with_reference_points_auto(19)
        ),
        "MOEA/D" => run!(
            MoeaDGa,
            MoeaDConfiguration::new()
                .with_max_generations(40)
                .with_neighborhood_size(5)
                .with_weight_vectors_auto(19)
        ),
        "SPEA2" => run!(
            Spea2Ga,
            Spea2Configuration::new()
                .with_max_generations(40)
                .with_archive_size(POPULATION)
        ),
        "SMS-EMOA" => run!(
            SmsEmoaGa,
            SmsEmoaConfiguration::new().with_max_generations(800)
        ),
        "IBEA" => run!(IbeaGa, IbeaConfiguration::new().with_max_generations(40)),
        other => unreachable!("{other}"),
    };
    let mut x: Vec<f64> = front
        .individuals
        .iter()
        .map(|i| i.chromosome.dna[0].value)
        .collect();
    x.sort_by(f64::total_cmp);
    Ok(x)
}

#[test]
fn a_mirrored_problem_gives_the_same_front() {
    let mut failures = Vec::new();
    for engine in ["NSGA-II", "NSGA-III", "MOEA/D", "SPEA2", "SMS-EMOA", "IBEA"] {
        let minimized = front::<1>(engine);
        let maximized = front::<-1>(engine);
        match (&minimized, &maximized) {
            (Ok(a), Ok(b)) if a == b && a.iter().all(|x| (-0.5..=10.5).contains(x)) => {}
            _ => failures.push(format!(
                "{engine}: {minimized:.2?}\n   mirror {maximized:.2?}"
            )),
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
