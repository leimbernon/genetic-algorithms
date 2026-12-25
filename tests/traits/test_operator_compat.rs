// Wave 0 tests: OperatorCompat trait behavior
//
// These tests prove that:
// 1. Chromosome types with empty OperatorCompat impls return None (no restriction).
// 2. A chromosome type with a restricted crossover set causes operator_compat_check
//    to return Err(GaError::ConfigurationError) when a non-allowed crossover is configured.
// 3. A chromosome type with a restricted mutation set causes operator_compat_check
//    to return Err(GaError::ConfigurationError) when a non-allowed mutation is configured.
// 4. A chromosome type with a restricted crossover set allows a matching crossover.
//
// References:
//   - GEN-01: D-04 (OperatorCompat trait) and D-05 (build-time validation)
//   - Plan 48-01, Task 3

use genetic_algorithms::chromosomes::{Binary as BinaryChromosome, MultiUniqueChromosome};
use genetic_algorithms::configuration::GaConfiguration;
use genetic_algorithms::error::GaError;
use genetic_algorithms::operations::{Crossover, Mutation};
use genetic_algorithms::traits::{
    ChromosomeT, GeneT, LinearChromosome, OperatorCompat, RealValuedMutation, VectorFitness,
};
use genetic_algorithms::validators::generic_validator;
use std::borrow::Cow;

// -- Minimal test chromosome and gene for restriction tests --------------------

/// Minimal test gene: only implements GeneT.
#[derive(Debug, Clone, Default, PartialEq)]
struct TestGene {
    id: i32,
}

impl GeneT for TestGene {
    fn id(&self) -> i32 {
        self.id
    }
    fn set_id(&mut self, id: i32) -> &mut Self {
        self.id = id;
        self
    }
}

/// A chromosome with restricted crossovers: only Pmx is allowed.
#[derive(Debug, Clone, Default)]
struct RestrictedCrossChromo {
    dna: Vec<TestGene>,
    fitness: f64,
    age: usize,
}

impl ChromosomeT for RestrictedCrossChromo {
    type Gene = TestGene;

    fn fitness(&self) -> f64 {
        self.fitness
    }

    fn set_fitness(&mut self, fitness: f64) -> &mut Self {
        self.fitness = fitness;
        self
    }

    fn calculate_fitness(&mut self) {
        self.fitness = self.dna.len() as f64;
    }

    fn set_age(&mut self, age: usize) -> &mut Self {
        self.age = age;
        self
    }

    fn age(&self) -> usize {
        self.age
    }
}

impl LinearChromosome for RestrictedCrossChromo {
    fn dna(&self) -> &[Self::Gene] {
        &self.dna
    }

    fn dna_mut(&mut self) -> &mut [Self::Gene] {
        &mut self.dna
    }

    fn set_dna<'a>(&mut self, dna: Cow<'a, [Self::Gene]>) -> &mut Self {
        self.dna = match dna {
            Cow::Borrowed(s) => s.to_vec(),
            Cow::Owned(v) => v,
        };
        self
    }

    fn set_fitness_fn<F>(&mut self, _fitness_fn: F) -> &mut Self
    where
        F: Fn(&[Self::Gene]) -> f64 + Send + Sync + 'static,
    {
        self
    }
}

/// Restricted to Pmx only.
impl OperatorCompat for RestrictedCrossChromo {
    fn valid_crossovers() -> Option<&'static [Crossover]> {
        Some(&[Crossover::Pmx])
    }
}

/// A chromosome with restricted mutations: only Swap is allowed.
#[derive(Debug, Clone, Default)]
struct RestrictedMutChromo {
    dna: Vec<TestGene>,
    fitness: f64,
    age: usize,
}

impl ChromosomeT for RestrictedMutChromo {
    type Gene = TestGene;

    fn fitness(&self) -> f64 {
        self.fitness
    }

    fn set_fitness(&mut self, fitness: f64) -> &mut Self {
        self.fitness = fitness;
        self
    }

    fn calculate_fitness(&mut self) {
        self.fitness = self.dna.len() as f64;
    }

    fn set_age(&mut self, age: usize) -> &mut Self {
        self.age = age;
        self
    }

    fn age(&self) -> usize {
        self.age
    }
}

impl LinearChromosome for RestrictedMutChromo {
    fn dna(&self) -> &[Self::Gene] {
        &self.dna
    }

    fn dna_mut(&mut self) -> &mut [Self::Gene] {
        &mut self.dna
    }

    fn set_dna<'a>(&mut self, dna: Cow<'a, [Self::Gene]>) -> &mut Self {
        self.dna = match dna {
            Cow::Borrowed(s) => s.to_vec(),
            Cow::Owned(v) => v,
        };
        self
    }

    fn set_fitness_fn<F>(&mut self, _fitness_fn: F) -> &mut Self
    where
        F: Fn(&[Self::Gene]) -> f64 + Send + Sync + 'static,
    {
        self
    }
}

/// Restricted to Swap mutation only.
impl OperatorCompat for RestrictedMutChromo {
    fn valid_mutations() -> Option<&'static [Mutation]> {
        Some(&[Mutation::Swap])
    }
}

// -- Helpers ------------------------------------------------------------------

fn default_config() -> GaConfiguration {
    use genetic_algorithms::traits::SelectionConfig;
    GaConfiguration::default().with_number_of_couples(1)
}

fn config_with_crossover(method: Crossover) -> GaConfiguration {
    use genetic_algorithms::traits::{CrossoverConfig, SelectionConfig};
    GaConfiguration::default()
        .with_number_of_couples(1)
        .with_crossover_method(method)
}

fn config_with_mutation(method: Mutation) -> GaConfiguration {
    use genetic_algorithms::traits::{MutationConfig, SelectionConfig};
    GaConfiguration::default()
        .with_number_of_couples(1)
        .with_mutation_method(method)
}

// -- Tests --------------------------------------------------------------------

/// BinaryChromosome has an empty OperatorCompat impl: both methods return None.
#[test]
fn default_none_returns() {
    assert!(
        <BinaryChromosome as OperatorCompat>::valid_crossovers().is_none(),
        "BinaryChromosome should have no crossover restriction (None)"
    );
    assert!(
        <BinaryChromosome as OperatorCompat>::valid_mutations().is_none(),
        "BinaryChromosome should have no mutation restriction (None)"
    );
}

/// A chromosome restricted to Pmx returns Err when SinglePoint is configured.
#[test]
fn restricted_crossover_rejected() {
    // Default crossover is Uniform; configure SinglePoint — neither is Pmx.
    let config = config_with_crossover(Crossover::SinglePoint);
    let result = generic_validator::operator_compat_check::<RestrictedCrossChromo>(&config);
    assert!(
        matches!(result, Err(GaError::ConfigurationError(_))),
        "Expected ConfigurationError for incompatible crossover, got: {:?}",
        result
    );
}

/// A chromosome restricted to Swap mutation returns Err when Inversion is configured.
#[test]
fn restricted_mutation_rejected() {
    // Configure Inversion — not in valid set (only Swap).
    let config = config_with_mutation(Mutation::Inversion);
    let result = generic_validator::operator_compat_check::<RestrictedMutChromo>(&config);
    assert!(
        matches!(result, Err(GaError::ConfigurationError(_))),
        "Expected ConfigurationError for incompatible mutation, got: {:?}",
        result
    );
}

/// A chromosome restricted to Pmx returns Ok when Pmx is configured.
#[test]
fn allowed_operator_accepted() {
    let config = config_with_crossover(Crossover::Pmx);
    let result = generic_validator::operator_compat_check::<RestrictedCrossChromo>(&config);
    assert!(
        result.is_ok(),
        "Expected Ok for allowed crossover (Pmx), got: {:?}",
        result
    );
}

/// BinaryChromosome (unrestricted) always returns Ok from operator_compat_check.
#[test]
fn unrestricted_always_ok() {
    let config = default_config();
    let result = generic_validator::operator_compat_check::<BinaryChromosome>(&config);
    assert!(
        result.is_ok(),
        "Unrestricted chromosome should always pass operator_compat_check, got: {:?}",
        result
    );
}

// -- LinearChromosome::check_operators (Phase 95, GitHub #308) -----------------
//
// `IslandGa`, `Nsga2Ga` and `IslandNsga2Ga` call this method from `validate()`.
// The built-in permutation types override it; every other type keeps the default.

/// `MultiUniqueChromosome` rejects the default crossover (`Uniform`).
#[test]
fn check_operators_multi_unique_rejects_the_default_crossover() {
    let result = MultiUniqueChromosome::<i32>::check_operators(&default_config());
    assert!(
        matches!(result, Err(GaError::ConfigurationError(_))),
        "Expected ConfigurationError for the default crossover, got: {:?}",
        result
    );
}

/// `MultiUniqueChromosome` rejects a mutation outside its set, whatever the crossover.
#[test]
fn check_operators_multi_unique_rejects_scramble() {
    use genetic_algorithms::traits::MutationConfig;
    let config =
        config_with_crossover(Crossover::MultiGroupOx).with_mutation_method(Mutation::Scramble);
    let result = MultiUniqueChromosome::<i32>::check_operators(&config);
    assert!(
        matches!(&result, Err(GaError::ConfigurationError(text)) if text.contains("Mutation::Scramble")),
        "Expected ConfigurationError naming Mutation::Scramble, got: {:?}",
        result
    );
}

/// `MultiGroupPmx` with `Swap` is valid. The method is called directly: only `Ga` runs
/// this type, with a template, and the other engines do not support chromosomes with
/// groups (docs/chromosomes.md).
#[test]
fn check_operators_multi_unique_accepts_its_valid_operators() {
    use genetic_algorithms::traits::MutationConfig;
    let config =
        config_with_crossover(Crossover::MultiGroupPmx).with_mutation_method(Mutation::Swap);
    assert!(MultiUniqueChromosome::<i32>::check_operators(&config).is_ok());
}

/// A type without restrictions accepts the default configuration.
#[test]
fn check_operators_binary_accepts_the_default_configuration() {
    assert!(BinaryChromosome::check_operators(&default_config()).is_ok());
}

/// Known limit (95-CONTEXT D-04): a type that implements only `OperatorCompat` is
/// rejected by `operator_compat_check` (so by `Ga`) but accepted by `check_operators`
/// (so by the three engines) until it overrides the method.
#[test]
fn check_operators_does_not_see_a_type_with_only_operator_compat() {
    let config = config_with_crossover(Crossover::SinglePoint);

    let direct = generic_validator::operator_compat_check::<RestrictedCrossChromo>(&config);
    assert!(matches!(direct, Err(GaError::ConfigurationError(_))));

    assert!(RestrictedCrossChromo::check_operators(&config).is_ok());
}

/// A chromosome that implements neither `OperatorCompat` nor `check_operators`.
#[derive(Debug, Clone, Default)]
struct PlainChromo {
    dna: Vec<TestGene>,
    fitness: f64,
    age: usize,
    fitness_values: Vec<f64>,
}

impl ChromosomeT for PlainChromo {
    type Gene = TestGene;

    fn fitness(&self) -> f64 {
        self.fitness
    }

    fn set_fitness(&mut self, fitness: f64) -> &mut Self {
        self.fitness = fitness;
        self
    }

    fn calculate_fitness(&mut self) {
        self.fitness = self.dna.len() as f64;
    }

    fn set_age(&mut self, age: usize) -> &mut Self {
        self.age = age;
        self
    }

    fn age(&self) -> usize {
        self.age
    }
}

impl LinearChromosome for PlainChromo {
    fn dna(&self) -> &[Self::Gene] {
        &self.dna
    }

    fn dna_mut(&mut self) -> &mut [Self::Gene] {
        &mut self.dna
    }

    fn set_dna<'a>(&mut self, dna: Cow<'a, [Self::Gene]>) -> &mut Self {
        self.dna = match dna {
            Cow::Borrowed(s) => s.to_vec(),
            Cow::Owned(v) => v,
        };
        self
    }

    fn set_fitness_fn<F>(&mut self, _fitness_fn: F) -> &mut Self
    where
        F: Fn(&[Self::Gene]) -> f64 + Send + Sync + 'static,
    {
        self
    }
}

impl VectorFitness for PlainChromo {
    fn fitness_values(&self) -> &[f64] {
        &self.fitness_values
    }

    fn set_fitness_values(&mut self, values: Vec<f64>) {
        self.fitness_values = values;
    }
}

impl genetic_algorithms::operations::mutation::ValueMutable for PlainChromo {}
impl RealValuedMutation for PlainChromo {}

/// D-03: a custom chromosome without `OperatorCompat` still builds on the three
/// engines with the default operators. An `OperatorCompat` bound on an engine would
/// stop this test from compiling.
#[test]
fn check_operators_custom_chromosome_without_operator_compat_builds_on_the_three_engines() {
    use genetic_algorithms::island::configuration::IslandConfiguration;
    use genetic_algorithms::island::nsga2::IslandNsga2Ga;
    use genetic_algorithms::island::IslandGa;
    use genetic_algorithms::nsga2::configuration::Nsga2Configuration;
    use genetic_algorithms::nsga2::Nsga2Ga;
    use genetic_algorithms::traits::ConfigurationT;

    assert!(PlainChromo::check_operators(&default_config()).is_ok());
    let ga_config = GaConfiguration::default().with_population_size(20);

    let island = IslandGa::<PlainChromo>::new(IslandConfiguration::new(), ga_config.clone())
        .with_initialization_fn(|_, _| vec![])
        .with_fitness_fn(|_| 0.0)
        .build();
    assert_eq!(island.err(), None);

    let nsga2 = Nsga2Ga::<PlainChromo>::new(
        Nsga2Configuration::new().with_num_objectives(2),
        ga_config.clone(),
    )
    .with_initialization_fn(|_, _| vec![])
    .build();
    assert_eq!(nsga2.err(), None);

    let island_nsga2 = IslandNsga2Ga::<PlainChromo>::new(
        IslandConfiguration::new(),
        Nsga2Configuration::new().with_num_objectives(2),
        ga_config.clone(),
    )
    .with_initialization_fn(|_, _| vec![])
    .build();
    assert_eq!(island_nsga2.err(), None);
}
