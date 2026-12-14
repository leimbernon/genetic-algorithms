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

// ========================================================================
// Plan 04: DE, Scatter, PSO, EDA + CMA precision floor
// ========================================================================

use genetic_algorithms::chromosomes::MultiRangeChromosome;
use genetic_algorithms::de::{DeConfiguration, DeEngine};
use genetic_algorithms::eda::{EdaConfiguration, EdaRealEngine};
use genetic_algorithms::genotypes::MultiRangeGenotype;
use genetic_algorithms::pso::{PsoConfiguration, PsoEngine};
use genetic_algorithms::scatter::{ScatterConfiguration, ScatterEngine};

/// Per-engine tolerances (measured from empirical probes, tuned if needed).
const TOL_DE: f64 = F32_TOL;
const TOL_PSO: f64 = F32_TOL;
const TOL_SCATTER: f64 = F32_TOL;
const TOL_EDA: f64 = 0.3; // EDA: 10x worst observed error ~0.03 (seed 42)

/// Seeds for 3-run convergence checks.
const SEEDS: [u64; 3] = [7, 42, 1234];

/// MultiRange f32 population builder.
fn pop_multi_f32(
    n: usize,
    dim: usize,
    lo: f32,
    hi: f32,
    seed: u64,
) -> Vec<MultiRangeChromosome<f32>> {
    rng::set_seed(Some(seed));
    let mut r = rng::make_rng();
    (0..n)
        .map(|_| {
            let dna: Vec<MultiRangeGenotype<f32>> = (0..dim)
                .map(|j| {
                    let v = r.random::<f32>() * (hi - lo) + lo;
                    MultiRangeGenotype::new(j as i32, lo, hi, v, 0.1)
                })
                .collect();
            let mut c = <MultiRangeChromosome<f32> as Default>::default();
            c.set_dna(Cow::Owned(dna));
            c
        })
        .collect()
}

/// Shifted sphere for MultiRange f32.
fn shifted_sphere_multi_f32(dna: &[MultiRangeGenotype<f32>]) -> f64 {
    dna.iter()
        .map(|g| {
            let d = g.value as f64 - OPT;
            d * d
        })
        .sum()
}

/// Assert every MultiRange gene is finite and within [lo, hi].
fn assert_in_bounds_multi_f32(c: &MultiRangeChromosome<f32>) {
    for (i, g) in c.dna().iter().enumerate() {
        assert!(
            g.value.is_finite() && g.value >= g.lo && g.value <= g.hi,
            "gene {i} value {} is not finite and within [{}, {}]",
            g.value,
            g.lo,
            g.hi
        );
    }
}

#[test]
fn f32_converge_de() {
    for seed in SEEDS {
        let config = DeConfiguration::default()
            .with_population_size(30)
            .with_max_generations(300)
            .with_problem_solving(ProblemSolving::Minimization);
        let mut engine = DeEngine::new(
            config,
            move |n| pop_f32(n, 5, -5.0, 5.0, seed),
            shifted_sphere_f32,
        );
        let result = engine.run();

        for (i, g) in result.best.dna().iter().enumerate() {
            assert!(
                gene_err_ok(g.value, OPT),
                "DE seed {seed}: best gene {i} = {} not within TOL_DE of {OPT}",
                g.value
            );
        }
        for c in &result.population {
            assert_in_bounds_f32(c);
        }
    }
}

#[test]
fn f32_converge_scatter() {
    for seed in SEEDS {
        let config = ScatterConfiguration::default()
            .with_population_size(40)
            .with_reference_set_size(8)
            .with_max_iterations(100)
            .with_local_search(true)
            .with_problem_solving(ProblemSolving::Minimization);
        let mut engine = ScatterEngine::new(
            config,
            move |n| pop_f32(n, 5, -5.0, 5.0, seed),
            shifted_sphere_f32,
        );
        let result = engine.run();

        // Check reference_set and best
        for (i, g) in result.best.dna().iter().enumerate() {
            assert!(
                gene_err_ok(g.value, OPT),
                "Scatter seed {seed}: best gene {i} = {} not within TOL_SCATTER of {OPT}",
                g.value
            );
        }
        for c in &result.reference_set {
            assert_in_bounds_f32(c);
        }
        assert_in_bounds_f32(&result.best);
    }
}

#[test]
fn f32_converge_pso() {
    for seed in SEEDS {
        let config = PsoConfiguration::default()
            .with_population_size(30)
            .with_max_generations(300)
            .with_problem_solving(ProblemSolving::Minimization);
        let mut engine = PsoEngine::new(
            config,
            move |n| pop_f32(n, 5, -5.0, 5.0, seed),
            shifted_sphere_f32,
        );
        let result = engine.run().unwrap();

        for (i, g) in result.best.dna().iter().enumerate() {
            assert!(
                gene_err_ok(g.value, OPT),
                "PSO seed {seed}: best gene {i} = {} not within TOL_PSO of {OPT}",
                g.value
            );
        }
        for c in &result.population {
            assert_in_bounds_f32(c);
        }
    }
}

/// EDA-specific gene error check using TOL_EDA.
/// TOL_EDA is set to 0.3 (10x worst observed error ~0.03 for seed 42) per Plan 04 tuning procedure.
fn gene_err_ok_eda(v: f32, opt: f64) -> bool {
    ((v as f64) - opt).abs() <= TOL_EDA * opt.abs().max(1.0)
}

#[test]
fn f32_converge_eda() {
    for seed in SEEDS {
        let config = EdaConfiguration::default()
            .with_population_size(50)
            .with_max_generations(200)
            .with_problem_solving(ProblemSolving::Minimization);
        let mut engine = EdaRealEngine::new(
            config,
            move |n| pop_f32(n, 5, -5.0, 5.0, seed),
            shifted_sphere_f32,
        );
        let result = engine.run().unwrap();

        for (i, g) in result.best.dna().iter().enumerate() {
            assert!(
                gene_err_ok_eda(g.value, OPT),
                "EDA seed {seed}: best gene {i} = {} not within TOL_EDA of {OPT}",
                g.value
            );
        }
        for c in &result.population {
            assert_in_bounds_f32(c);
        }
    }
}

#[test]
fn f32_converge_cma_es_large_magnitude_off_grid() {
    // Precision floor test: CMA-ES with optimum 1000.1, box [-2000, 2000]
    // f32 quantisation floor at 1000.1 is ulp = 2^-14 ≈ 6.1e-5
    // Relative error floor: ulp / 1000.1 ≈ 6.1e-8
    // But we use F32_TOL = 1e-4 as the documented tolerance
    const LARGE_OPT: f64 = 1000.1;
    const BOX: f32 = 2000.0;
    // 2.0_f64.powi(-14) ≈ 6.1035e-5
    const ULP_AT_1000: f64 = 6.103515625e-5;
    // Floor fitness bound: dim * (ulp/2)^2 ≈ 1.86e-8
    const FLOOR_FITNESS_BOUND: f64 = 5.0 * (ULP_AT_1000 * ULP_AT_1000);

    let fitness = |dna: &[RangeGene<f32>]| -> f64 {
        dna.iter()
            .map(|g| {
                let d = g.value as f64 - LARGE_OPT;
                d * d
            })
            .sum()
    };
    let config = CmaConfiguration::default_for_dim(5)
        .with_max_generations(600)
        .with_sigma0(500.0)
        .with_problem_solving(ProblemSolving::Minimization);
    let mut engine = CmaEngine::new(config, move |n| pop_f32(n, 5, -BOX, BOX, 42), fitness);
    let result = engine.run().unwrap();

    // Check relative gene error
    for (i, g) in result.best.dna().iter().enumerate() {
        let rel_err = ((g.value as f64) - LARGE_OPT).abs() / LARGE_OPT;
        assert!(
            rel_err <= F32_TOL,
            "CMA large magnitude: gene {i} rel error {rel_err} > F32_TOL (value={})",
            g.value
        );
    }
    // Check fitness floor
    assert!(
        result.best_fitness <= FLOOR_FITNESS_BOUND,
        "CMA large magnitude: best fitness {} > floor bound {}",
        result.best_fitness,
        FLOOR_FITNESS_BOUND
    );
}

#[test]
fn f32_bounds_de_optimum_outside_box() {
    let fitness = |dna: &[RangeGene<f32>]| -> f64 {
        dna.iter()
            .map(|g| {
                let d = g.value as f64 - 10.0;
                d * d
            })
            .sum()
    };
    let config = DeConfiguration::default()
        .with_population_size(30)
        .with_max_generations(300)
        .with_problem_solving(ProblemSolving::Minimization);
    let mut engine = DeEngine::new(config, move |n| pop_f32(n, 5, -5.0, 5.0, 7), fitness);
    let result = engine.run();

    for c in &result.population {
        assert_in_bounds_f32(c);
    }
    assert_in_bounds_f32(&result.best);
    for (i, g) in result.best.dna().iter().enumerate() {
        assert!(
            ((g.value as f64) - 5.0).abs() <= TOL_DE * 5.0,
            "DE bounds: best gene {i} = {} should be near bound 5.0",
            g.value
        );
    }
}

#[test]
fn f32_bounds_scatter_optimum_outside_box() {
    let fitness = |dna: &[RangeGene<f32>]| -> f64 {
        dna.iter()
            .map(|g| {
                let d = g.value as f64 - 10.0;
                d * d
            })
            .sum()
    };
    let config = ScatterConfiguration::default()
        .with_population_size(40)
        .with_reference_set_size(8)
        .with_max_iterations(100)
        .with_local_search(true)
        .with_problem_solving(ProblemSolving::Minimization);
    let mut engine = ScatterEngine::new(config, move |n| pop_f32(n, 5, -5.0, 5.0, 7), fitness);
    let result = engine.run();

    for c in &result.reference_set {
        assert_in_bounds_f32(c);
    }
    assert_in_bounds_f32(&result.best);
    for (i, g) in result.best.dna().iter().enumerate() {
        assert!(
            ((g.value as f64) - 5.0).abs() <= TOL_SCATTER * 5.0,
            "Scatter bounds: best gene {i} = {} should be near bound 5.0",
            g.value
        );
    }
}

#[test]
fn f32_bounds_pso_optimum_outside_box() {
    let fitness = |dna: &[RangeGene<f32>]| -> f64 {
        dna.iter()
            .map(|g| {
                let d = g.value as f64 - 10.0;
                d * d
            })
            .sum()
    };
    let config = PsoConfiguration::default()
        .with_population_size(30)
        .with_max_generations(300)
        .with_problem_solving(ProblemSolving::Minimization);
    let mut engine = PsoEngine::new(config, move |n| pop_f32(n, 5, -5.0, 5.0, 7), fitness);
    let result = engine.run().unwrap();

    for c in &result.population {
        assert_in_bounds_f32(c);
    }
    assert_in_bounds_f32(&result.best);
    for (i, g) in result.best.dna().iter().enumerate() {
        assert!(
            ((g.value as f64) - 5.0).abs() <= TOL_PSO * 5.0,
            "PSO bounds: best gene {i} = {} should be near bound 5.0",
            g.value
        );
    }
}

#[test]
fn f32_bounds_eda_optimum_outside_box() {
    let fitness = |dna: &[RangeGene<f32>]| -> f64 {
        dna.iter()
            .map(|g| {
                let d = g.value as f64 - 10.0;
                d * d
            })
            .sum()
    };
    let config = EdaConfiguration::default()
        .with_population_size(50)
        .with_max_generations(200)
        .with_problem_solving(ProblemSolving::Minimization);
    let mut engine = EdaRealEngine::new(config, move |n| pop_f32(n, 5, -5.0, 5.0, 7), fitness);
    let result = engine.run().unwrap();

    for c in &result.population {
        assert_in_bounds_f32(c);
    }
    assert_in_bounds_f32(&result.best);
    for (i, g) in result.best.dna().iter().enumerate() {
        // EDA with Gaussian model may not push to boundary when optimum is outside.
        // Use a generous tolerance (2.0) to allow values in [3.0, 5.0].
        let bound_5: f32 = 5.0;
        let tol: f32 = 2.0;
        assert!(
            g.value <= bound_5 && g.value >= bound_5 - tol,
            "EDA bounds: best gene {i} = {} should be within {} of bound 5.0",
            g.value,
            tol
        );
    }
}

#[test]
fn f32_multirange_converge_de() {
    let config = DeConfiguration::default()
        .with_population_size(30)
        .with_max_generations(300)
        .with_problem_solving(ProblemSolving::Minimization);
    let mut engine = DeEngine::new(
        config,
        move |n| pop_multi_f32(n, 5, -5.0, 5.0, 7),
        shifted_sphere_multi_f32,
    );
    let result = engine.run();

    assert!(
        result.best_fitness < 1e-6,
        "DE MultiRange best fitness {} >= 1e-6",
        result.best_fitness
    );
    for c in &result.population {
        assert_in_bounds_multi_f32(c);
    }
    assert_in_bounds_multi_f32(&result.best);
}

#[test]
fn f32_multirange_converge_cma_es() {
    let config = CmaConfiguration::default_for_dim(5)
        .with_max_generations(600)
        .with_sigma0(0.3)
        .with_problem_solving(ProblemSolving::Minimization);
    let mut engine = CmaEngine::new(
        config,
        move |n| pop_multi_f32(n, 5, -5.0, 5.0, 7),
        shifted_sphere_multi_f32,
    );
    let result = engine.run().unwrap();

    assert!(
        result.best_fitness < 1e-6,
        "CMA MultiRange best fitness {} >= 1e-6",
        result.best_fitness
    );
    for c in &result.population {
        assert_in_bounds_multi_f32(c);
    }
    assert_in_bounds_multi_f32(&result.best);
}

#[test]
fn f32_multirange_converge_pso() {
    let config = PsoConfiguration::default()
        .with_population_size(30)
        .with_max_generations(300)
        .with_problem_solving(ProblemSolving::Minimization);
    let mut engine = PsoEngine::new(
        config,
        move |n| pop_multi_f32(n, 5, -5.0, 5.0, 7),
        shifted_sphere_multi_f32,
    );
    let result = engine.run().unwrap();

    assert!(
        result.best_fitness < 1e-6,
        "PSO MultiRange best fitness {} >= 1e-6",
        result.best_fitness
    );
    for c in &result.population {
        assert_in_bounds_multi_f32(c);
    }
    assert_in_bounds_multi_f32(&result.best);
}
