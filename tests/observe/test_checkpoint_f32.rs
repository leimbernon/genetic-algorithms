//! f32 checkpoint round-trip, resume and malformed-input rejection (serde).
//!
//! These tests verify that an f32 chromosome population round-trips through a
//! serde checkpoint bit-exactly and in order, resumes with the correct stats
//! length, and a null gene value is rejected with GaError::CheckpointError.

#![cfg(feature = "serde")]

use std::borrow::Cow;
use std::path::PathBuf;

use genetic_algorithms::checkpoint::{load_checkpoint, save_checkpoint, Checkpoint};
use genetic_algorithms::chromosomes::Range as RangeChromosome;
use genetic_algorithms::configuration::ProblemSolving;
use genetic_algorithms::ga::Ga;
use genetic_algorithms::genotypes::Range as RangeGene;
use genetic_algorithms::initializers::range_random_initialization;
use genetic_algorithms::operations::{Crossover, GaussianParams, Mutation, Selection, Survivor};
use genetic_algorithms::traits::{
    ConfigurationT, CrossoverConfig, MutationConfig, SelectionConfig, StoppingConfig,
};
use genetic_algorithms::{error::GaError, ChromosomeLength};
use serde_json::Value as JsonValue;

/// Build an f32 GA with the same configuration as the tracer test.
fn build_ga_f32(max_generations: usize, checkpoint: Option<PathBuf>) -> Ga<RangeChromosome<f32>> {
    let alleles: Vec<RangeGene<f32>> = (0..5)
        .map(|j| RangeGene::new(j, vec![(-5.0f32, 5.0f32)], 0.0f32))
        .collect();

    let mut ga = Ga::<RangeChromosome<f32>>::new()
        .with_chromosome_length(ChromosomeLength::Fixed(5))
        .with_population_size(40)
        .with_initialization_fn(move |genes_per_chromosome, _| {
            range_random_initialization(genes_per_chromosome, Some(&alleles))
        })
        .with_fitness_fn(|dna: &[RangeGene<f32>]| -> f64 {
            dna.iter().map(|g| g.value as f64 * g.value as f64).sum()
        })
        .with_selection_method(Selection::Tournament)
        .with_crossover_method(Crossover::Sbx)
        .with_mutation_method(Mutation::Gaussian(GaussianParams { sigma: Some(0.1) }))
        .with_survivor_method(Survivor::Fitness)
        .with_problem_solving(ProblemSolving::Minimization)
        .with_max_generations(max_generations);

    if let Some(path) = checkpoint {
        ga = ga.with_checkpoint(path);
    }

    ga.build().expect("build f32 GA")
}

/// Create a unique temporary checkpoint path.
fn temp_ckpt(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("ga_f32_{name}_{}.json", std::process::id()))
}

#[test]
fn f32_checkpoint_round_trip_bitwise() {
    let path = temp_ckpt("roundtrip");

    // 1. Build and run a GA for 30 generations
    let mut ga = build_ga_f32(30, None);
    let population = ga.run().expect("f32 GA run").clone();

    // 2. Assert every chromosome has finite fitness and genes
    for c in &population.chromosomes {
        assert!(c.fitness.is_finite(), "chromosome has non-finite fitness");
        for g in &c.dna {
            assert!(g.value.is_finite(), "gene has non-finite value");
        }
    }

    // 3. Build Checkpoint and save
    let checkpoint = Checkpoint {
        population: population.clone(),
        configuration: ga.configuration.clone(),
        generation: 30,
        stats: ga.stats().to_vec(),
    };
    save_checkpoint(&checkpoint, &path).expect("save checkpoint");

    // 4. Load checkpoint
    let loaded: Checkpoint<RangeChromosome<f32>> = load_checkpoint(&path).expect("load checkpoint");

    // 5. Assertions
    // Same chromosome count
    assert_eq!(
        loaded.population.chromosomes.len(),
        population.chromosomes.len(),
        "chromosome count mismatch"
    );

    // Every gene value bit-identical, ranges equal, ordering preserved
    for (i, (loaded_c, saved_c)) in loaded
        .population
        .chromosomes
        .iter()
        .zip(population.chromosomes.iter())
        .enumerate()
    {
        let loaded_genes = &loaded_c.dna;
        let saved_genes = &saved_c.dna;
        assert_eq!(
            loaded_genes.len(),
            saved_genes.len(),
            "chromosome {i} gene count mismatch"
        );
        for (j, (loaded_g, saved_g)) in loaded_genes.iter().zip(saved_genes.iter()).enumerate() {
            assert_eq!(
                loaded_g.value.to_bits(),
                saved_g.value.to_bits(),
                "chromosome {i} gene {j} value bits differ: loaded {:#x} vs saved {:#x}",
                loaded_g.value.to_bits(),
                saved_g.value.to_bits()
            );
            // Ranges should be equal
            assert_eq!(
                loaded_g.ranges, saved_g.ranges,
                "chromosome {i} gene {j} ranges differ"
            );
        }
    }

    // Generation matches
    assert_eq!(loaded.generation, 30, "generation mismatch");

    // Stats length matches
    assert_eq!(
        loaded.stats.len(),
        ga.stats().len(),
        "stats length mismatch"
    );

    // Clean up
    let _ = std::fs::remove_file(&path);
}

#[test]
fn f32_checkpoint_resume_continues() {
    let path = temp_ckpt("resume");

    // 1. Initial run for 30 generations
    let mut ga1 = build_ga_f32(30, None);
    let population1 = ga1.run().expect("initial f32 GA run").clone();
    let initial_stats = ga1.stats().to_vec();
    let initial_stats_len = initial_stats.len();

    // Save checkpoint
    let checkpoint = Checkpoint {
        population: population1.clone(),
        configuration: ga1.configuration.clone(),
        generation: 30,
        stats: initial_stats,
    };
    save_checkpoint(&checkpoint, &path).expect("save checkpoint");

    // 2. Resume for 10 more generations
    let mut ga2 = build_ga_f32(10, Some(path.clone()));
    let population2 = ga2.run().expect("resumed f32 GA run").clone();
    let resumed_stats = ga2.stats().to_vec();

    // 3. Assertions
    // Stats length = initial + 10
    assert_eq!(
        resumed_stats.len(),
        initial_stats_len + 10,
        "resumed stats length mismatch: expected {}, got {}",
        initial_stats_len + 10,
        resumed_stats.len()
    );

    // Every gene finite and in bounds after resume
    for c in &population2.chromosomes {
        for g in &c.dna {
            assert!(g.value.is_finite(), "resumed gene not finite: {}", g.value);
            if let Some(&(lo, hi)) = g.ranges.first() {
                assert!(
                    g.value >= lo && g.value <= hi,
                    "resumed gene out of bounds: {} not in [{}, {}]",
                    g.value,
                    lo,
                    hi
                );
            }
        }
    }

    // Clean up
    let _ = std::fs::remove_file(&path);
}

#[test]
fn f32_checkpoint_null_gene_value_is_rejected() {
    let path = temp_ckpt("null_gene");

    // 1. Save a valid checkpoint
    let mut ga = build_ga_f32(10, None);
    let population = ga.run().expect("f32 GA run");
    let checkpoint = Checkpoint {
        population: population.clone(),
        configuration: ga.configuration.clone(),
        generation: 10,
        stats: ga.stats().to_vec(),
    };
    save_checkpoint(&checkpoint, &path).expect("save checkpoint");

    // 2. Read JSON and corrupt it by setting first gene's value to null
    let json_str = std::fs::read_to_string(&path).expect("read checkpoint file");
    let mut json: JsonValue = serde_json::from_str(&json_str).expect("parse checkpoint JSON");

    // Path: population -> chromosomes -> [0] -> dna -> [0] -> value
    // Inspect the structure to find the exact path
    if let Some(population) = json.get_mut("population") {
        if let Some(chromosomes) = population.get_mut("chromosomes") {
            if let Some(first_chromosome) = chromosomes.get_mut(0) {
                if let Some(dna) = first_chromosome.get_mut("dna") {
                    if let Some(first_gene) = dna.get_mut(0) {
                        if let Some(value) = first_gene.get_mut("value") {
                            *value = JsonValue::Null;
                        }
                    }
                }
            }
        }
    }

    // Write corrupted JSON back
    std::fs::write(&path, serde_json::to_string_pretty(&json).unwrap())
        .expect("write corrupted checkpoint");

    // 3. Attempt to load - should fail with GaError::CheckpointError
    let result: Result<Checkpoint<RangeChromosome<f32>>, GaError> = load_checkpoint(&path);
    assert!(
        result.is_err(),
        "loading checkpoint with null gene value should fail"
    );
    match result.unwrap_err() {
        GaError::CheckpointError(_) => {} // Expected
        other => panic!("expected CheckpointError, got {:?}", other),
    }

    // Clean up
    let _ = std::fs::remove_file(&path);
}
