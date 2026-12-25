#[cfg(test)]
use crate::structures::{Chromosome, Gene};
use genetic_algorithms::{
    error::GaError,
    fitness::FitnessFnWrapper,
    operations::crossover::order::order,
    operations::mutation::{self, aga_probability, inversion, scramble, swap},
    operations::{CreepParams, GaussianParams, Mutation},
};

#[test]
fn test_swap_mutation() {
    //We create 1 dna for 1 chromosome
    let dna_1 = vec![
        Gene { id: 1 },
        Gene { id: 2 },
        Gene { id: 3 },
        Gene { id: 4 },
        Gene { id: 5 },
        Gene { id: 6 },
        Gene { id: 7 },
        Gene { id: 8 },
        Gene { id: 9 },
        Gene { id: 10 },
        Gene { id: 11 },
        Gene { id: 12 },
        Gene { id: 13 },
        Gene { id: 14 },
        Gene { id: 15 },
        Gene { id: 16 },
        Gene { id: 17 },
        Gene { id: 18 },
        Gene { id: 19 },
        Gene { id: 20 },
        Gene { id: 21 },
        Gene { id: 22 },
        Gene { id: 23 },
        Gene { id: 24 },
        Gene { id: 25 },
        Gene { id: 26 },
        Gene { id: 27 },
        Gene { id: 28 },
        Gene { id: 29 },
        Gene { id: 30 },
        Gene { id: 31 },
        Gene { id: 32 },
        Gene { id: 33 },
        Gene { id: 34 },
        Gene { id: 35 },
        Gene { id: 36 },
        Gene { id: 37 },
        Gene { id: 38 },
        Gene { id: 39 },
        Gene { id: 40 },
        Gene { id: 41 },
        Gene { id: 42 },
        Gene { id: 43 },
        Gene { id: 44 },
        Gene { id: 45 },
        Gene { id: 46 },
        Gene { id: 47 },
        Gene { id: 48 },
        Gene { id: 49 },
        Gene { id: 50 },
    ];

    let chromosome_1_copy = Chromosome {
        dna: dna_1,
        fitness: 0.0,
        age: 0,
        fitness_fn: FitnessFnWrapper::default(),
        fitness_values: vec![],
    };

    // Swap is stochastic — may pick the same index twice, leaving DNA unchanged.
    let mut mutated = false;
    for _ in 0..10 {
        let mut chromosome_1 = chromosome_1_copy.clone();
        swap::swap(&mut chromosome_1);
        assert_eq!(chromosome_1.dna.len(), chromosome_1_copy.dna.len());
        if chromosome_1 != chromosome_1_copy {
            mutated = true;
            break;
        }
    }
    assert!(
        mutated,
        "swap mutation did not change the chromosome after 10 attempts"
    );
}

#[test]
fn test_inversion_mutation() {
    //We create 1 dna for 1 chromosome
    let dna_1 = vec![
        Gene { id: 1 },
        Gene { id: 2 },
        Gene { id: 3 },
        Gene { id: 4 },
        Gene { id: 5 },
        Gene { id: 6 },
        Gene { id: 7 },
        Gene { id: 8 },
        Gene { id: 9 },
        Gene { id: 10 },
        Gene { id: 11 },
        Gene { id: 12 },
        Gene { id: 13 },
        Gene { id: 14 },
        Gene { id: 15 },
        Gene { id: 16 },
        Gene { id: 17 },
        Gene { id: 18 },
        Gene { id: 19 },
        Gene { id: 20 },
        Gene { id: 21 },
        Gene { id: 22 },
        Gene { id: 23 },
        Gene { id: 24 },
        Gene { id: 25 },
        Gene { id: 26 },
        Gene { id: 27 },
        Gene { id: 28 },
        Gene { id: 29 },
        Gene { id: 30 },
        Gene { id: 31 },
        Gene { id: 32 },
        Gene { id: 33 },
        Gene { id: 34 },
        Gene { id: 35 },
        Gene { id: 36 },
        Gene { id: 37 },
        Gene { id: 38 },
        Gene { id: 39 },
        Gene { id: 40 },
        Gene { id: 41 },
        Gene { id: 42 },
        Gene { id: 43 },
        Gene { id: 44 },
        Gene { id: 45 },
        Gene { id: 46 },
        Gene { id: 47 },
        Gene { id: 48 },
        Gene { id: 49 },
        Gene { id: 50 },
    ];

    let chromosome_1_copy = Chromosome {
        dna: dna_1,
        fitness: 0.0,
        age: 0,
        fitness_fn: FitnessFnWrapper::default(),
        fitness_values: vec![],
    };

    // Inversion is stochastic — may pick the same index twice (or adjacent), leaving DNA unchanged.
    let mut mutated = false;
    for _ in 0..10 {
        let mut chromosome_1 = chromosome_1_copy.clone();
        inversion::inversion(&mut chromosome_1);
        assert_eq!(chromosome_1.dna.len(), chromosome_1_copy.dna.len());
        if chromosome_1 != chromosome_1_copy {
            mutated = true;
            break;
        }
    }
    assert!(
        mutated,
        "inversion mutation did not change the chromosome after 10 attempts"
    );
}

#[test]
fn test_scramble_mutation() {
    //We create 1 dna for 1 chromosome
    let dna_1 = vec![
        Gene { id: 1 },
        Gene { id: 2 },
        Gene { id: 3 },
        Gene { id: 4 },
        Gene { id: 5 },
        Gene { id: 6 },
        Gene { id: 7 },
        Gene { id: 8 },
        Gene { id: 9 },
        Gene { id: 10 },
        Gene { id: 11 },
        Gene { id: 12 },
        Gene { id: 13 },
        Gene { id: 14 },
        Gene { id: 15 },
        Gene { id: 16 },
        Gene { id: 17 },
        Gene { id: 18 },
        Gene { id: 19 },
        Gene { id: 20 },
        Gene { id: 21 },
        Gene { id: 22 },
        Gene { id: 23 },
        Gene { id: 24 },
        Gene { id: 25 },
        Gene { id: 26 },
        Gene { id: 27 },
        Gene { id: 28 },
        Gene { id: 29 },
        Gene { id: 30 },
        Gene { id: 31 },
        Gene { id: 32 },
        Gene { id: 33 },
        Gene { id: 34 },
        Gene { id: 35 },
        Gene { id: 36 },
        Gene { id: 37 },
        Gene { id: 38 },
        Gene { id: 39 },
        Gene { id: 40 },
        Gene { id: 41 },
        Gene { id: 42 },
        Gene { id: 43 },
        Gene { id: 44 },
        Gene { id: 45 },
        Gene { id: 46 },
        Gene { id: 47 },
        Gene { id: 48 },
        Gene { id: 49 },
        Gene { id: 50 },
    ];

    //We create the chromosomes
    let chromosome_1_copy = Chromosome {
        dna: dna_1.clone(),
        fitness: 0.0,
        age: 0,
        fitness_fn: FitnessFnWrapper::default(),
        fitness_values: vec![],
    };

    // Scramble is stochastic — it may rarely leave DNA unchanged when random indices
    // happen to swap genes back to their original positions. We retry a few times to
    // avoid flaky failures while still verifying the mutation works.
    let mut mutated = false;
    for _ in 0..10 {
        let mut chromosome_1 = chromosome_1_copy.clone();
        scramble::scramble(&mut chromosome_1);
        // Invariant: DNA length must be preserved
        assert_eq!(chromosome_1.dna.len(), chromosome_1_copy.dna.len());
        if chromosome_1 != chromosome_1_copy {
            mutated = true;
            break;
        }
    }
    assert!(
        mutated,
        "scramble mutation did not change the chromosome after 10 attempts"
    );
}

#[test]
fn test_mutation_aga_probability_over_avg() {
    let parent_1 = Chromosome {
        dna: Vec::<Gene>::new(),
        fitness: 25.0,
        age: 0,
        fitness_fn: FitnessFnWrapper::default(),
        fitness_values: vec![],
    };
    let parent_2 = Chromosome {
        dna: Vec::<Gene>::new(),
        fitness: 100.0,
        age: 0,
        fitness_fn: FitnessFnWrapper::default(),
        fitness_values: vec![],
    };
    let f_avg = 50.0;
    let probability_max = 0.75;
    let probability_min = 0.25;

    //We calculate the Adaptive Genetic Algorithms probability for mutation
    let aga_mutation_probability = aga_probability(
        &parent_1,
        &parent_2,
        f_avg,
        probability_max,
        probability_min,
    );

    //We verify the result of the aga mutation probability
    assert_eq!(aga_mutation_probability, probability_min);
}

#[test]
fn test_mutation_aga_probability_under_avg() {
    let parent_1 = Chromosome {
        dna: Vec::<Gene>::new(),
        fitness: 25.0,
        age: 0,
        fitness_fn: FitnessFnWrapper::default(),
        fitness_values: vec![],
    };
    let parent_2 = Chromosome {
        dna: Vec::<Gene>::new(),
        fitness: 49.0,
        age: 0,
        fitness_fn: FitnessFnWrapper::default(),
        fitness_values: vec![],
    };
    let f_avg = 50.0;
    let probability_max = 0.75;
    let probability_min = 0.25;

    //We calculate the Adaptive Genetic Algorithms probability for mutation
    let aga_mutation_probability = aga_probability(
        &parent_1,
        &parent_2,
        f_avg,
        probability_max,
        probability_min,
    );

    //We verify the result of the aga mutation probability
    assert_eq!(aga_mutation_probability, probability_max);
}

// ==================== Phase 1 new tests ====================

// --- Task 1.10: Mutation operators don't panic on empty or single-gene DNA ---

#[test]
fn test_swap_empty_dna_no_panic() {
    let mut chromosome = Chromosome {
        dna: vec![],
        fitness: 0.0,
        age: 0,
        fitness_fn: FitnessFnWrapper::default(),
        fitness_values: vec![],
    };
    // Should return early without panicking
    swap::swap(&mut chromosome);
    assert!(chromosome.dna.is_empty());
}

#[test]
fn test_swap_single_gene_no_panic() {
    let mut chromosome = Chromosome {
        dna: vec![Gene { id: 42 }],
        fitness: 0.0,
        age: 0,
        fitness_fn: FitnessFnWrapper::default(),
        fitness_values: vec![],
    };
    swap::swap(&mut chromosome);
    assert_eq!(chromosome.dna.len(), 1);
    assert_eq!(chromosome.dna[0].id, 42);
}

#[test]
fn test_inversion_empty_dna_no_panic() {
    let mut chromosome = Chromosome {
        dna: vec![],
        fitness: 0.0,
        age: 0,
        fitness_fn: FitnessFnWrapper::default(),
        fitness_values: vec![],
    };
    inversion::inversion(&mut chromosome);
    assert!(chromosome.dna.is_empty());
}

#[test]
fn test_inversion_single_gene_no_panic() {
    let mut chromosome = Chromosome {
        dna: vec![Gene { id: 99 }],
        fitness: 0.0,
        age: 0,
        fitness_fn: FitnessFnWrapper::default(),
        fitness_values: vec![],
    };
    inversion::inversion(&mut chromosome);
    assert_eq!(chromosome.dna.len(), 1);
    assert_eq!(chromosome.dna[0].id, 99);
}

#[test]
fn test_scramble_empty_dna_no_panic() {
    let mut chromosome = Chromosome {
        dna: vec![],
        fitness: 0.0,
        age: 0,
        fitness_fn: FitnessFnWrapper::default(),
        fitness_values: vec![],
    };
    scramble::scramble(&mut chromosome);
    assert!(chromosome.dna.is_empty());
}

#[test]
fn test_scramble_single_gene_no_panic() {
    let mut chromosome = Chromosome {
        dna: vec![Gene { id: 7 }],
        fitness: 0.0,
        age: 0,
        fitness_fn: FitnessFnWrapper::default(),
        fitness_values: vec![],
    };
    scramble::scramble(&mut chromosome);
    assert_eq!(chromosome.dna.len(), 1);
    assert_eq!(chromosome.dna[0].id, 7);
}

#[test]
fn test_swap_two_genes() {
    // Minimum viable swap: 2 genes. Should either swap or stay same (both valid).
    let original = Chromosome {
        dna: vec![Gene { id: 1 }, Gene { id: 2 }],
        fitness: 0.0,
        age: 0,
        fitness_fn: FitnessFnWrapper::default(),
        fitness_values: vec![],
    };
    let mut chromosome = original.clone();
    swap::swap(&mut chromosome);
    assert_eq!(chromosome.dna.len(), 2);
    // Genes should still be the same set
    let mut ids: Vec<i32> = chromosome.dna.iter().map(|g| g.id).collect();
    ids.sort();
    assert_eq!(ids, vec![1, 2]);
}

#[test]
fn test_inversion_two_genes() {
    let original = Chromosome {
        dna: vec![Gene { id: 1 }, Gene { id: 2 }],
        fitness: 0.0,
        age: 0,
        fitness_fn: FitnessFnWrapper::default(),
        fitness_values: vec![],
    };
    let mut chromosome = original.clone();
    inversion::inversion(&mut chromosome);
    assert_eq!(chromosome.dna.len(), 2);
    let mut ids: Vec<i32> = chromosome.dna.iter().map(|g| g.id).collect();
    ids.sort();
    assert_eq!(ids, vec![1, 2]);
}

#[test]
fn test_scramble_two_genes() {
    let original = Chromosome {
        dna: vec![Gene { id: 1 }, Gene { id: 2 }],
        fitness: 0.0,
        age: 0,
        fitness_fn: FitnessFnWrapper::default(),
        fitness_values: vec![],
    };
    let mut chromosome = original.clone();
    scramble::scramble(&mut chromosome);
    assert_eq!(chromosome.dna.len(), 2);
    let mut ids: Vec<i32> = chromosome.dna.iter().map(|g| g.id).collect();
    ids.sort();
    assert_eq!(ids, vec![1, 2]);
}

// ==================== Phase 5 edge-case tests ====================

// --- Mutation factory paths for all variants ---

#[test]
fn test_mutation_factory_swap() {
    let mut chromosome = Chromosome {
        dna: vec![Gene { id: 1 }, Gene { id: 2 }, Gene { id: 3 }],
        fitness: 0.0,
        age: 0,
        fitness_fn: FitnessFnWrapper::default(),
        fitness_values: vec![],
    };
    let result = mutation::factory(Mutation::Swap, &mut chromosome);
    assert!(result.is_ok());
    assert_eq!(chromosome.dna.len(), 3);
}

#[test]
fn test_mutation_factory_inversion() {
    let mut chromosome = Chromosome {
        dna: vec![Gene { id: 1 }, Gene { id: 2 }, Gene { id: 3 }],
        fitness: 0.0,
        age: 0,
        fitness_fn: FitnessFnWrapper::default(),
        fitness_values: vec![],
    };
    let result = mutation::factory(Mutation::Inversion, &mut chromosome);
    assert!(result.is_ok());
    assert_eq!(chromosome.dna.len(), 3);
}

#[test]
fn test_mutation_factory_scramble() {
    let mut chromosome = Chromosome {
        dna: vec![Gene { id: 1 }, Gene { id: 2 }, Gene { id: 3 }],
        fitness: 0.0,
        age: 0,
        fitness_fn: FitnessFnWrapper::default(),
        fitness_values: vec![],
    };
    let result = mutation::factory(Mutation::Scramble, &mut chromosome);
    assert!(result.is_ok());
    assert_eq!(chromosome.dna.len(), 3);
}

// --- factory_non_value error paths ---

#[test]
fn test_factory_non_value_swap() {
    let mut chromosome = Chromosome {
        dna: vec![Gene { id: 1 }, Gene { id: 2 }],
        fitness: 0.0,
        age: 0,
        fitness_fn: FitnessFnWrapper::default(),
        fitness_values: vec![],
    };
    let result = mutation::factory_non_value(Mutation::Swap, &mut chromosome);
    assert!(result.is_ok());
}

#[test]
fn test_factory_non_value_inversion() {
    let mut chromosome = Chromosome {
        dna: vec![Gene { id: 1 }, Gene { id: 2 }],
        fitness: 0.0,
        age: 0,
        fitness_fn: FitnessFnWrapper::default(),
        fitness_values: vec![],
    };
    let result = mutation::factory_non_value(Mutation::Inversion, &mut chromosome);
    assert!(result.is_ok());
}

#[test]
fn test_factory_non_value_scramble() {
    let mut chromosome = Chromosome {
        dna: vec![Gene { id: 1 }, Gene { id: 2 }],
        fitness: 0.0,
        age: 0,
        fitness_fn: FitnessFnWrapper::default(),
        fitness_values: vec![],
    };
    let result = mutation::factory_non_value(Mutation::Scramble, &mut chromosome);
    assert!(result.is_ok());
}

#[test]
fn test_factory_non_value_value_returns_error() {
    let mut chromosome = Chromosome {
        dna: vec![Gene { id: 1 }],
        fitness: 0.0,
        age: 0,
        fitness_fn: FitnessFnWrapper::default(),
        fitness_values: vec![],
    };
    let result = mutation::factory_non_value(Mutation::Value, &mut chromosome);
    assert!(
        result.is_err(),
        "factory_non_value should reject Mutation::Value"
    );
}

#[test]
fn test_factory_non_value_bitflip_returns_error() {
    let mut chromosome = Chromosome {
        dna: vec![Gene { id: 1 }],
        fitness: 0.0,
        age: 0,
        fitness_fn: FitnessFnWrapper::default(),
        fitness_values: vec![],
    };
    let result = mutation::factory_non_value(Mutation::BitFlip, &mut chromosome);
    assert!(
        result.is_err(),
        "factory_non_value should reject Mutation::BitFlip"
    );
}

#[test]
fn test_factory_non_value_creep_returns_error() {
    let mut chromosome = Chromosome {
        dna: vec![Gene { id: 1 }],
        fitness: 0.0,
        age: 0,
        fitness_fn: FitnessFnWrapper::default(),
        fitness_values: vec![],
    };
    let result =
        mutation::factory_non_value(Mutation::Creep(CreepParams { step: None }), &mut chromosome);
    assert!(
        result.is_err(),
        "factory_non_value should reject Mutation::Creep"
    );
}

#[test]
fn test_factory_non_value_gaussian_returns_error() {
    let mut chromosome = Chromosome {
        dna: vec![Gene { id: 1 }],
        fitness: 0.0,
        age: 0,
        fitness_fn: FitnessFnWrapper::default(),
        fitness_values: vec![],
    };
    let result = mutation::factory_non_value(
        Mutation::Gaussian(GaussianParams { sigma: None }),
        &mut chromosome,
    );
    assert!(
        result.is_err(),
        "factory_non_value should reject Mutation::Gaussian"
    );
}

// --- Mutation AGA probability edge cases ---

#[test]
fn test_mutation_aga_probability_at_avg() {
    // When larger_f == f_avg exactly
    let parent_1 = Chromosome {
        dna: vec![],
        fitness: 50.0,
        age: 0,
        fitness_fn: FitnessFnWrapper::default(),
        fitness_values: vec![],
    };
    let parent_2 = Chromosome {
        dna: vec![],
        fitness: 50.0,
        age: 0,
        fitness_fn: FitnessFnWrapper::default(),
        fitness_values: vec![],
    };
    let prob = aga_probability(&parent_1, &parent_2, 50.0, 0.9, 0.1);
    // larger_f (50) >= f_avg (50) => probability_min
    assert_eq!(prob, 0.1);
}

#[test]
fn test_mutation_aga_probability_equal_parents_below_avg() {
    let parent = Chromosome {
        dna: vec![],
        fitness: 25.0,
        age: 0,
        fitness_fn: FitnessFnWrapper::default(),
        fitness_values: vec![],
    };
    let prob = aga_probability(&parent, &parent, 50.0, 0.9, 0.1);
    // larger_f = 25 < f_avg = 50 => probability_max
    assert_eq!(prob, 0.9);
}

// ─── Error path: OX crossover non-unique gene IDs ─────────────────────────────

/// Operator error path: order() with parents containing duplicate gene IDs
/// (non-unique permutation) returns Err(GaError::CrossoverError(_)).
///
/// When ALL gene IDs are the same, ox_build_child can never fill positions outside
/// the segment (all filler genes are filtered out), guaranteeing CrossoverError
/// for any random crossover point selection.
#[test]
fn test_ox_crossover_non_unique_ids_returns_error() {
    // Parent with all-identical gene IDs — worst-case non-unique permutation.
    // ox_build_child: segment_ids = {1}; all filler genes have id=1 (filtered out);
    // positions outside the segment remain None → CrossoverError guaranteed.
    let parent_dup = Chromosome {
        dna: vec![
            Gene { id: 1 },
            Gene { id: 1 },
            Gene { id: 1 },
            Gene { id: 1 },
            Gene { id: 1 },
        ],
        fitness: 0.0,
        age: 0,
        fitness_fn: FitnessFnWrapper::default(),
        fitness_values: vec![],
    };
    assert!(
        matches!(
            order(&parent_dup, &parent_dup),
            Err(GaError::CrossoverError(_))
        ),
        "order() with non-unique gene IDs should return CrossoverError"
    );
}

// ==================== Swap and Inversion inside a group (Phase 98, D-08) ====================

/// Groups of 1, 2 and 5 genes, each in the order of its alphabet.
fn grouped_chromosome() -> (
    genetic_algorithms::chromosomes::MultiUniqueChromosome<i32>,
    Vec<Vec<i32>>,
) {
    use genetic_algorithms::chromosomes::MultiUniqueChromosome;
    use genetic_algorithms::genotypes::UniqueGenotype;
    use genetic_algorithms::traits::LinearChromosome;
    use std::borrow::Cow;

    let alphabets = vec![vec![7], vec![20, 21], vec![100, 101, 102, 103, 104]];
    let mut c = MultiUniqueChromosome::<i32>::new(alphabets.clone());
    let dna: Vec<UniqueGenotype<i32>> = alphabets
        .iter()
        .flat_map(|a| {
            a.iter()
                .enumerate()
                .map(|(i, v)| UniqueGenotype::new(i as i32, *v))
        })
        .collect();
    c.set_dna(Cow::Owned(dna));
    (c, alphabets)
}

#[test]
fn swap_and_inversion_group_boundaries() {
    use genetic_algorithms::traits::LinearChromosome;

    type Op = fn(&mut genetic_algorithms::chromosomes::MultiUniqueChromosome<i32>);
    let operators: [(&str, Op); 2] = [("swap", swap), ("inversion", inversion)];
    for (name, op) in operators {
        let (mut c, alphabets) = grouped_chromosome();
        let ranges = c.group_ranges();
        let original: Vec<i32> = c.dna().iter().map(|g| g.value).collect();
        let mut changed = false;
        for round in 0..500 {
            op(&mut c);
            for ((start, end), alphabet) in ranges.iter().zip(&alphabets) {
                let mut values: Vec<i32> = c.dna()[*start..=*end].iter().map(|g| g.value).collect();
                values.sort_unstable();
                assert_eq!(
                    &values, alphabet,
                    "{name}, round {round}: a gene crossed the boundary of group {start}..={end}"
                );
            }
            changed |= c.dna().iter().map(|g| g.value).collect::<Vec<_>>() != original;
        }
        assert!(changed, "{name}: 500 applications never changed the DNA");
        // The group of one gene never moves.
        assert_eq!(c.dna()[0].value, 7, "{name} moved the group of size 1");
    }
}

#[test]
fn swap_and_inversion_group_short_dna() {
    use genetic_algorithms::chromosomes::MultiUniqueChromosome;
    use genetic_algorithms::genotypes::UniqueGenotype;
    use genetic_algorithms::traits::LinearChromosome;
    use std::borrow::Cow;

    type Op = fn(&mut MultiUniqueChromosome<i32>);
    let operators: [(&str, Op); 2] = [("swap", swap), ("inversion", inversion)];
    for (name, op) in operators {
        // The groups need 8 genes, the DNA has 4.
        let mut c =
            MultiUniqueChromosome::<i32>::new(vec![vec![0, 1, 2], vec![10, 11, 12, 13, 14]]);
        let dna: Vec<UniqueGenotype<i32>> = (0..4).map(|i| UniqueGenotype::new(i, i)).collect();
        c.set_dna(Cow::Owned(dna));
        for _ in 0..500 {
            op(&mut c);
            let mut values: Vec<i32> = c.dna().iter().map(|g| g.value).collect();
            values.sort_unstable();
            assert_eq!(values, vec![0, 1, 2, 3], "{name} changed the set of genes");
            // Position 3 is all there is of the second group, so its gene stays there.
            assert_eq!(c.dna()[3].value, 3, "{name} moved a gene to another group");
        }
    }
}
