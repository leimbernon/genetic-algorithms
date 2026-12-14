//! Operator × gene-type coverage matrix (compile-time exhaustive, f32 + f64 per D-04).
//!
//! This module provides a two-layer guard against missing f32 support:
//! 1. **Compile-time exhaustive match** — an exhaustive `match` with no wildcard arm
//!    fails to compile when a `Mutation` or `Crossover` variant is added.
//! 2. **Runtime completeness check** — a test fails when a variant has no sample in
//!    the coverage tables.
//!
//! D-04 limits the matrix to f32 (new) and f64 (baseline). Integer `Range` types
//! are out of scope for this matrix.

use genetic_algorithms::chromosomes::{MultiRangeChromosome, Range as RangeChromosome};
use genetic_algorithms::configuration::CrossoverConfiguration;
use genetic_algorithms::genotypes::{MultiRangeGenotype, Range as RangeGene};
use genetic_algorithms::operations::{
    crossover::factory as crossover_factory, crossover::factory_multi_parent_dispatch,
    mutation::factory as mutation_factory, CauchyParams, CreepParams, Crossover,
    DifferentialParams, GaussianParams, LevyFlightParams, Mutation, NonUniformParams,
    PolynomialParams, SelfAdaptiveGaussianParams,
};
use genetic_algorithms::traits::LinearChromosome;
use std::panic::{catch_unwind, AssertUnwindSafe};

/// Classification of operator variants for coverage tracking.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    /// Real-valued operator dispatched via `mutation::factory` or `crossover::factory`.
    RealViaFactory,
    /// Real-valued operator called directly (e.g., `non_uniform_mutation`, `differential_mutation`).
    RealDirectCall,
    /// Real-valued multi-parent crossover dispatched via `factory_multi_parent_dispatch`.
    RealMultiParent,
    /// Type-agnostic operator (works on any chromosome type, e.g., Swap, Inversion, Scramble).
    TypeAgnostic,
    /// Not a real-valued operator (with reason string).
    NotReal(&'static str),
}

/// Returns `(variant_index, Kind)` for the given `Mutation` variant.
/// Exhaustive match with NO wildcard — adding a variant causes a compile error.
fn mutation_kind(m: &Mutation) -> (usize, Kind) {
    match m {
        Mutation::Swap => (0, Kind::TypeAgnostic),
        Mutation::Inversion => (1, Kind::TypeAgnostic),
        Mutation::Scramble => (2, Kind::TypeAgnostic),
        Mutation::Value => (3, Kind::NotReal("Value: allele-based, not Range<T>")),
        Mutation::BitFlip => (4, Kind::NotReal("BitFlip: binary chromosomes only")),
        Mutation::Creep(_) => (5, Kind::RealViaFactory),
        Mutation::Gaussian(_) => (6, Kind::RealViaFactory),
        Mutation::Polynomial(_) => (7, Kind::RealViaFactory),
        Mutation::NonUniform(_) => (8, Kind::RealDirectCall),
        Mutation::PermutationInsert => (
            9,
            Kind::NotReal("PermutationInsert: permutation chromosomes"),
        ),
        Mutation::Insertion => (10, Kind::NotReal("Insertion: variable-length chromosomes")),
        Mutation::Deletion => (11, Kind::NotReal("Deletion: variable-length chromosomes")),
        Mutation::Cauchy(_) => (12, Kind::RealViaFactory),
        Mutation::LevyFlight(_) => (13, Kind::RealViaFactory),
        Mutation::Uniform => (14, Kind::RealViaFactory),
        Mutation::ListValue => (15, Kind::NotReal("ListValue: ListChromosome only")),
        Mutation::Differential(_) => (16, Kind::RealDirectCall),
        Mutation::SelfAdaptiveGaussian(_) => (17, Kind::RealViaFactory),
    }
}

/// Returns `(variant_index, Kind)` for the given `Crossover` variant.
/// Exhaustive match with NO wildcard — adding a variant causes a compile error.
fn crossover_kind(c: &Crossover) -> (usize, Kind) {
    match c {
        Crossover::Cycle => (0, Kind::NotReal("Cycle: permutation chromosomes")),
        Crossover::MultiPoint => (1, Kind::TypeAgnostic),
        Crossover::Uniform => (2, Kind::TypeAgnostic),
        Crossover::SinglePoint => (3, Kind::TypeAgnostic),
        Crossover::Order => (4, Kind::NotReal("Order: permutation chromosomes")),
        Crossover::Pmx => (5, Kind::NotReal("PMX: permutation chromosomes")),
        Crossover::Sbx => (6, Kind::RealViaFactory),
        Crossover::BlendAlpha => (7, Kind::RealViaFactory),
        Crossover::Arithmetic => (8, Kind::RealViaFactory),
        Crossover::Clone => (9, Kind::TypeAgnostic),
        Crossover::Rejuvenate => (10, Kind::TypeAgnostic),
        Crossover::EdgeRecombination => (
            11,
            Kind::NotReal("EdgeRecombination: permutation chromosomes"),
        ),
        Crossover::VariableLength(_) => (
            12,
            Kind::NotReal("VariableLength: variable-length chromosomes"),
        ),
        Crossover::MultiGroupPmx => (13, Kind::NotReal("MultiGroupPmx: MultiUniqueChromosome")),
        Crossover::MultiGroupOx => (14, Kind::NotReal("MultiGroupOx: MultiUniqueChromosome")),
        Crossover::Undx { .. } => (15, Kind::RealMultiParent),
        Crossover::Spx { .. } => (16, Kind::RealMultiParent),
        Crossover::Pcx { .. } => (17, Kind::RealMultiParent),
    }
}

/// Total number of `Mutation` variants (must stay in sync with `mutation_kind`).
const MUTATION_VARIANTS: usize = 18;

/// Total number of `Crossover` variants (must stay in sync with `crossover_kind`).
const CROSSOVER_VARIANTS: usize = 18;

/// One sample per mutation variant (all 18).
fn mutation_samples() -> Vec<Mutation> {
    vec![
        Mutation::Swap,
        Mutation::Inversion,
        Mutation::Scramble,
        Mutation::Value,
        Mutation::BitFlip,
        Mutation::Creep(CreepParams { step: Some(0.5) }),
        Mutation::Gaussian(GaussianParams { sigma: Some(0.5) }),
        Mutation::Polynomial(PolynomialParams { eta: Some(20.0) }),
        Mutation::NonUniform(NonUniformParams { b: Some(2.0) }),
        Mutation::PermutationInsert,
        Mutation::Insertion,
        Mutation::Deletion,
        Mutation::Cauchy(CauchyParams { scale: Some(0.5) }),
        Mutation::LevyFlight(LevyFlightParams { alpha: Some(1.5) }),
        Mutation::Uniform,
        Mutation::ListValue,
        Mutation::Differential(DifferentialParams { f: Some(0.8) }),
        Mutation::SelfAdaptiveGaussian(SelfAdaptiveGaussianParams::default()),
    ]
}

/// One sample per crossover variant (all 18).
fn crossover_samples() -> Vec<Crossover> {
    vec![
        Crossover::Cycle,
        Crossover::MultiPoint,
        Crossover::Uniform,
        Crossover::SinglePoint,
        Crossover::Order,
        Crossover::Pmx,
        Crossover::Sbx,
        Crossover::BlendAlpha,
        Crossover::Arithmetic,
        Crossover::Clone,
        Crossover::Rejuvenate,
        Crossover::EdgeRecombination,
        Crossover::VariableLength(genetic_algorithms::operations::AlignmentStrategy::Trim),
        Crossover::MultiGroupPmx,
        Crossover::MultiGroupOx,
        Crossover::Undx { num_parents: 3 },
        Crossover::Spx { num_parents: 3 },
        Crossover::Pcx { num_parents: 3 },
    ]
}

/// Build a 4-gene RangeChromosome<f32> with bounds (-3, 3).
fn build_f32_chromosome(values: [f32; 4]) -> RangeChromosome<f32> {
    let mut c = RangeChromosome::<f32>::new();
    let mut genes = Vec::with_capacity(4);
    for j in 0..4 {
        genes.push(RangeGene::new(j as i32, vec![(-3.0f32, 3.0f32)], values[j]));
    }
    c.set_dna(std::borrow::Cow::Owned(genes));
    c
}

/// Build a 4-gene RangeChromosome<f64> with bounds (-3, 3).
fn build_f64_chromosome(values: [f64; 4]) -> RangeChromosome<f64> {
    let mut c = RangeChromosome::<f64>::new();
    let mut genes = Vec::with_capacity(4);
    for j in 0..4 {
        genes.push(RangeGene::new(j as i32, vec![(-3.0f64, 3.0f64)], values[j]));
    }
    c.set_dna(std::borrow::Cow::Owned(genes));
    c
}

/// Build a population of 6 f32 RangeChromosomes for Differential mutation.
fn build_f32_population() -> Vec<RangeChromosome<f32>> {
    let mut pop = Vec::with_capacity(6);
    for i in 0..6 {
        let mut c = RangeChromosome::<f32>::new();
        let mut genes = Vec::with_capacity(4);
        for j in 0..4 {
            genes.push(RangeGene::new(
                j as i32,
                vec![(0.0f32, 100.0f32)],
                (i * 4 + j + 1) as f32 * 10.0,
            ));
        }
        c.set_dna(std::borrow::Cow::Owned(genes));
        pop.push(c);
    }
    pop
}

/// Build a population of 6 f64 RangeChromosomes for Differential mutation.
fn build_f64_population() -> Vec<RangeChromosome<f64>> {
    let mut pop = Vec::with_capacity(6);
    for i in 0..6 {
        let mut c = RangeChromosome::<f64>::new();
        let mut genes = Vec::with_capacity(4);
        for j in 0..4 {
            genes.push(RangeGene::new(
                j as i32,
                vec![(0.0f64, 100.0f64)],
                (i * 4 + j + 1) as f64 * 10.0,
            ));
        }
        c.set_dna(std::borrow::Cow::Owned(genes));
        pop.push(c);
    }
    pop
}

#[test]
fn f32_coverage_mutation_samples_cover_every_variant() {
    let mut seen = std::collections::HashSet::new();
    for m in mutation_samples() {
        let (idx, _kind) = mutation_kind(&m);
        assert!(seen.insert(idx), "Duplicate mutation variant index {}", idx);
    }
    assert_eq!(
        seen.len(),
        MUTATION_VARIANTS,
        "mutation_samples must cover all {} variants",
        MUTATION_VARIANTS
    );
}

#[test]
fn f32_coverage_crossover_samples_cover_every_variant() {
    let mut seen = std::collections::HashSet::new();
    for c in crossover_samples() {
        let (idx, _kind) = crossover_kind(&c);
        assert!(
            seen.insert(idx),
            "Duplicate crossover variant index {}",
            idx
        );
    }
    assert_eq!(
        seen.len(),
        CROSSOVER_VARIANTS,
        "crossover_samples must cover all {} variants",
        CROSSOVER_VARIANTS
    );
}

#[test]
fn f32_coverage_real_mutations_run_on_f32_and_f64() {
    let mut exercised = Vec::new();

    for m in mutation_samples() {
        let (_idx, kind) = mutation_kind(&m);
        match kind {
            Kind::RealViaFactory => {
                // Test f32
                let mut c32 = build_f32_chromosome([-1.0, -0.5, 0.5, 1.0]);
                for _ in 0..200 {
                    mutation_factory(m.clone(), &mut c32).unwrap();
                    for gene in c32.dna() {
                        assert!(gene.value.is_finite(), "f32 gene not finite for {:?}", m);
                        assert!(
                            gene.value >= -3.0 && gene.value <= 3.0,
                            "f32 gene out of bounds for {:?}",
                            m
                        );
                    }
                }
                // Test f64
                let mut c64 = build_f64_chromosome([-1.0, -0.5, 0.5, 1.0]);
                for _ in 0..200 {
                    mutation_factory(m.clone(), &mut c64).unwrap();
                }
                exercised.push(format!("{:?}", m));
            }
            Kind::RealDirectCall => {
                match m {
                    Mutation::NonUniform(params) => {
                        // f32
                        let mut c32 = build_f32_chromosome([-1.0, -0.5, 0.5, 1.0]);
                        for gen in 0..200 {
                            genetic_algorithms::operations::mutation::non_uniform::non_uniform_mutation(
                                &mut c32, gen, 200, params.b.unwrap_or(2.0)
                            ).unwrap();
                            for gene in c32.dna() {
                                assert!(gene.value.is_finite(), "f32 NonUniform gene not finite");
                                assert!(
                                    gene.value >= -3.0 && gene.value <= 3.0,
                                    "f32 NonUniform gene out of bounds"
                                );
                            }
                        }
                        // f64
                        let mut c64 = build_f64_chromosome([-1.0, -0.5, 0.5, 1.0]);
                        for gen in 0..200 {
                            genetic_algorithms::operations::mutation::non_uniform::non_uniform_mutation(
                                &mut c64, gen, 200, params.b.unwrap_or(2.0)
                            ).unwrap();
                        }
                        exercised.push("NonUniform".to_string());
                    }
                    Mutation::Differential(params) => {
                        // f32
                        let pop32 = build_f32_population();
                        let mut target32 = pop32[0].clone();
                        for _ in 0..200 {
                            genetic_algorithms::operations::mutation::differential::differential_mutation(
                                &mut target32, &pop32, 0, params.f.unwrap_or(0.8)
                            ).unwrap();
                            for gene in target32.dna() {
                                assert!(gene.value.is_finite(), "f32 Differential gene not finite");
                                assert!(
                                    gene.value >= 0.0 && gene.value <= 100.0,
                                    "f32 Differential gene out of bounds"
                                );
                            }
                        }
                        // f64
                        let pop64 = build_f64_population();
                        let mut target64 = pop64[0].clone();
                        for _ in 0..200 {
                            genetic_algorithms::operations::mutation::differential::differential_mutation(
                                &mut target64, &pop64, 0, params.f.unwrap_or(0.8)
                            ).unwrap();
                        }
                        exercised.push("Differential".to_string());
                    }
                    _ => panic!("Unexpected RealDirectCall variant"),
                }
            }
            Kind::TypeAgnostic => {
                // These are tested separately
            }
            Kind::NotReal(_) => {
                // Not tested for real-valued coverage
            }
            Kind::RealMultiParent => {
                // Not a mutation
            }
        }
    }

    // Verify the named operators from F32-02 are exercised
    let exercised_str = exercised.join(",");
    assert!(
        exercised_str.contains("Cauchy"),
        "Cauchy not exercised for f32"
    );
    assert!(
        exercised_str.contains("LevyFlight"),
        "LevyFlight not exercised for f32"
    );
    assert!(
        exercised_str.contains("Uniform"),
        "Uniform not exercised for f32"
    );
    assert!(
        exercised_str.contains("Creep"),
        "Creep not exercised for f32"
    );
    assert!(
        exercised_str.contains("SelfAdaptiveGaussian"),
        "SelfAdaptiveGaussian not exercised for f32"
    );
    assert!(
        exercised_str.contains("NonUniform"),
        "NonUniform not exercised for f32"
    );
    assert!(
        exercised_str.contains("Differential"),
        "Differential not exercised for f32"
    );
}

#[test]
fn f32_coverage_type_agnostic_mutations_smoke_f32() {
    for m in mutation_samples() {
        let (_, kind) = mutation_kind(&m);
        if kind == Kind::TypeAgnostic {
            let mut c = build_f32_chromosome([1.0, 2.0, 3.0, 4.0]);
            let before: Vec<f32> = c.dna().iter().map(|g| g.value).collect();
            mutation_factory(m.clone(), &mut c).unwrap();
            let after: Vec<f32> = c.dna().iter().map(|g| g.value).collect();
            // Type-agnostic mutations preserve the multiset of gene values
            let mut before_sorted = before.clone();
            let mut after_sorted = after.clone();
            before_sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
            after_sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
            assert_eq!(
                before_sorted, after_sorted,
                "Type-agnostic mutation {:?} changed multiset",
                m
            );
        }
    }
}

#[test]
fn f32_coverage_real_crossovers_run_on_f32_and_f64() {
    let mut exercised = Vec::new();

    for c in crossover_samples() {
        let (_idx, kind) = crossover_kind(&c);
        match kind {
            Kind::RealViaFactory => {
                // Test f32
                let p1_32 = build_f32_chromosome([-1.5, -0.5, 0.5, 1.5]);
                let p2_32 = build_f32_chromosome([1.0, 2.0, -2.0, 0.0]);
                for _ in 0..200 {
                    let children = crossover_factory(
                        &p1_32,
                        &p2_32,
                        CrossoverConfiguration {
                            method: c,
                            sbx_eta: Some(15.0),
                            blend_alpha: Some(0.5),
                            arithmetic_alpha: Some(0.3),
                            ..Default::default()
                        },
                    )
                    .unwrap();
                    assert!(
                        !children.is_empty(),
                        "f32 crossover {:?} produced no children",
                        c
                    );
                    for child in &children {
                        for gene in child.dna() {
                            assert!(
                                gene.value.is_finite(),
                                "f32 child gene not finite for {:?}",
                                c
                            );
                            assert!(
                                gene.value >= -3.0 && gene.value <= 3.0,
                                "f32 child gene out of bounds for {:?}",
                                c
                            );
                        }
                    }
                }
                // Test f64
                let p1_64 = build_f64_chromosome([-1.5, -0.5, 0.5, 1.5]);
                let p2_64 = build_f64_chromosome([1.0, 2.0, -2.0, 0.0]);
                for _ in 0..200 {
                    let _ = crossover_factory(
                        &p1_64,
                        &p2_64,
                        CrossoverConfiguration {
                            method: c,
                            sbx_eta: Some(15.0),
                            blend_alpha: Some(0.5),
                            arithmetic_alpha: Some(0.3),
                            ..Default::default()
                        },
                    )
                    .unwrap();
                }
                exercised.push(format!("{:?}", c));
            }
            Kind::RealMultiParent => {
                // Test f32
                let p1_32 = build_f32_chromosome([-1.5, -0.5, 0.5, 1.5]);
                let p2_32 = build_f32_chromosome([1.0, 2.0, -2.0, 0.0]);
                let p3_32 = build_f32_chromosome([0.25, -1.25, 3.0, -3.0]);
                for _ in 0..200 {
                    let children = factory_multi_parent_dispatch(
                        &[&p1_32, &p2_32, &p3_32],
                        CrossoverConfiguration {
                            method: c,
                            undx_sigma_xi: Some(0.35 / 2.0_f64.sqrt()),
                            undx_sigma_eta: Some(0.35 / 3.0_f64.sqrt()),
                            pcx_sigma_eta: Some(0.1),
                            pcx_sigma_zeta: Some(0.1),
                            ..Default::default()
                        },
                    )
                    .unwrap();
                    assert!(
                        !children.is_empty(),
                        "f32 multi-parent crossover {:?} produced no children",
                        c
                    );
                    for child in &children {
                        for gene in child.dna() {
                            assert!(
                                gene.value.is_finite(),
                                "f32 multi-parent child gene not finite for {:?}",
                                c
                            );
                            assert!(
                                gene.value >= -3.0 && gene.value <= 3.0,
                                "f32 multi-parent child gene out of bounds for {:?}",
                                c
                            );
                        }
                    }
                }
                // Test f64
                let p1_64 = build_f64_chromosome([-1.5, -0.5, 0.5, 1.5]);
                let p2_64 = build_f64_chromosome([1.0, 2.0, -2.0, 0.0]);
                let p3_64 = build_f64_chromosome([0.25, -1.25, 3.0, -3.0]);
                for _ in 0..200 {
                    let _ = factory_multi_parent_dispatch(
                        &[&p1_64, &p2_64, &p3_64],
                        CrossoverConfiguration {
                            method: c,
                            undx_sigma_xi: Some(0.35 / 2.0_f64.sqrt()),
                            undx_sigma_eta: Some(0.35 / 3.0_f64.sqrt()),
                            pcx_sigma_eta: Some(0.1),
                            pcx_sigma_zeta: Some(0.1),
                            ..Default::default()
                        },
                    )
                    .unwrap();
                }
                exercised.push(format!("{:?}", c));
            }
            Kind::TypeAgnostic => {
                // Tested separately
            }
            Kind::NotReal(_) => {
                // Not tested for real-valued coverage
            }
            Kind::RealDirectCall => {
                // Not a crossover
            }
        }
    }

    // Verify UNDX, SPX, PCX were exercised for f32
    let exercised_str = exercised.join(",");
    assert!(exercised_str.contains("Undx"), "UNDX not exercised for f32");
    assert!(exercised_str.contains("Spx"), "SPX not exercised for f32");
    assert!(exercised_str.contains("Pcx"), "PCX not exercised for f32");
}

#[test]
fn f32_coverage_gene_swap_crossovers_smoke_f32() {
    for c in crossover_samples() {
        let (_, kind) = crossover_kind(&c);
        if kind == Kind::TypeAgnostic {
            let p1 = build_f32_chromosome([1.0, 2.0, 3.0, 4.0]);
            let p2 = build_f32_chromosome([4.0, 3.0, 2.0, 1.0]);
            let _ = crossover_factory(
                &p1,
                &p2,
                CrossoverConfiguration {
                    method: c,
                    number_of_points: Some(2),
                    ..Default::default()
                },
            )
            .unwrap();
        }
    }
}

#[test]
fn f32_coverage_multi_range_gaussian_and_uniform_crossover() {
    // MultiRangeChromosome<f32> with 500 Gaussian mutations via factory
    let mut c = MultiRangeChromosome::<f32>::new();
    let mut genes = Vec::with_capacity(5);
    for j in 0..5 {
        genes.push(MultiRangeGenotype::new(
            j as i32, -2.0f32, 2.0f32, 0.0f32, 0.5,
        ));
    }
    c.set_dna(std::borrow::Cow::Owned(genes));

    for _ in 0..500 {
        mutation_factory(
            Mutation::Gaussian(GaussianParams { sigma: Some(0.5) }),
            &mut c,
        )
        .unwrap();
    }
    for gene in c.dna() {
        assert!(
            gene.value.is_finite(),
            "MultiRange f32 Gaussian gene not finite"
        );
        assert!(
            gene.value >= -2.0 && gene.value <= 2.0,
            "MultiRange f32 Gaussian gene out of bounds"
        );
    }

    // MultiRangeChromosome<f32> with 500 Uniform crossovers
    let mut c1 = MultiRangeChromosome::<f32>::new();
    let mut c2 = MultiRangeChromosome::<f32>::new();
    let mut genes1 = Vec::with_capacity(5);
    let mut genes2 = Vec::with_capacity(5);
    for j in 0..5 {
        genes1.push(MultiRangeGenotype::new(
            j as i32,
            -2.0f32,
            2.0f32,
            -1.5 + j as f32 * 0.5,
            0.5,
        ));
        genes2.push(MultiRangeGenotype::new(
            j as i32,
            -2.0f32,
            2.0f32,
            1.5 - j as f32 * 0.5,
            0.5,
        ));
    }
    c1.set_dna(std::borrow::Cow::Owned(genes1));
    c2.set_dna(std::borrow::Cow::Owned(genes2));

    for _ in 0..500 {
        let children = crossover_factory(
            &c1,
            &c2,
            CrossoverConfiguration {
                method: Crossover::Uniform,
                ..Default::default()
            },
        )
        .unwrap();
        for child in children {
            for gene in child.dna() {
                assert!(
                    gene.value.is_finite(),
                    "MultiRange f32 Uniform crossover gene not finite"
                );
                assert!(
                    gene.value >= -2.0 && gene.value <= 2.0,
                    "MultiRange f32 Uniform crossover gene out of bounds"
                );
            }
        }
    }
}

#[test]
fn f32_coverage_empty_chromosome_parity_f32_f64() {
    for m in mutation_samples() {
        let (_, kind) = mutation_kind(&m);
        if kind == Kind::RealViaFactory {
            // Test 0-gene f32
            let mut c32_0 = RangeChromosome::<f32>::new();
            c32_0.set_dna(std::borrow::Cow::Owned(vec![]));
            let result32_0 =
                catch_unwind(AssertUnwindSafe(|| mutation_factory(m.clone(), &mut c32_0)));

            // Test 0-gene f64
            let mut c64_0 = RangeChromosome::<f64>::new();
            c64_0.set_dna(std::borrow::Cow::Owned(vec![]));
            let result64_0 =
                catch_unwind(AssertUnwindSafe(|| mutation_factory(m.clone(), &mut c64_0)));

            // Classify outcomes
            let classify = |r: Result<
                Result<(), genetic_algorithms::error::GaError>,
                Box<dyn std::any::Any + Send>,
            >| {
                match r {
                    Ok(Ok(())) => "Ok",
                    Ok(Err(_)) => "Err",
                    Err(_) => "Panic",
                }
            };
            let class32_0 = classify(result32_0);
            let class64_0 = classify(result64_0);
            assert_eq!(
                class32_0, class64_0,
                "0-gene parity failed for {:?}: f32={}, f64={}",
                m, class32_0, class64_0
            );

            // Test 1-gene f32
            let mut c32_1 = build_f32_chromosome([0.0, 0.0, 0.0, 0.0]);
            c32_1.set_dna(std::borrow::Cow::Owned(c32_1.dna()[0..1].to_vec()));
            mutation_factory(m.clone(), &mut c32_1).unwrap();
            for gene in c32_1.dna() {
                assert!(
                    gene.value.is_finite(),
                    "1-gene f32 {:?} produced non-finite",
                    m
                );
                assert!(
                    gene.value >= -3.0 && gene.value <= 3.0,
                    "1-gene f32 {:?} out of bounds",
                    m
                );
            }
        } else if kind == Kind::RealDirectCall {
            // NonUniform and Differential are called directly, not via factory
            // Test 0-gene f32 - NonUniform
            if matches!(m, Mutation::NonUniform(_)) {
                let mut c32_0 = RangeChromosome::<f32>::new();
                c32_0.set_dna(std::borrow::Cow::Owned(vec![]));
                let result32_0 = catch_unwind(AssertUnwindSafe(|| {
                    genetic_algorithms::operations::mutation::non_uniform::non_uniform_mutation(
                        &mut c32_0, 0, 100, 2.0,
                    )
                }));
                let mut c64_0 = RangeChromosome::<f64>::new();
                c64_0.set_dna(std::borrow::Cow::Owned(vec![]));
                let result64_0 = catch_unwind(AssertUnwindSafe(|| {
                    genetic_algorithms::operations::mutation::non_uniform::non_uniform_mutation(
                        &mut c64_0, 0, 100, 2.0,
                    )
                }));
                let classify = |r: Result<
                    Result<(), genetic_algorithms::error::GaError>,
                    Box<dyn std::any::Any + Send>,
                >| {
                    match r {
                        Ok(Ok(())) => "Ok",
                        Ok(Err(_)) => "Err",
                        Err(_) => "Panic",
                    }
                };
                assert_eq!(
                    classify(result32_0),
                    classify(result64_0),
                    "0-gene parity failed for NonUniform"
                );
            }
            // Differential requires population, skip 0-gene test
        }
    }
}
