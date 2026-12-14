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

use genetic_algorithms::chromosomes::{MultiRangeChromosome, Range as RangeChromosome};
use genetic_algorithms::configuration::CrossoverConfiguration;
use genetic_algorithms::genotypes::{MultiRangeGenotype, Range as RangeGene};
use genetic_algorithms::operations::crossover::factory as crossover_factory;
use genetic_algorithms::operations::crossover::factory_multi_parent_dispatch;
use genetic_algorithms::operations::mutation::factory as mutation_factory;
use genetic_algorithms::operations::{
    CauchyParams, Crossover, GaussianParams, LevyFlightParams, Mutation, PolynomialParams,
};
use genetic_algorithms::traits::{LinearChromosome, SelfAdaptive};

/// Number of iterations per bound set for property tests.
const ITERATIONS: usize = 1000;

/// Bound sets for testing edge cases.
/// Each tuple is (lo, hi) in f32.
const BOUND_SETS: [(f32, f32); 5] = [
    (-3.0, 3.0),
    (-0.0, 1e-30),
    (-1e30, 1e30), // Large but within f32 range to avoid overflow in differential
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
                mutation_factory(Mutation::Gaussian(GaussianParams { sigma }), &mut c).unwrap();
                assert_in_bounds_f32(
                    &c,
                    &format!("gaussian_property sigma={:?} bounds={:?}", sigma, bounds),
                );
                // Only check unchanged bits if sigma is NaN (handled in separate test)
            }
        }
    }
}

#[test]
fn f32_bounds_gaussian_nan_sigma_keeps_previous() {
    let mut c = range_f32((-3.0, 3.0), 4);
    let before = gene_values(&c);
    mutation_factory(
        Mutation::Gaussian(GaussianParams {
            sigma: Some(f64::NAN),
        }),
        &mut c,
    )
    .unwrap();
    let after = gene_values(&c);
    assert_bits_unchanged(&before, &after, "gaussian_nan_sigma");
}

#[test]
fn f32_bounds_multi_range_gaussian_nan_rate_keeps_previous() {
    let mut c = multi_f32(-2.0, 2.0, f64::NAN, 4);
    let before: Vec<f32> = c.dna().iter().map(|g| g.value).collect();
    mutation_factory(
        Mutation::Gaussian(GaussianParams { sigma: Some(0.5) }),
        &mut c,
    )
    .unwrap();
    let after: Vec<f32> = c.dna().iter().map(|g| g.value).collect();
    assert_bits_unchanged(&before, &after, "multi_range_gaussian_nan_rate");
}

#[test]
fn f32_bounds_multi_range_gaussian_property() {
    for bounds in BOUND_SETS {
        for _ in 0..ITERATIONS {
            let mut c = multi_f32(bounds.0, bounds.1, 0.5, 4);
            mutation_factory(
                Mutation::Gaussian(GaussianParams { sigma: Some(0.5) }),
                &mut c,
            )
            .unwrap();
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
    mutation_factory(
        Mutation::Gaussian(GaussianParams {
            sigma: Some(f64::NAN),
        }),
        &mut c,
    )
    .unwrap();
    // At least one gene should be NaN (the mutated one)
    let has_nan = c.dna().iter().any(|g| g.value.is_nan());
    assert!(
        has_nan,
        "f64 Gaussian with NaN sigma should produce NaN gene (D-02)"
    );
}

#[test]
fn f32_bounds_cauchy_nan_scale_keeps_previous() {
    let mut c = range_f32((-3.0, 3.0), 4);
    let before = gene_values(&c);
    mutation_factory(
        Mutation::Cauchy(CauchyParams {
            scale: Some(f64::NAN),
        }),
        &mut c,
    )
    .unwrap();
    let after = gene_values(&c);
    assert_bits_unchanged(&before, &after, "cauchy_nan_scale");
}

#[test]
fn f32_bounds_cauchy_inf_scale_finite() {
    for bounds in BOUND_SETS {
        for _ in 0..100 {
            let mut c = range_f32(bounds, 4);
            mutation_factory(
                Mutation::Cauchy(CauchyParams {
                    scale: Some(f64::INFINITY),
                }),
                &mut c,
            )
            .unwrap();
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
    mutation_factory(
        Mutation::LevyFlight(LevyFlightParams {
            alpha: Some(f64::NAN),
        }),
        &mut c,
    )
    .unwrap();
    let after = gene_values(&c);
    assert_bits_unchanged(&before, &after, "levy_flight_nan_alpha");
}

#[test]
fn f32_bounds_levy_flight_property() {
    for bounds in BOUND_SETS {
        for _ in 0..ITERATIONS {
            let mut c = range_f32(bounds, 4);
            mutation_factory(
                Mutation::LevyFlight(LevyFlightParams { alpha: Some(1.5) }),
                &mut c,
            )
            .unwrap();
            assert_in_bounds_f32(&c, &format!("levy_flight_property bounds={:?}", bounds));
        }
    }
}

#[test]
fn f32_bounds_polynomial_nan_eta_keeps_previous() {
    let mut c = range_f32((-3.0, 3.0), 4);
    let before = gene_values(&c);
    mutation_factory(
        Mutation::Polynomial(PolynomialParams {
            eta: Some(f64::NAN),
        }),
        &mut c,
    )
    .unwrap();
    let after = gene_values(&c);
    assert_bits_unchanged(&before, &after, "polynomial_nan_eta");
}

#[test]
fn f32_bounds_polynomial_property() {
    for bounds in BOUND_SETS {
        for _ in 0..ITERATIONS {
            let mut c = range_f32(bounds, 4);
            mutation_factory(
                Mutation::Polynomial(PolynomialParams { eta: Some(20.0) }),
                &mut c,
            )
            .unwrap();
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
    genetic_algorithms::operations::mutation::non_uniform::non_uniform_mutation(
        &mut c,
        10,
        100,
        f64::NAN,
    )
    .unwrap();
    let after = gene_values(&c);
    assert_bits_unchanged(&before, &after, "non_uniform_nan_b");
}

#[test]
fn f32_bounds_non_uniform_property() {
    for bounds in BOUND_SETS {
        for gen in 0..ITERATIONS {
            let mut c = range_f32(bounds, 4);
            genetic_algorithms::operations::mutation::non_uniform::non_uniform_mutation(
                &mut c, gen, ITERATIONS, 3.0,
            )
            .unwrap();
            assert_in_bounds_f32(
                &c,
                &format!("non_uniform_property bounds={:?} gen={}", bounds, gen),
            );
        }
    }
}

#[test]
fn f32_bounds_differential_nan_f_keeps_previous() {
    let pop = pop_f32(6, (0.0, 100.0));
    let mut target = pop[0].clone();
    let before = gene_values(&target);
    genetic_algorithms::operations::mutation::differential::differential_mutation(
        &mut target,
        &pop,
        0,
        f64::NAN,
    )
    .unwrap();
    let after = gene_values(&target);
    assert_bits_unchanged(&before, &after, "differential_nan_f");
}

#[test]
fn f32_bounds_differential_property() {
    for bounds in BOUND_SETS {
        for _ in 0..100 {
            let pop = pop_f32(6, bounds);
            let mut target = pop[0].clone();
            genetic_algorithms::operations::mutation::differential::differential_mutation(
                &mut target,
                &pop,
                0,
                0.8,
            )
            .unwrap();
            assert_in_bounds_f32(
                &target,
                &format!("differential_property bounds={:?}", bounds),
            );
        }
    }
}

#[test]
fn f32_bounds_self_adaptive_nan_sigma_keeps_previous() {
    let mut c = RangeChromosome::<f32>::new();
    let mut genes = Vec::with_capacity(4);
    for j in 0..4 {
        genes.push(RangeGene::new(
            j as i32,
            vec![(-3.0, 3.0)],
            -1.5 + j as f32 * 0.5,
        ));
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

// ========================================================================
// CROSSOVER TESTS
// ========================================================================

/// Build two f32 RangeChromosome parents with distinct values.
fn build_parents_f32(bounds: (f32, f32)) -> (RangeChromosome<f32>, RangeChromosome<f32>) {
    let (lo, hi) = bounds;
    let span = hi - lo;
    let mut c1 = RangeChromosome::<f32>::new();
    let mut c2 = RangeChromosome::<f32>::new();
    let mut genes1 = Vec::with_capacity(4);
    let mut genes2 = Vec::with_capacity(4);
    for j in 0..4 {
        // c1 values at 1/5, 2/5, 3/5, 4/5 of span
        let v1 = lo + (j as f32 + 1.0) * span / 5.0;
        // c2 values at 4/5, 3/5, 2/5, 1/5 of span (reversed)
        let v2 = lo + (4 - j) as f32 * span / 5.0;
        genes1.push(RangeGene::new(j as i32, vec![(lo, hi)], v1));
        genes2.push(RangeGene::new(j as i32, vec![(lo, hi)], v2));
    }
    c1.set_dna(std::borrow::Cow::Owned(genes1));
    c2.set_dna(std::borrow::Cow::Owned(genes2));
    (c1, c2)
}

/// Build three f32 RangeChromosome parents for multi-parent crossovers.
fn build_three_parents_f32(
    bounds: (f32, f32),
) -> (
    RangeChromosome<f32>,
    RangeChromosome<f32>,
    RangeChromosome<f32>,
) {
    let (lo, hi) = bounds;
    let span = hi - lo;
    let mut c1 = RangeChromosome::<f32>::new();
    let mut c2 = RangeChromosome::<f32>::new();
    let mut c3 = RangeChromosome::<f32>::new();
    let mut genes1 = Vec::with_capacity(4);
    let mut genes2 = Vec::with_capacity(4);
    let mut genes3 = Vec::with_capacity(4);
    for j in 0..4 {
        let v1 = lo + (j as f32 + 1.0) * span / 5.0;
        let v2 = lo + (4 - j) as f32 * span / 5.0;
        let v3 = lo + (j as f32 + 0.5) * span / 5.0;
        genes1.push(RangeGene::new(j as i32, vec![(lo, hi)], v1));
        genes2.push(RangeGene::new(j as i32, vec![(lo, hi)], v2));
        genes3.push(RangeGene::new(j as i32, vec![(lo, hi)], v3));
    }
    c1.set_dna(std::borrow::Cow::Owned(genes1));
    c2.set_dna(std::borrow::Cow::Owned(genes2));
    c3.set_dna(std::borrow::Cow::Owned(genes3));
    (c1, c2, c3)
}

/// Assert every child gene is finite and in bounds.
fn assert_children_in_bounds_f32(children: &[RangeChromosome<f32>], ctx: &str) {
    for (child_idx, child) in children.iter().enumerate() {
        for (gene_idx, gene) in child.dna().iter().enumerate() {
            assert!(
                gene.value.is_finite(),
                "{}: child {} gene {} value {} is not finite",
                ctx,
                child_idx,
                gene_idx,
                gene.value
            );
            if let Some(&(lo, hi)) = gene.ranges.first() {
                assert!(
                    gene.value >= lo && gene.value <= hi,
                    "{}: child {} gene {} value {} not in [{}, {}]",
                    ctx,
                    child_idx,
                    gene_idx,
                    gene.value,
                    lo,
                    hi
                );
            }
        }
    }
}

/// Assert child genes are bit-identical to parent genes.
fn assert_children_keep_parent(
    child: &RangeChromosome<f32>,
    parent: &RangeChromosome<f32>,
    ctx: &str,
) {
    assert_eq!(
        child.dna().len(),
        parent.dna().len(),
        "{}: length mismatch",
        ctx
    );
    for (i, (c_gene, p_gene)) in child.dna().iter().zip(parent.dna().iter()).enumerate() {
        assert_eq!(
            c_gene.value.to_bits(),
            p_gene.value.to_bits(),
            "{}: gene {} differs: child {:#x} vs parent {:#x}",
            ctx,
            i,
            c_gene.value.to_bits(),
            p_gene.value.to_bits()
        );
    }
}

#[test]
fn f32_bounds_sbx_nan_eta_keeps_parent() {
    let (p1, p2) = build_parents_f32((-3.0, 3.0));
    for _ in 0..100 {
        let children = crossover_factory(
            &p1,
            &p2,
            CrossoverConfiguration {
                method: Crossover::Sbx,
                sbx_eta: Some(f64::NAN),
                ..Default::default()
            },
        )
        .unwrap();
        assert_children_keep_parent(&children[0], &p1, "sbx_nan_eta child1");
        assert_children_keep_parent(&children[1], &p2, "sbx_nan_eta child2");
    }
}

#[test]
fn f32_bounds_arithmetic_nan_alpha_keeps_parent() {
    let (p1, p2) = build_parents_f32((-3.0, 3.0));
    for _ in 0..100 {
        let children = crossover_factory(
            &p1,
            &p2,
            CrossoverConfiguration {
                method: Crossover::Arithmetic,
                arithmetic_alpha: Some(f64::NAN),
                ..Default::default()
            },
        )
        .unwrap();
        assert_children_keep_parent(&children[0], &p1, "arithmetic_nan_alpha child1");
        assert_children_keep_parent(&children[1], &p2, "arithmetic_nan_alpha child2");
    }
}

#[test]
fn f32_bounds_blend_alpha_nan_alpha_finite() {
    // NaN is masked by the range clamp pre-guard; just verify finite and in bounds
    let (p1, p2) = build_parents_f32((-3.0, 3.0));
    for _ in 0..100 {
        let children = crossover_factory(
            &p1,
            &p2,
            CrossoverConfiguration {
                method: Crossover::BlendAlpha,
                blend_alpha: Some(f64::NAN),
                ..Default::default()
            },
        )
        .unwrap();
        assert_children_in_bounds_f32(&children, "blend_alpha_nan_alpha");
    }
}

#[test]
fn f32_bounds_two_parent_identical_parents() {
    let (p1, _) = build_parents_f32((-3.0, 3.0));
    // Make p2 identical to p1
    let p2 = p1.clone();
    for _ in 0..100 {
        let mut children = crossover_factory(
            &p1,
            &p2,
            CrossoverConfiguration {
                method: Crossover::Sbx,
                sbx_eta: Some(15.0),
                ..Default::default()
            },
        )
        .unwrap();
        assert_children_in_bounds_f32(&children, "identical_parents sbx");
        children = crossover_factory(
            &p1,
            &p2,
            CrossoverConfiguration {
                method: Crossover::Arithmetic,
                arithmetic_alpha: Some(0.3),
                ..Default::default()
            },
        )
        .unwrap();
        assert_children_in_bounds_f32(&children, "identical_parents arithmetic");
        children = crossover_factory(
            &p1,
            &p2,
            CrossoverConfiguration {
                method: Crossover::BlendAlpha,
                blend_alpha: Some(0.5),
                ..Default::default()
            },
        )
        .unwrap();
        assert_children_in_bounds_f32(&children, "identical_parents blend_alpha");
    }
}

#[test]
fn f32_bounds_two_parent_empty_ranges_overflow_finite() {
    // Empty ranges means no clamp, so values can overflow f32
    let mut p1 = RangeChromosome::<f32>::new();
    let mut p2 = RangeChromosome::<f32>::new();
    let mut genes1 = Vec::with_capacity(2);
    let mut genes2 = Vec::with_capacity(2);
    genes1.push(RangeGene::new(0, vec![], f32::MAX / 1.5));
    genes1.push(RangeGene::new(1, vec![], -f32::MAX / 1.5));
    genes2.push(RangeGene::new(0, vec![], -f32::MAX / 1.5));
    genes2.push(RangeGene::new(1, vec![], f32::MAX / 1.5));
    p1.set_dna(std::borrow::Cow::Owned(genes1));
    p2.set_dna(std::borrow::Cow::Owned(genes2));
    for _ in 0..100 {
        let mut children = crossover_factory(
            &p1,
            &p2,
            CrossoverConfiguration {
                method: Crossover::Sbx,
                sbx_eta: Some(15.0),
                ..Default::default()
            },
        )
        .unwrap();
        assert_children_in_bounds_f32(&children, "empty_ranges sbx");
        children = crossover_factory(
            &p1,
            &p2,
            CrossoverConfiguration {
                method: Crossover::Arithmetic,
                arithmetic_alpha: Some(0.3),
                ..Default::default()
            },
        )
        .unwrap();
        assert_children_in_bounds_f32(&children, "empty_ranges arithmetic");
        children = crossover_factory(
            &p1,
            &p2,
            CrossoverConfiguration {
                method: Crossover::BlendAlpha,
                blend_alpha: Some(0.5),
                ..Default::default()
            },
        )
        .unwrap();
        assert_children_in_bounds_f32(&children, "empty_ranges blend_alpha");
    }
}

#[test]
fn f32_bounds_sbx_property() {
    for bounds in BOUND_SETS {
        for _ in 0..ITERATIONS {
            let (p1, p2) = build_parents_f32(bounds);
            let children = crossover_factory(
                &p1,
                &p2,
                CrossoverConfiguration {
                    method: Crossover::Sbx,
                    sbx_eta: Some(15.0),
                    ..Default::default()
                },
            )
            .unwrap();
            assert_children_in_bounds_f32(&children, &format!("sbx_property bounds={:?}", bounds));
        }
    }
}

#[test]
fn f32_bounds_arithmetic_property() {
    for bounds in BOUND_SETS {
        for _ in 0..ITERATIONS {
            let (p1, p2) = build_parents_f32(bounds);
            let children = crossover_factory(
                &p1,
                &p2,
                CrossoverConfiguration {
                    method: Crossover::Arithmetic,
                    arithmetic_alpha: Some(0.3),
                    ..Default::default()
                },
            )
            .unwrap();
            assert_children_in_bounds_f32(
                &children,
                &format!("arithmetic_property bounds={:?}", bounds),
            );
        }
    }
}

#[test]
fn f32_bounds_blend_alpha_property() {
    for bounds in BOUND_SETS {
        for _ in 0..ITERATIONS {
            let (p1, p2) = build_parents_f32(bounds);
            let children = crossover_factory(
                &p1,
                &p2,
                CrossoverConfiguration {
                    method: Crossover::BlendAlpha,
                    blend_alpha: Some(0.5),
                    ..Default::default()
                },
            )
            .unwrap();
            assert_children_in_bounds_f32(
                &children,
                &format!("blend_alpha_property bounds={:?}", bounds),
            );
        }
    }
}

#[test]
fn f32_bounds_undx_nan_sigma_keeps_parent0() {
    let (p1, p2, p3) = build_three_parents_f32((-3.0, 3.0));
    for _ in 0..100 {
        let children = factory_multi_parent_dispatch(
            &[&p1, &p2, &p3],
            CrossoverConfiguration {
                method: Crossover::Undx { num_parents: 3 },
                undx_sigma_xi: Some(f64::NAN),
                ..Default::default()
            },
        )
        .unwrap();
        assert_children_keep_parent(&children[0], &p1, "undx_nan_sigma");
    }
}

#[test]
fn f32_bounds_pcx_nan_sigma_keeps_parent0() {
    let (p1, p2, p3) = build_three_parents_f32((-3.0, 3.0));
    for _ in 0..100 {
        let children = factory_multi_parent_dispatch(
            &[&p1, &p2, &p3],
            CrossoverConfiguration {
                method: Crossover::Pcx { num_parents: 3 },
                pcx_sigma_eta: Some(f64::NAN),
                ..Default::default()
            },
        )
        .unwrap();
        assert_children_keep_parent(&children[0], &p1, "pcx_nan_sigma");
    }
}

#[test]
fn f32_bounds_multi_parent_identical_parents() {
    let (p1, _p2, _p3) = build_three_parents_f32((-3.0, 3.0));
    // Make all parents identical
    let p2 = p1.clone();
    let p3 = p1.clone();
    for _ in 0..100 {
        let children = factory_multi_parent_dispatch(
            &[&p1, &p2, &p3],
            CrossoverConfiguration {
                method: Crossover::Undx { num_parents: 3 },
                ..Default::default()
            },
        )
        .unwrap();
        assert_children_in_bounds_f32(&children, "identical_parents undx");
        let children = factory_multi_parent_dispatch(
            &[&p1, &p2, &p3],
            CrossoverConfiguration {
                method: Crossover::Spx { num_parents: 3 },
                ..Default::default()
            },
        )
        .unwrap();
        assert_children_in_bounds_f32(&children, "identical_parents spx");
        let children = factory_multi_parent_dispatch(
            &[&p1, &p2, &p3],
            CrossoverConfiguration {
                method: Crossover::Pcx { num_parents: 3 },
                ..Default::default()
            },
        )
        .unwrap();
        assert_children_in_bounds_f32(&children, "identical_parents pcx");
    }
}

#[test]
fn f32_bounds_spx_empty_ranges_overflow_finite() {
    let mut p1 = RangeChromosome::<f32>::new();
    let mut p2 = RangeChromosome::<f32>::new();
    let mut p3 = RangeChromosome::<f32>::new();
    let mut genes1 = Vec::with_capacity(2);
    let mut genes2 = Vec::with_capacity(2);
    let mut genes3 = Vec::with_capacity(2);
    genes1.push(RangeGene::new(0, vec![], f32::MAX / 1.5));
    genes1.push(RangeGene::new(1, vec![], -f32::MAX / 1.5));
    genes2.push(RangeGene::new(0, vec![], -f32::MAX / 1.5));
    genes2.push(RangeGene::new(1, vec![], f32::MAX / 1.5));
    genes3.push(RangeGene::new(0, vec![], f32::MAX / 3.0));
    genes3.push(RangeGene::new(1, vec![], -f32::MAX / 3.0));
    p1.set_dna(std::borrow::Cow::Owned(genes1));
    p2.set_dna(std::borrow::Cow::Owned(genes2));
    p3.set_dna(std::borrow::Cow::Owned(genes3));
    for _ in 0..100 {
        let children = factory_multi_parent_dispatch(
            &[&p1, &p2, &p3],
            CrossoverConfiguration {
                method: Crossover::Spx { num_parents: 3 },
                ..Default::default()
            },
        )
        .unwrap();
        assert_children_in_bounds_f32(&children, "empty_ranges spx");
    }
}

#[test]
fn f32_bounds_undx_property() {
    for bounds in BOUND_SETS {
        for _ in 0..ITERATIONS {
            let (p1, p2, p3) = build_three_parents_f32(bounds);
            let children = factory_multi_parent_dispatch(
                &[&p1, &p2, &p3],
                CrossoverConfiguration {
                    method: Crossover::Undx { num_parents: 3 },
                    ..Default::default()
                },
            )
            .unwrap();
            assert_children_in_bounds_f32(&children, &format!("undx_property bounds={:?}", bounds));
        }
    }
}

#[test]
fn f32_bounds_spx_property() {
    for bounds in BOUND_SETS {
        for _ in 0..ITERATIONS {
            let (p1, p2, p3) = build_three_parents_f32(bounds);
            let children = factory_multi_parent_dispatch(
                &[&p1, &p2, &p3],
                CrossoverConfiguration {
                    method: Crossover::Spx { num_parents: 3 },
                    ..Default::default()
                },
            )
            .unwrap();
            assert_children_in_bounds_f32(&children, &format!("spx_property bounds={:?}", bounds));
        }
    }
}

#[test]
fn f32_bounds_pcx_property() {
    for bounds in BOUND_SETS {
        for _ in 0..ITERATIONS {
            let (p1, p2, p3) = build_three_parents_f32(bounds);
            let children = factory_multi_parent_dispatch(
                &[&p1, &p2, &p3],
                CrossoverConfiguration {
                    method: Crossover::Pcx { num_parents: 3 },
                    ..Default::default()
                },
            )
            .unwrap();
            assert_children_in_bounds_f32(&children, &format!("pcx_property bounds={:?}", bounds));
        }
    }
}
