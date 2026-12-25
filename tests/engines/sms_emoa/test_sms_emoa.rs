//! SMS-EMOA engine tests.

use genetic_algorithms::configuration::GaConfiguration;
use genetic_algorithms::error::GaError;
use genetic_algorithms::genotypes::Range as RangeGenotype;
use genetic_algorithms::sms_emoa::configuration::SmsEmoaConfiguration;
use genetic_algorithms::sms_emoa::SmsEmoaGa;
use genetic_algorithms::traits::{ChromosomeT, ConfigurationT, LinearChromosome, VectorFitness};
use std::borrow::Cow;

// Custom M-objective chromosome using RangeGenotype<f64> genes.
// The first M-1 objectives are the first M-1 gene values; the last one is
// (M-1) minus their sum, so the objectives conflict. For M = 2 this is
// f1 = dna[0].value, f2 = 1.0 - dna[0].value.
#[derive(Debug, Clone, Default)]
struct ObjRangeChromosome<const M: usize> {
    dna: Vec<RangeGenotype<f64>>,
    fitness: f64,
    fitness_values: Vec<f64>,
}

impl<const M: usize> ChromosomeT for ObjRangeChromosome<M> {
    type Gene = RangeGenotype<f64>;
    fn fitness(&self) -> f64 {
        self.fitness
    }
    fn set_fitness(&mut self, v: f64) -> &mut Self {
        self.fitness = v;
        self
    }
    fn set_age(&mut self, _: usize) -> &mut Self {
        self
    }
    fn age(&self) -> usize {
        0
    }
    fn calculate_fitness(&mut self) {
        let mut values: Vec<f64> = (0..M - 1)
            .map(|i| self.dna.get(i).map(|g| g.value).unwrap_or(0.0))
            .collect();
        let last = (M - 1) as f64 - values.iter().sum::<f64>();
        values.push(last);
        self.fitness = values[0];
        self.fitness_values = values;
    }
}

impl<const M: usize> LinearChromosome for ObjRangeChromosome<M> {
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

impl<const M: usize> VectorFitness for ObjRangeChromosome<M> {
    fn fitness_values(&self) -> &[f64] {
        &self.fitness_values
    }
    fn set_fitness_values(&mut self, values: Vec<f64>) {
        self.fitness_values = values;
    }
}

impl<const M: usize> genetic_algorithms::operations::mutation::ValueMutable
    for ObjRangeChromosome<M>
{
}
impl<const M: usize> genetic_algorithms::traits::OperatorCompat for ObjRangeChromosome<M> {}
impl<const M: usize> genetic_algorithms::traits::RealValuedMutation for ObjRangeChromosome<M> {}

type TwoObjRangeChromosome = ObjRangeChromosome<2>;
type ThreeObjRangeChromosome = ObjRangeChromosome<3>;

// --- Validation tests ---

#[test]
fn test_sms_emoa_validate_no_init_fn() {
    let config = SmsEmoaConfiguration::new().with_num_objectives(2);
    let ga_config = GaConfiguration::default();
    let sms = SmsEmoaGa::<TwoObjRangeChromosome>::new(config, ga_config);
    let result = sms.validate();
    assert!(matches!(
        result,
        Err(GaError::InvalidSmsEmoaConfiguration(_))
    ));
}

#[test]
fn test_sms_emoa_validate_zero_objectives() {
    let config = SmsEmoaConfiguration::new().with_num_objectives(0);
    let ga_config = GaConfiguration::default();
    let sms = SmsEmoaGa::<TwoObjRangeChromosome>::new(config, ga_config)
        .with_initialization_fn(|_, _| vec![]);
    let result = sms.validate();
    assert!(matches!(
        result,
        Err(GaError::InvalidSmsEmoaConfiguration(_))
    ));
}

#[test]
fn test_sms_emoa_validate_one_objective() {
    let config = SmsEmoaConfiguration::new().with_num_objectives(1);
    let ga_config = GaConfiguration::default();
    let sms = SmsEmoaGa::<TwoObjRangeChromosome>::new(config, ga_config)
        .with_initialization_fn(|_, _| vec![]);
    let result = sms.validate();
    assert!(matches!(
        result,
        Err(GaError::InvalidSmsEmoaConfiguration(_))
    ));
}

#[test]
fn test_sms_emoa_validate_population_too_small() {
    let config = SmsEmoaConfiguration::new()
        .with_num_objectives(2)
        .with_population_size(1);
    let ga_config = GaConfiguration::default();
    let sms = SmsEmoaGa::<TwoObjRangeChromosome>::new(config, ga_config)
        .with_initialization_fn(|_, _| vec![]);
    let result = sms.validate();
    assert!(matches!(
        result,
        Err(GaError::InvalidSmsEmoaConfiguration(_))
    ));
}

#[test]
fn test_sms_emoa_validate_mismatched_objective_directions() {
    let config = SmsEmoaConfiguration::new()
        .with_num_objectives(3)
        .with_objective_directions(vec![
            genetic_algorithms::sms_emoa::configuration::ObjectiveDirection::Minimize,
        ]);
    let ga_config = GaConfiguration::default();
    let sms = SmsEmoaGa::<TwoObjRangeChromosome>::new(config, ga_config)
        .with_initialization_fn(|_, _| vec![]);
    assert!(matches!(
        sms.validate(),
        Err(GaError::InvalidSmsEmoaConfiguration(ref msg)) if msg.contains("objective_directions")
    ));
}

#[test]
fn test_sms_emoa_validate_passes_with_complete_config() {
    let config = SmsEmoaConfiguration::new()
        .with_num_objectives(2)
        .with_population_size(20);
    let ga_config = GaConfiguration::default();
    let sms = SmsEmoaGa::<TwoObjRangeChromosome>::new(config, ga_config)
        .with_initialization_fn(|_, _| vec![]);
    assert!(sms.validate().is_ok());
}

// --- Run integration tests ---

fn build_test_sms(pop_size: usize, max_gens: usize) -> SmsEmoaGa<TwoObjRangeChromosome> {
    let config = SmsEmoaConfiguration::new()
        .with_num_objectives(2)
        .with_population_size(pop_size)
        .with_max_generations(max_gens);
    let ga_config = GaConfiguration::default()
        .with_chromosome_length(genetic_algorithms::ChromosomeLength::Fixed(3));

    let alleles = vec![RangeGenotype::new(0, vec![(0.0_f64, 1.0_f64)], 0.0_f64)];
    let alleles_clone = alleles.clone();

    SmsEmoaGa::<TwoObjRangeChromosome>::new(config, ga_config)
        .with_alleles(alleles)
        .with_initialization_fn(move |n, _| {
            genetic_algorithms::initializers::range_random_initialization(n, Some(&alleles_clone))
        })
        .build()
        .expect("Failed to build SmsEmoaGa")
}

#[test]
fn test_sms_emoa_run_produces_pareto_front() {
    let mut sms = build_test_sms(8, 5);
    let front = sms.run().expect("SMS-EMOA run failed");
    assert!(!front.is_empty(), "Pareto front must not be empty");
    assert!(front.individuals.iter().any(|ind| ind.rank == 0));
}

#[test]
fn test_sms_emoa_run_three_objectives() {
    let config = SmsEmoaConfiguration::new()
        .with_num_objectives(3)
        .with_population_size(8)
        .with_max_generations(5);
    let ga_config = GaConfiguration::default()
        .with_chromosome_length(genetic_algorithms::ChromosomeLength::Fixed(3));

    let alleles = vec![RangeGenotype::new(0, vec![(0.0_f64, 1.0_f64)], 0.0_f64)];
    let alleles_clone = alleles.clone();

    let mut sms = SmsEmoaGa::<ThreeObjRangeChromosome>::new(config, ga_config)
        .with_alleles(alleles)
        .with_initialization_fn(move |n, _| {
            genetic_algorithms::initializers::range_random_initialization(n, Some(&alleles_clone))
        })
        .build()
        .expect("Failed to build SmsEmoaGa");

    let front = sms.run().expect("SMS-EMOA run with 3 objectives failed");
    assert!(!front.is_empty(), "Pareto front must not be empty");
    assert!(
        front
            .individuals
            .iter()
            .all(|ind| ind.chromosome.fitness_values().len() == 3),
        "every individual must have 3 objectives"
    );
}

#[test]
fn test_sms_emoa_run_small_population() {
    let mut sms = build_test_sms(4, 3);
    let result = sms.run();
    assert!(
        result.is_ok(),
        "SMS-EMOA run with small pop failed: {:?}",
        result.err()
    );
}

#[cfg(feature = "logging")]
#[test]
fn test_sms_emoa_run_invokes_observer_hooks() {
    use genetic_algorithms::observer::SmsEmoaObserver;
    use genetic_algorithms::LogObserver;
    use std::sync::Arc;

    let config = SmsEmoaConfiguration::new()
        .with_num_objectives(2)
        .with_population_size(6)
        .with_max_generations(4);
    let ga_config = GaConfiguration::default()
        .with_chromosome_length(genetic_algorithms::ChromosomeLength::Fixed(2));

    let alleles = vec![RangeGenotype::new(0, vec![(0.0_f64, 1.0_f64)], 0.0_f64)];
    let alleles_clone = alleles.clone();

    let mut sms = SmsEmoaGa::<TwoObjRangeChromosome>::new(config, ga_config)
        .with_alleles(alleles)
        .with_initialization_fn(move |n, _| {
            genetic_algorithms::initializers::range_random_initialization(n, Some(&alleles_clone))
        })
        .with_observer(
            Arc::new(LogObserver) as Arc<dyn SmsEmoaObserver<TwoObjRangeChromosome> + Send + Sync>
        )
        .build()
        .expect("Failed to build SmsEmoaGa");

    let result = sms.run();
    assert!(
        result.is_ok(),
        "SMS-EMOA observer test run failed: {:?}",
        result.err()
    );
}

#[test]
fn test_sms_emoa_run_rejects_mismatched_objective_count() {
    use genetic_algorithms::initializers::range_random_initialization;
    use genetic_algorithms::ChromosomeLength;

    let config = SmsEmoaConfiguration::new()
        .with_num_objectives(3) // expects 3, chromosome provides 2
        .with_population_size(8)
        .with_max_generations(1);
    let ga_config = GaConfiguration::default().with_chromosome_length(ChromosomeLength::Fixed(2));

    let alleles = vec![RangeGenotype::new(0, vec![(0.0_f64, 1.0_f64)], 0.0_f64)];
    let alleles_clone = alleles.clone();

    let mut sms = SmsEmoaGa::<TwoObjRangeChromosome>::new(config, ga_config)
        .with_alleles(alleles)
        .with_initialization_fn(move |n, _| range_random_initialization(n, Some(&alleles_clone)));

    let result = sms.run();
    assert!(
        matches!(result, Err(GaError::InvalidSmsEmoaConfiguration(_))),
        "Expected InvalidSmsEmoaConfiguration for mismatched objective count, got: {:?}",
        result
    );
}
