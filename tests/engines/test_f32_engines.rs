//! End-to-end f32 tracer tests (Phase 85, plan 01).
//!
//! These tests drive one thin slice of the f32 architecture through every layer:
//!
//! - gene -> `RealGene` choke point -> `CmaEngine` (engine state stays f64, genes are f32);
//! - gene -> operator dispatch (SBX + Gaussian) -> `Ga<RangeChromosome<f32>>`.
//!
//! Tolerances are f32 tolerances. The optimum `OPT = 0.1` is deliberately off the f32
//! grid, so convergence is measured on the per-gene error relative to the optimum, not
//! on raw fitness (an f32 gene can never hit 0.1 exactly).

use std::borrow::Cow;

use genetic_algorithms::chromosomes::Range as RangeChromosome;
use genetic_algorithms::cma::{CmaConfiguration, CmaEngine};
use genetic_algorithms::configuration::ProblemSolving;
use genetic_algorithms::ga::Ga;
use genetic_algorithms::genotypes::Range as RangeGene;
use genetic_algorithms::initializers::range_random_initialization;
use genetic_algorithms::operations::{Crossover, GaussianParams, Mutation, Selection, Survivor};
use genetic_algorithms::rng;
use genetic_algorithms::traits::{
    ChromosomeT, ConfigurationT, CrossoverConfig, LinearChromosome, MutationConfig,
    SelectionConfig, StoppingConfig,
};
use genetic_algorithms::ChromosomeLength;
use rand::Rng;

/// Relative gene error tolerance for f32 (locked: ~1e-4).
const F32_TOL: f64 = 1e-4;
/// Optimum coordinate, deliberately off the f32 grid.
const OPT: f64 = 0.1;
/// Best-fitness tolerance for the GA benchmark (5-D shifted sphere).
const GA_TOL: f64 = 1e-2;

/// Shifted sphere: widens each f32 gene to f64 BEFORE subtracting `OPT` and squaring.
fn shifted_sphere_f32(dna: &[RangeGene<f32>]) -> f64 {
    dna.iter()
        .map(|g| {
            let d = g.value as f64 - OPT;
            d * d
        })
        .sum()
}

/// f32 copy of `random_pop` in `tests/engines/cma/test_cma.rs`.
fn pop_f32(n: usize, dim: usize, lo: f32, hi: f32, seed: u64) -> Vec<RangeChromosome<f32>> {
    rng::set_seed(Some(seed));
    let mut r = rng::make_rng();
    (0..n)
        .map(|_| {
            let dna: Vec<RangeGene<f32>> = (0..dim)
                .map(|j| {
                    let v = r.random::<f32>() * (hi - lo) + lo;
                    RangeGene::new(j as i32, vec![(lo, hi)], v)
                })
                .collect();
            let mut c = <RangeChromosome<f32> as Default>::default();
            c.set_dna(Cow::Owned(dna));
            c
        })
        .collect()
}

/// Every gene is finite and inside its declared first range.
fn assert_in_bounds_f32(c: &RangeChromosome<f32>) {
    for (i, g) in c.dna().iter().enumerate() {
        let (lo, hi) = g.ranges[0];
        assert!(
            g.value.is_finite() && g.value >= lo && g.value <= hi,
            "gene {i} value {} is not finite and within [{lo}, {hi}]",
            g.value
        );
    }
}

fn gene_err_ok(v: f32, opt: f64) -> bool {
    ((v as f64) - opt).abs() <= F32_TOL * opt.abs().max(1.0)
}

#[test]
fn f32_converge_cma_es_off_grid() {
    let config = CmaConfiguration::default_for_dim(5)
        .with_max_generations(600)
        .with_sigma0(0.3)
        .with_problem_solving(ProblemSolving::Minimization);
    let mut engine = CmaEngine::new(config, |n| pop_f32(n, 5, -5.0, 5.0, 7), shifted_sphere_f32);
    let result = engine.run().unwrap();

    for (i, g) in result.best.dna().iter().enumerate() {
        assert!(
            gene_err_ok(g.value, OPT),
            "best gene {i} = {} is not within F32_TOL of {OPT}",
            g.value
        );
    }
    for c in &result.population {
        assert_in_bounds_f32(c);
    }
}

#[test]
fn f32_bounds_cma_es_optimum_outside_box() {
    // The unconstrained optimum (10.0) lies outside the box [-5, 5]. The f64 engine
    // leaves the box; the f32 RealGene choke point must keep every gene inside it.
    let fitness = |dna: &[RangeGene<f32>]| -> f64 {
        dna.iter()
            .map(|g| {
                let d = g.value as f64 - 10.0;
                d * d
            })
            .sum()
    };
    let config = CmaConfiguration::default_for_dim(5)
        .with_max_generations(600)
        .with_sigma0(0.3)
        .with_problem_solving(ProblemSolving::Minimization);
    let mut engine = CmaEngine::new(config, |n| pop_f32(n, 5, -5.0, 5.0, 7), fitness);
    let result = engine.run().unwrap();

    for c in &result.population {
        assert_in_bounds_f32(c);
    }
    assert_in_bounds_f32(&result.best);
    for (i, g) in result.best.dna().iter().enumerate() {
        assert!(
            ((g.value as f64) - 5.0).abs() <= F32_TOL * 5.0,
            "best gene {i} = {} should be pinned at the upper bound 5.0",
            g.value
        );
    }
}

#[test]
fn f32_converge_ga_sbx_gaussian() {
    let alleles: Vec<RangeGene<f32>> = (0..5)
        .map(|j| RangeGene::new(j, vec![(-5.0f32, 5.0f32)], 0.0f32))
        .collect();

    let mut ga: Ga<RangeChromosome<f32>> = Ga::new()
        .with_chromosome_length(ChromosomeLength::Fixed(5))
        .with_population_size(60)
        .with_initialization_fn(move |genes_per_chromosome, _| {
            range_random_initialization(genes_per_chromosome, Some(&alleles))
        })
        .with_fitness_fn(shifted_sphere_f32)
        .with_selection_method(Selection::Tournament)
        .with_crossover_method(Crossover::Sbx)
        .with_mutation_method(Mutation::Gaussian(GaussianParams { sigma: Some(0.1) }))
        .with_survivor_method(Survivor::Fitness)
        .with_problem_solving(ProblemSolving::Minimization)
        .with_max_generations(300)
        .build()
        .expect("build f32 GA");

    let population = ga.run().expect("f32 GA run");

    let best = population.best_chromosome.fitness();
    assert!(
        best < GA_TOL,
        "best fitness {best} should be below GA_TOL {GA_TOL}"
    );
    for c in &population.chromosomes {
        assert_in_bounds_f32(c);
    }
}
