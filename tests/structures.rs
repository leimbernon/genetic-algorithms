use genetic_algorithms::chromosomes::UniqueChromosome;
use genetic_algorithms::configuration::GaConfiguration;
use genetic_algorithms::error::GaError;
use genetic_algorithms::fitness::FitnessFnWrapper;
use genetic_algorithms::genotypes::UniqueGenotype;
use genetic_algorithms::operations::mutation::ValueMutable;
use genetic_algorithms::operations::{Crossover, Mutation};
use genetic_algorithms::traits::{
    ChromosomeT, GeneT, LinearChromosome, OperatorCompat, VectorFitness,
};
use genetic_algorithms::validators::generic_validator::operator_compat_check;
use std::borrow::Cow;

//Structures definition
#[derive(Debug, Copy, Clone, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Gene {
    pub id: i32,
}
impl GeneT for Gene {
    fn id(&self) -> i32 {
        self.id
    }
    fn set_id(&mut self, id: i32) -> &mut Self {
        self.id = id;
        self
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Chromosome {
    pub dna: Vec<Gene>,
    pub fitness: f64,
    pub age: usize,
    pub fitness_values: Vec<f64>,
    #[cfg_attr(feature = "serde", serde(skip, default))]
    pub fitness_fn: FitnessFnWrapper<Gene>,
}

impl ChromosomeT for Chromosome {
    type Gene = Gene;

    fn fitness(&self) -> f64 {
        self.fitness
    }

    fn set_fitness(&mut self, fitness: f64) -> &mut Self {
        self.fitness = fitness;
        self
    }

    fn set_age(&mut self, age: usize) -> &mut Self {
        self.age = age;
        self
    }

    fn age(&self) -> usize {
        self.age
    }

    fn calculate_fitness(&mut self) {
        let sum: f64 = self
            .dna
            .iter()
            .enumerate()
            .map(|(i, gene)| f64::from(gene.id() * i as i32))
            .sum();
        self.fitness = sum;
        self.fitness_values = vec![sum, -sum];
    }
}

impl LinearChromosome for Chromosome {
    fn dna(&self) -> &[Self::Gene] {
        &self.dna
    }

    fn dna_mut(&mut self) -> &mut [Self::Gene] {
        &mut self.dna
    }

    fn set_dna<'a>(&mut self, dna: Cow<'a, [Self::Gene]>) -> &mut Self {
        self.dna = match dna {
            Cow::Borrowed(slice) => slice.to_vec(),
            Cow::Owned(vec) => vec,
        };
        self
    }

    fn set_fitness_fn<F>(&mut self, fitness_fn: F) -> &mut Self
    where
        F: Fn(&[Gene]) -> f64 + Send + Sync + 'static,
    {
        self.fitness_fn = FitnessFnWrapper::new(fitness_fn);
        self
    }
}

impl VectorFitness for Chromosome {
    fn fitness_values(&self) -> &[f64] {
        &self.fitness_values
    }

    fn set_fitness_values(&mut self, values: Vec<f64>) {
        self.fitness_values = values;
    }
}

impl ValueMutable for Chromosome {}

impl OperatorCompat for Chromosome {}

impl genetic_algorithms::traits::RealValuedMutation for Chromosome {}

/// Test fixture for lexicase selection and multi-objective engines.
/// Extends `Chromosome` with per-case / per-objective fitness scores via VectorFitness.
#[allow(dead_code)]
#[derive(Debug, Clone, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct MultiCaseChromosome {
    pub dna: Vec<Gene>,
    pub fitness: f64,
    pub age: usize,
    pub fitness_values: Vec<f64>,
    #[cfg_attr(feature = "serde", serde(skip, default))]
    pub fitness_fn: FitnessFnWrapper<Gene>,
}

impl ChromosomeT for MultiCaseChromosome {
    type Gene = Gene;

    fn fitness(&self) -> f64 {
        self.fitness
    }

    fn set_fitness(&mut self, fitness: f64) -> &mut Self {
        self.fitness = fitness;
        self
    }

    fn set_age(&mut self, age: usize) -> &mut Self {
        self.age = age;
        self
    }

    fn age(&self) -> usize {
        self.age
    }

    fn calculate_fitness(&mut self) {
        // Populate fitness_values from gene ids (each gene contributes one case score).
        let scores: Vec<f64> = self.dna.iter().map(|g| f64::from(g.id())).collect();
        let mean = if scores.is_empty() {
            0.0
        } else {
            scores.iter().sum::<f64>() / scores.len() as f64
        };
        self.fitness_values = scores;
        self.fitness = mean;
    }
}

impl LinearChromosome for MultiCaseChromosome {
    fn dna(&self) -> &[Self::Gene] {
        &self.dna
    }

    fn dna_mut(&mut self) -> &mut [Self::Gene] {
        &mut self.dna
    }

    fn set_dna<'a>(&mut self, dna: Cow<'a, [Self::Gene]>) -> &mut Self {
        self.dna = match dna {
            Cow::Borrowed(slice) => slice.to_vec(),
            Cow::Owned(vec) => vec,
        };
        self
    }

    fn set_fitness_fn<F>(&mut self, fitness_fn: F) -> &mut Self
    where
        F: Fn(&[Gene]) -> f64 + Send + Sync + 'static,
    {
        self.fitness_fn = FitnessFnWrapper::new(fitness_fn);
        self
    }
}

impl VectorFitness for MultiCaseChromosome {
    fn fitness_values(&self) -> &[f64] {
        &self.fitness_values
    }

    fn set_fitness_values(&mut self, values: Vec<f64>) {
        self.fitness_values = values;
    }
}

impl ValueMutable for MultiCaseChromosome {}

impl OperatorCompat for MultiCaseChromosome {}

impl genetic_algorithms::traits::RealValuedMutation for MultiCaseChromosome {}

/// Two-objective permutation chromosome for the NSGA-II engines.
///
/// `UniqueChromosome` stores no objective values, so it cannot finish a run on
/// `Nsga2Ga` or `IslandNsga2Ga`. This type has the same operator sets and, like a
/// user type that wants the check on those engines, opts in by overriding
/// `LinearChromosome::check_operators` (95-CONTEXT D-04).
#[allow(dead_code)]
#[derive(Debug, Clone, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct PermutationMoChromosome {
    pub dna: Vec<UniqueGenotype<i32>>,
    pub fitness: f64,
    pub age: usize,
    pub fitness_values: Vec<f64>,
    #[cfg_attr(feature = "serde", serde(skip, default))]
    pub fitness_fn: FitnessFnWrapper<UniqueGenotype<i32>>,
}

impl ChromosomeT for PermutationMoChromosome {
    type Gene = UniqueGenotype<i32>;

    fn fitness(&self) -> f64 {
        self.fitness
    }

    fn set_fitness(&mut self, fitness: f64) -> &mut Self {
        self.fitness = fitness;
        self
    }

    fn set_age(&mut self, age: usize) -> &mut Self {
        self.age = age;
        self
    }

    fn age(&self) -> usize {
        self.age
    }

    fn calculate_fitness(&mut self) {
        // Both objectives depend on the order of the values.
        let weighted: f64 = self
            .dna
            .iter()
            .enumerate()
            .map(|(position, gene)| position as f64 * f64::from(gene.value))
            .sum();
        let distance: f64 = self
            .dna
            .iter()
            .enumerate()
            .map(|(position, gene)| (f64::from(gene.value) - position as f64).abs())
            .sum();
        self.fitness = weighted;
        self.fitness_values = vec![weighted, distance];
    }
}

impl LinearChromosome for PermutationMoChromosome {
    fn dna(&self) -> &[Self::Gene] {
        &self.dna
    }

    fn dna_mut(&mut self) -> &mut [Self::Gene] {
        &mut self.dna
    }

    fn set_dna<'a>(&mut self, dna: Cow<'a, [Self::Gene]>) -> &mut Self {
        self.dna = match dna {
            Cow::Borrowed(slice) => slice.to_vec(),
            Cow::Owned(vec) => vec,
        };
        self
    }

    fn set_fitness_fn<F>(&mut self, fitness_fn: F) -> &mut Self
    where
        F: Fn(&[UniqueGenotype<i32>]) -> f64 + Send + Sync + 'static,
    {
        self.fitness_fn = FitnessFnWrapper::new(fitness_fn);
        self
    }

    fn check_operators(configuration: &GaConfiguration) -> Result<(), GaError> {
        operator_compat_check::<Self>(configuration)
    }
}

impl VectorFitness for PermutationMoChromosome {
    fn fitness_values(&self) -> &[f64] {
        &self.fitness_values
    }

    fn set_fitness_values(&mut self, values: Vec<f64>) {
        self.fitness_values = values;
    }
}

impl ValueMutable for PermutationMoChromosome {}

/// The permutation-safe sets of `UniqueChromosome`.
impl OperatorCompat for PermutationMoChromosome {
    fn valid_crossovers() -> Option<&'static [Crossover]> {
        <UniqueChromosome<i32> as OperatorCompat>::valid_crossovers()
    }

    fn valid_mutations() -> Option<&'static [Mutation]> {
        <UniqueChromosome<i32> as OperatorCompat>::valid_mutations()
    }

    fn is_permutation_encoding() -> bool {
        true
    }
}

impl genetic_algorithms::traits::RealValuedMutation for PermutationMoChromosome {}
