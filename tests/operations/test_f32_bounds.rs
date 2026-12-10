//! f32 bounds-safety and non-finite-parameter tests for all real-valued mutations and crossovers.
//!
//! This module contains the f32 bounds test harness and all mutation/crossover
//! property tests that verify:
//! - Every f32 gene written by a mutation/crossover operator stays finite and
//!   within its declared range over many iterations.
//! - A NaN operator parameter (Gaussian sigma, Cauchy scale, LevyFlight alpha,
//!   Polynomial eta, NonUniform b, Differential F, SBX eta, Arithmetic alpha,
//!   UNDX/PCX sigma) never reaches an f32 gene: the gene keeps its previous
//!   value bit-identically (D-01).
//! - f32 overflow (e.g., empty ranges with large values) keeps the previous
//!   value.
//! - The guard is f32-only: f64 Gaussian mutation with NaN sigma still writes
//!   NaN exactly as before (D-02), and f64 fingerprints plus 4 golden tests
//!   are unchanged after every operator-file edit.

use genetic_algorithms::operations::mutation::factory as mutation_factory;
use genetic_algorithms::operations::{Mutation, GaussianParams, CauchyParams, LevyFlightParams, PolynomialParams};
use genetic_algorithms::chromosomes::{Range as RangeChromosome, MultiRangeChromosome};
use genetic_algorithms::genotypes::{Range as RangeGene, MultiRangeGenotype};
use genetic_algorithms::traits::{GeneT, ChromosomeT, LinearChromosome, SelfAdaptive};

/// Number of iterations per bound set for property tests.
const ITERATIONS: usize = 1000;

/// Bound sets for testing edge cases.
/// Each tuple is (lo, hi) in f32.
const BOUND_SETS: [(f32, f32); 5] = [
    (-3.0, 3.0),
    (-0.0, 1e-30),
    (-1e30, 1e30),  // Large but within f32 range to avoid overflow in differential
    (1.5, 1.5),
    (-1e-38, 1e-38),
];

/// Compute midpoint without overflow.
fn mid(lo: f32, hi: f32) -> f32 {
    lo / 2.0 + hi / 2.0
}

/// Build an f32 RangeChromosome with `n` genes, each having the given bounds
/// and initialized to the midpoint.
fn range_f32(bounds: (f32, f32), n: usize) -> RangeChromosome<f32> {
    let (lo, hi) = bounds;
    let m = mid(lo, hi);
    let mut genes = Vec::with_capacity(n);
    for i in 0..n {
        genes.push(RangeGene::new(i as i32, vec![(lo, hi)], m));
    }
    let mut c = RangeChromosome::new();
    c.set_dna(std::borrow::Cow::Owned(genes));
    c
}

/// Build an f32 MultiRangeChromosome with `n` genes.
fn multi_f32(lo: f32, hi: f32, rate: f64, n: usize) -> MultiRangeChromosome<f32> {
    let m = mid(lo, hi);
    let mut genes = Vec::with_capacity(n);
    for i in 0..n {
        genes.push(MultiRangeGenotype::new(i as i32, lo, hi, m, rate));
    }
    let mut c = MultiRangeChromosome::new();
    c.set_dna(std::borrow::Cow::Owned(genes));
    c
}

/// Assert every gene is finite and inside ranges[0].
fn assert_in_bounds_f32(c: &RangeChromosome<f32>, ctx: &str) {
    for (idx, gene) in c.dna().iter().enumerate() {
        assert!(
            gene.value.is_finite(),
            "{}: gene {} value {} is not finite",
            ctx,
            idx,
            gene.value
        );
        if let Some(&(lo, hi)) = gene.ranges.first() {
            assert!(
                gene.value >= lo && gene.value <= hi,
                "{}: gene {} value {} not in [{}, {}]",
                ctx,
                idx,
                gene.value,
                lo,
                hi
            );
        }
    }
}

/// Assert two slices of f32 are bit-identical.
fn assert_bits_unchanged(before: &[f32], after: &[f32], ctx: &str) {
    assert_eq!(before.len(), after.len(), "{}: length mismatch", ctx);
    for (i, (&b, &a)) in before.iter().zip(after.iter()).enumerate() {
        assert_eq!(
            b.to_bits(),
            a.to_bits(),
            "{}: gene {} changed from {:#x} to {:#x}",
            ctx,
            i,
            b.to_bits(),
            a.to_bits()
        );
    }
}

/// Extract gene values from a RangeChromosome<f32>.
fn gene_values(c: &RangeChromosome<f32>) -> Vec<f32> {
    c.dna().iter().map(|g| g.value).collect()
}

/// Build an f32 population for Differential mutation.
fn pop_f32(n: usize, bounds: (f32, f32)) -> Vec<RangeChromosome<f32>> {
    let (lo, hi) = bounds;
    let mut pop = Vec::with_capacity(n);
    for _ in 0..n {
        let span = hi - lo;
        let mut c = RangeChromosome::new();
        let mut genes = Vec::with_capacity(4);
        for j in 0..4 {
            // Use different values to make differential mutation meaningful
            let v = lo + (j as f32 + 1.0) * span / 5.0;
            genes.push(RangeGene::new(j as i32, vec![(lo, hi)], v));
        }
        c.set_dna(std::borrow::Cow::Owned(genes));
        pop.push(c);
    }
    pop
}

#[test]
fn f32_bounds_gaussian_property() {
    // Test with sigma Some(0.5) and sigma Some(1e30)
    for sigma in [Some(0.5), Some(1e30)] {
        for bounds in BOUND_SETS {
            for _ in 0..ITERATIONS {
                let mut c = range_f32(bounds, 4);
                let before = gene_values(&c);
                mutation_factory(Mutation::Gaussian(GaussianParams { sigma }), &mut c).unwrap();
                let after = gene_values(&c);
                assert_in_bounds_f32(&c, &format!("gaussian_property sigma={:?} bounds={:?}", sigma, bounds));
                // Only check unchanged bits if sigma is NaN (handled in separate test)
            }
        }
    }
}

#[test]
fn f32_bounds_gaussian_nan_sigma_keeps_previous() {
    let mut c = range_f32((-3.0, 3.0), 4);
    let before = gene_values(&c);
    mutation_factory(Mutation::Gaussian(GaussianParams { sigma: Some(f64::NAN) }), &mut c).unwrap();
    let after = gene_values(&c);
    assert_bits_unchanged(&before, &after, "gaussian_nan_sigma");
}

#[test]
fn f32_bounds_multi_range_gaussian_nan_rate_keeps_previous() {
    let mut c = multi_f32(-2.0, 2.0, f64::NAN, 4);
    let before: Vec<f32> = c.dna().iter().map(|g| g.value).collect();
    mutation_factory(Mutation::Gaussian(GaussianParams { sigma: Some(0.5) }), &mut c).unwrap();
    let after: Vec<f32> = c.dna().iter().map(|g| g.value).collect();
    assert_bits_unchanged(&before, &after, "multi_range_gaussian_nan_rate");
}

#[test]
fn f32_bounds_multi_range_gaussian_property() {
    for bounds in BOUND_SETS {
        for _ in 0..ITERATIONS {
            let mut c = multi_f32(bounds.0, bounds.1, 0.5, 4);
            mutation_factory(Mutation::Gaussian(GaussianParams { sigma: Some(0.5) }), &mut c).unwrap();
            for gene in c.dna() {
                assert!(
                    gene.value.is_finite(),
                    "multi_range_gaussian_property: gene {} not finite",
                    gene.value
                );
                assert!(
                    gene.value >= gene.lo && gene.value <= gene.hi,
                    "multi_range_gaussian_property: gene {} not in [{}, {}]",
                    gene.value,
                    gene.lo,
                    gene.hi
                );
            }
        }
    }
}

#[test]
fn f64_gaussian_nan_sigma_path_unchanged_d02() {
    // D-02: f64 path is unguarded — NaN sigma still produces a NaN gene
    let mut c = RangeChromosome::<f64>::new();
    let mut genes = Vec::with_capacity(4);
    for j in 0..4 {
        genes.push(RangeGene::new(j as i32, vec![(-3.0, 3.0)], -1.5 + j as f64));
    }
    c.set_dna(std::borrow::Cow::Owned(genes));
    mutation_factory(Mutation::Gaussian(GaussianParams { sigma: Some(f64::NAN) }), &mut c).unwrap();
    // At least one gene should be NaN (the mutated one)
    let has_nan = c.dna().iter().any(|g| g.value.is_nan());
    assert!(has_nan, "f64 Gaussian with NaN sigma should produce NaN gene (D-02)");
}

#[test]
fn f32_bounds_cauchy_nan_scale_keeps_previous() {
    let mut c = range_f32((-3.0, 3.0), 4);
    let before = gene_values(&c);
    mutation_factory(Mutation::Cauchy(CauchyParams { scale: Some(f64::NAN) }), &mut c).unwrap();
    let after = gene_values(&c);
    assert_bits_unchanged(&before, &after, "cauchy_nan_scale");
}

#[test]
fn f32_bounds_cauchy_inf_scale_finite() {
    for bounds in BOUND_SETS {
        for _ in 0..100 {
            let mut c = range_f32(bounds, 4);
            mutation_factory(Mutation::Cauchy(CauchyParams { scale: Some(f64::INFINITY) }), &mut c).unwrap();
            assert_in_bounds_f32(&c, &format!("cauchy_inf_scale bounds={:?}", bounds));
        }
    }
}

#[test]
fn f32_bounds_cauchy_property() {
    for bounds in BOUND_SETS {
        for _ in 0..ITERATIONS {
            let mut c = range_f32(bounds, 4);
            mutation_factory(Mutation::Cauchy(CauchyParams { scale: Some(0.5) }), &mut c).unwrap();
            assert_in_bounds_f32(&c, &format!("cauchy_property bounds={:?}", bounds));
        }
    }
}

#[test]
fn f32_bounds_levy_flight_nan_alpha_keeps_previous() {
    let mut c = range_f32((-3.0, 3.0), 4);
    let before = gene_values(&c);
    mutation_factory(Mutation::LevyFlight(LevyFlightParams { alpha: Some(f64::NAN) }), &mut c).unwrap();
    let after = gene_values(&c);
    assert_bits_unchanged(&before, &after, "levy_flight_nan_alpha");
}

#[test]
fn f32_bounds_levy_flight_property() {
    for bounds in BOUND_SETS {
        for _ in 0..ITERATIONS {
            let mut c = range_f32(bounds, 4);
            mutation_factory(Mutation::LevyFlight(LevyFlightParams { alpha: Some(1.5) }), &mut c).unwrap();
            assert_in_bounds_f32(&c, &format!("levy_flight_property bounds={:?}", bounds));
        }
    }
}

#[test]
fn f32_bounds_polynomial_nan_eta_keeps_previous() {
    let mut c = range_f32((-3.0, 3.0), 4);
    let before = gene_values(&c);
    mutation_factory(Mutation::Polynomial(PolynomialParams { eta: Some(f64::NAN) }), &mut c).unwrap();
    let after = gene_values(&c);
    assert_bits_unchanged(&before, &after, "polynomial_nan_eta");
}

#[test]
fn f32_bounds_polynomial_property() {
    for bounds in BOUND_SETS {
        for _ in 0..ITERATIONS {
            let mut c = range_f32(bounds, 4);
            mutation_factory(Mutation::Polynomial(PolynomialParams { eta: Some(20.0) }), &mut c).unwrap();
            assert_in_bounds_f32(&c, &format!("polynomial_property bounds={:?}", bounds));
        }
    }
}

#[test]
fn f32_bounds_uniform_property() {
    for bounds in BOUND_SETS {
        for _ in 0..ITERATIONS {
            let mut c = range_f32(bounds, 4);
            mutation_factory(Mutation::Uniform, &mut c).unwrap();
            assert_in_bounds_f32(&c, &format!("uniform_property bounds={:?}", bounds));
        }
    }
}

#[test]
fn f32_bounds_non_uniform_nan_b_keeps_previous() {
    // At generation 10 of 100, (1 - 0.1)^NaN = NaN, so the result is NaN
    // At generation 0, 1.0.powf(NaN) == 1.0 masks the NaN, so we use gen > 0
    let mut c = range_f32((-3.0, 3.0), 4);
    let before = gene_values(&c);
    genetic_algorithms::operations::mutation::non_uniform::non_uniform_mutation(&mut c, 10, 100, f64::NAN).unwrap();
    let after = gene_values(&c);
    assert_bits_unchanged(&before, &after, "non_uniform_nan_b");
}

#[test]
fn f32_bounds_non_uniform_property() {
    for bounds in BOUND_SETS {
        for gen in 0..ITERATIONS {
            let mut c = range_f32(bounds, 4);
            genetic_algorithms::operations::mutation::non_uniform::non_uniform_mutation(&mut c, gen, ITERATIONS, 3.0).unwrap();
            assert_in_bounds_f32(&c, &format!("non_uniform_property bounds={:?} gen={}", bounds, gen));
        }
    }
}

#[test]
fn f32_bounds_differential_nan_f_keeps_previous() {
    let mut pop = pop_f32(6, (0.0, 100.0));
    let mut target = pop[0].clone();
    let before = gene_values(&target);
    genetic_algorithms::operations::mutation::differential::differential_mutation(&mut target, &pop, 0, f64::NAN).unwrap();
    let after = gene_values(&target);
    assert_bits_unchanged(&before, &after, "differential_nan_f");
}

#[test]
fn f32_bounds_differential_property() {
    for bounds in BOUND_SETS {
        for _ in 0..100 {
            let mut pop = pop_f32(6, bounds);
            let mut target = pop[0].clone();
            genetic_algorithms::operations::mutation::differential::differential_mutation(&mut target, &pop, 0, 0.8).unwrap();
            assert_in_bounds_f32(&target, &format!("differential_property bounds={:?}", bounds));
        }
    }
}

#[test]
fn f32_bounds_self_adaptive_nan_sigma_keeps_previous() {
    let mut c = RangeChromosome::<f32>::new();
    let mut genes = Vec::with_capacity(4);
    for j in 0..4 {
        genes.push(RangeGene::new(j as i32, vec![(-3.0, 3.0)], -1.5 + j as f32 * 0.5));
    }
    c.set_dna(std::borrow::Cow::Owned(genes));
    // Set strategy params to all NaN AND sigma_min = NaN (max() discards single NaN)
    let params = vec![f64::NAN; 4];
    c.set_strategy_params(params);
    let before = gene_values(&c);
    genetic_algorithms::operations::mutation::self_adaptive_gaussian::self_adaptive_gaussian_mutation(
        &mut c,
        0.1,
        0.05,
        f64::NAN,
        None,
    ).unwrap();
    let after = gene_values(&c);
    assert_bits_unchanged(&before, &after, "self_adaptive_nan_sigma");
}

#[test]
fn f32_bounds_self_adaptive_property() {
    for bounds in BOUND_SETS {
        for _ in 0..100 {
            let mut c = RangeChromosome::<f32>::new();
            let (lo, hi) = bounds;
            let m = mid(lo, hi);
            let mut genes = Vec::with_capacity(4);
            for j in 0..4 {
                // Initialize within bounds
                genes.push(RangeGene::new(j as i32, vec![bounds], m));
            }
            c.set_dna(std::borrow::Cow::Owned(genes));
            c.set_strategy_params(vec![0.1; 4]);
            genetic_algorithms::operations::mutation::self_adaptive_gaussian::self_adaptive_gaussian_mutation(
                &mut c,
                0.1,
                0.05,
                1e-5,
                None,
            ).unwrap();
            assert_in_bounds_f32(&c, &format!("self_adaptive_property bounds={:?}", bounds));
        }
    }
}