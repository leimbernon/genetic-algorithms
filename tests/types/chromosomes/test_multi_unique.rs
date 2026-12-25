//! Tests for `MultiUniqueChromosome<T>` — GEN-04: group_ranges() correctness,
//! ChromosomeT + LinearChromosome + OperatorCompat impls for the multi-group
//! permutation chromosome type.

use genetic_algorithms::chromosomes::MultiUniqueChromosome;
use genetic_algorithms::configuration::ProblemSolving;
use genetic_algorithms::error::GaError;
use genetic_algorithms::ga::Ga;
use genetic_algorithms::genotypes::UniqueGenotype;
use genetic_algorithms::initializers::unique_random_initialization;
use genetic_algorithms::operations::{Crossover, GaussianParams, Mutation, Selection, Survivor};
use genetic_algorithms::traits::{
    ChromosomeT, ConfigurationT, CrossoverConfig, LinearChromosome, MutationConfig, OperatorCompat,
    SelectionConfig, StoppingConfig,
};
use std::borrow::Cow;
use std::sync::Arc;

// -- Helper: build a minimal Ga<MultiUniqueChromosome<i32>> with specific operators --

fn make_ga(
    crossover: Crossover,
    mutation: Mutation,
) -> Result<Ga<MultiUniqueChromosome<i32>>, GaError> {
    // One group of 5 elements for simplicity
    let alphabet: Vec<i32> = (0..5).collect();
    Ga::new()
        .with_population_size(10)
        .with_initialization_fn({
            let alphabet = alphabet.clone();
            move |_n, _| unique_random_initialization(&alphabet)
        })
        .with_fitness_fn(|dna: &[UniqueGenotype<i32>]| dna.len() as f64)
        .with_selection_method(Selection::Random)
        .with_crossover_method(crossover)
        .with_mutation_method(mutation)
        .with_survivor_method(Survivor::Fitness)
        .with_problem_solving(ProblemSolving::Maximization)
        .with_max_generations(1)
        .build()
}

// -- Tests for new() and group alphabets --

/// `MultiUniqueChromosome::new()` with three groups produces correct alphabet contents.
#[test]
fn multi_unique_chromosome_new_produces_correct_alphabets() {
    let c =
        MultiUniqueChromosome::<i32>::new(vec![vec![0, 1, 2], vec![10, 20, 30], vec![100, 200]]);
    assert_eq!(c.groups.len(), 3);
    assert_eq!(&*c.groups[0], &[0, 1, 2]);
    assert_eq!(&*c.groups[1], &[10, 20, 30]);
    assert_eq!(&*c.groups[2], &[100, 200]);
    assert!(c.dna.is_empty(), "DNA initialized empty by new()");
}

// -- Tests for group_ranges() --

/// `group_ranges()` returns `[(0,2), (3,5), (6,7)]` for groups of sizes 3, 3, 2.
#[test]
fn group_ranges_three_groups() {
    let c =
        MultiUniqueChromosome::<i32>::new(vec![vec![0, 1, 2], vec![10, 20, 30], vec![100, 200]]);
    assert_eq!(c.group_ranges(), vec![(0, 2), (3, 5), (6, 7)]);
}

/// `group_ranges()` on an empty groups Vec returns an empty Vec.
#[test]
fn group_ranges_empty_groups_returns_empty() {
    let c = MultiUniqueChromosome::<i32>::default();
    assert_eq!(c.group_ranges(), vec![]);
}

/// `group_ranges()` on a single group of size 1 returns `[(0, 0)]`.
#[test]
fn group_ranges_single_element_group() {
    let c = MultiUniqueChromosome::<i32>::new(vec![vec![42]]);
    assert_eq!(c.group_ranges(), vec![(0, 0)]);
}

/// `group_ranges()` with two equal-size groups returns non-overlapping ranges.
#[test]
fn group_ranges_two_equal_groups() {
    let c = MultiUniqueChromosome::<i32>::new(vec![vec![1, 2, 3, 4], vec![5, 6, 7, 8]]);
    assert_eq!(c.group_ranges(), vec![(0, 3), (4, 7)]);
}

// -- Tests for Default --

/// Default returns empty DNA, empty groups, NaN fitness, age 0.
#[test]
fn multi_unique_chromosome_default() {
    let c = MultiUniqueChromosome::<i32>::default();
    assert!(c.dna.is_empty(), "default dna should be empty");
    assert!(c.groups.is_empty(), "default groups should be empty");
    assert!(c.fitness.is_nan(), "default fitness should be NaN");
    assert_eq!(c.age, 0, "default age should be 0");
}

// -- Tests for ChromosomeT --

/// `calculate_fitness` invokes the fitness function.
#[test]
fn multi_unique_chromosome_calculate_fitness_invokes_fn() {
    let mut c = MultiUniqueChromosome::<i32>::new(vec![vec![0, 1, 2]]);
    c.set_dna(Cow::Owned(vec![
        UniqueGenotype::new(0, 0),
        UniqueGenotype::new(1, 1),
        UniqueGenotype::new(2, 2),
    ]));
    c.set_fitness_fn(|dna: &[UniqueGenotype<i32>]| dna.len() as f64 * 10.0);
    c.calculate_fitness();
    assert_eq!(c.fitness(), 30.0);
}

/// `set_fitness` and `set_age` work correctly.
#[test]
fn multi_unique_chromosome_set_fitness_set_age() {
    let mut c = MultiUniqueChromosome::<i32>::default();
    c.set_fitness(7.5);
    assert_eq!(c.fitness(), 7.5);
    c.set_age(3);
    assert_eq!(c.age(), 3);
}

// -- Tests for LinearChromosome --

/// `set_dna(Cow::Owned(_))` replaces the DNA (no extra clone).
#[test]
fn multi_unique_chromosome_set_dna_cow_owned() {
    let mut c = MultiUniqueChromosome::<i32>::default();
    let genes = vec![UniqueGenotype::new(0, 99), UniqueGenotype::new(1, 88)];
    c.set_dna(Cow::Owned(genes.clone()));
    assert_eq!(c.dna(), genes.as_slice());
}

/// `set_dna(Cow::Borrowed(_))` clones into internal storage.
#[test]
fn multi_unique_chromosome_set_dna_cow_borrowed() {
    let mut c = MultiUniqueChromosome::<i32>::default();
    let genes = vec![UniqueGenotype::new(0, 11), UniqueGenotype::new(1, 22)];
    c.set_dna(Cow::Borrowed(genes.as_slice()));
    assert_eq!(c.dna(), genes.as_slice());
}

// -- Tests for OperatorCompat --

/// `valid_crossovers()` contains MultiGroupPmx and MultiGroupOx.
#[test]
fn multi_unique_chromosome_valid_crossovers_contains_multi_group_variants() {
    let valid = <MultiUniqueChromosome<i32> as OperatorCompat>::valid_crossovers();
    let valid_slice = valid.expect("MultiUniqueChromosome should restrict crossovers");
    assert!(valid_slice.contains(&Crossover::MultiGroupPmx));
    assert!(valid_slice.contains(&Crossover::MultiGroupOx));
    assert!(valid_slice.contains(&Crossover::Clone));
    assert!(valid_slice.contains(&Crossover::Rejuvenate));
    // Standard PMX and Order are excluded
    assert!(!valid_slice.contains(&Crossover::Pmx));
    assert!(!valid_slice.contains(&Crossover::Order));
}

/// `valid_mutations()` contains only permutation-safe mutations.
#[test]
fn multi_unique_chromosome_valid_mutations_restricted() {
    let valid = <MultiUniqueChromosome<i32> as OperatorCompat>::valid_mutations();
    let valid_slice = valid.expect("MultiUniqueChromosome should restrict mutations");
    // An insertion adds a gene and breaks the groups (Phase 98, D-09).
    assert_eq!(valid_slice, &[Mutation::Swap, Mutation::Inversion]);
    assert!(!valid_slice.contains(&Mutation::Insertion));
    assert!(!valid_slice.contains(&Mutation::PermutationInsert));
    // Gaussian is excluded
    assert!(!valid_slice.contains(&Mutation::Gaussian(GaussianParams { sigma: None })));
}

// -- Integration tests with Ga::build() --

/// Ga::build() with Crossover::Pmx + MultiUniqueChromosome returns ConfigurationError.
#[test]
fn pmx_crossover_rejected_at_build() {
    let result = make_ga(Crossover::Pmx, Mutation::Swap);
    assert!(
        matches!(result, Err(GaError::ConfigurationError(_))),
        "Expected ConfigurationError for Pmx crossover with MultiUniqueChromosome"
    );
}

/// Ga::build() with Crossover::SinglePoint + MultiUniqueChromosome returns ConfigurationError.
#[test]
fn single_point_crossover_rejected_at_build() {
    let result = make_ga(Crossover::SinglePoint, Mutation::Swap);
    assert!(
        matches!(result, Err(GaError::ConfigurationError(_))),
        "Expected ConfigurationError for SinglePoint crossover with MultiUniqueChromosome"
    );
}

/// Ga::build() with Crossover::Order + MultiUniqueChromosome returns ConfigurationError.
#[test]
fn order_crossover_rejected_at_build() {
    let result = make_ga(Crossover::Order, Mutation::Swap);
    assert!(
        matches!(result, Err(GaError::ConfigurationError(_))),
        "Expected ConfigurationError for Order crossover with MultiUniqueChromosome"
    );
}

/// Ga::build() with Crossover::MultiGroupPmx + Mutation::Swap succeeds.
#[test]
fn multi_group_pmx_crossover_swap_mutation_accepted() {
    let result = make_ga(Crossover::MultiGroupPmx, Mutation::Swap);
    // MultiGroupPmx is in valid_crossovers for MultiUniqueChromosome
    // With one group of 5 elements, this should succeed at build time
    // (may fail at run time if Ga dispatch is not wired, but build() should succeed)
    match &result {
        Ok(_) => {}
        Err(GaError::ConfigurationError(msg)) => {
            panic!("Expected Ok but got ConfigurationError: {}", msg);
        }
        Err(e) => {
            panic!("Expected Ok but got error: {:?}", e);
        }
    }
}

/// Ga::build() with Crossover::MultiGroupOx + Mutation::Inversion succeeds.
#[test]
fn multi_group_ox_crossover_inversion_mutation_accepted() {
    let result = make_ga(Crossover::MultiGroupOx, Mutation::Inversion);
    match &result {
        Ok(_) => {}
        Err(GaError::ConfigurationError(msg)) => {
            panic!("Expected Ok but got ConfigurationError: {}", msg);
        }
        Err(e) => {
            panic!("Expected Ok but got error: {:?}", e);
        }
    }
}

/// Groups field is Vec<Arc<[T]>> and clone shares the same Arc allocation.
#[test]
fn groups_is_arc_shared() {
    let c = MultiUniqueChromosome::<i32>::new(vec![vec![1, 2, 3]]);
    let c2 = c.clone();
    // Arc::ptr_eq verifies the same underlying allocation is shared
    assert!(
        Arc::ptr_eq(&c.groups[0], &c2.groups[0]),
        "Cloned chromosome should share the same Arc<[T]> allocation for groups"
    );
}

// -- Groups kept through a run (Phase 98, DEF-01) --

/// Builds a parent with the given groups whose genes sit in the given order.
/// `order[g]` lists, for group `g`, the indices into its alphabet in DNA order.
fn grouped_parent(
    groups: &[Vec<i32>],
    order: &[Vec<usize>],
    fitness: f64,
    age: usize,
) -> MultiUniqueChromosome<i32> {
    let mut c = MultiUniqueChromosome::<i32>::new(groups.to_vec());
    let dna: Vec<UniqueGenotype<i32>> = groups
        .iter()
        .zip(order)
        .flat_map(|(alphabet, idx)| {
            idx.iter()
                .map(|&i| UniqueGenotype::new(i as i32, alphabet[i]))
        })
        .collect();
    c.set_dna(Cow::Owned(dna));
    c.set_fitness(fitness);
    c.set_age(age);
    c
}

/// The children of `multi_group_pmx` keep the groups of their parents, and start unevaluated.
#[test]
fn kept_groups_pmx_children() {
    use genetic_algorithms::operations::crossover::multi_group_pmx::multi_group_pmx;

    let groups = vec![vec![0, 1, 2], vec![10, 11, 12], vec![100, 200]];
    let p1 = grouped_parent(&groups, &[vec![0, 1, 2], vec![2, 0, 1], vec![1, 0]], 5.0, 3);
    let p2 = grouped_parent(&groups, &[vec![2, 1, 0], vec![0, 1, 2], vec![0, 1]], 5.0, 3);

    let children = multi_group_pmx(&p1, &p2).expect("parents with groups must cross");
    assert_eq!(children.len(), 2);
    for child in &children {
        assert_eq!(
            child.group_ranges(),
            p1.group_ranges(),
            "child lost its groups"
        );
        assert_eq!(child.dna().len(), p1.dna().len());
        assert!(child.fitness().is_nan(), "child must start unevaluated");
        assert_eq!(child.age(), 0, "child must start at age 0");
    }
}

/// A run without a template fails with a `ConfigurationError` that names the builder.
/// `build()` still accepts the configuration.
#[test]
fn kept_groups_missing_template_error() {
    let mut ga = make_ga(Crossover::MultiGroupPmx, Mutation::Swap).expect("build() must accept it");
    match ga.run() {
        Err(GaError::ConfigurationError(msg)) => assert!(
            msg.contains("with_chromosome_template"),
            "the error must name the builder, got: {msg}"
        ),
        Err(other) => panic!("expected ConfigurationError, got {other:?}"),
        Ok(_) => panic!("a run without groups must not succeed"),
    }
}

/// DNA with fewer genes than the groups cover is an error, never a panic.
#[test]
fn kept_groups_wrong_dna_length() {
    use genetic_algorithms::operations::crossover::multi_group_pmx::multi_group_pmx;

    let groups = vec![vec![0, 1, 2], vec![10, 11, 12]];
    let p1 = grouped_parent(&groups, &[vec![0, 1, 2], vec![2, 0, 1]], f64::NAN, 0);
    let p2 = grouped_parent(&groups, &[vec![2, 1, 0], vec![0, 1, 2]], f64::NAN, 0);
    let mut short_1 = p1.clone();
    let mut short_2 = p2.clone();
    short_1.set_dna(Cow::Owned(p1.dna()[..4].to_vec()));
    short_2.set_dna(Cow::Owned(p2.dna()[..4].to_vec()));

    let result = multi_group_pmx(&short_1, &short_2);
    assert!(
        matches!(result, Err(GaError::ConfigurationError(_))),
        "expected ConfigurationError for DNA shorter than its groups"
    );
}

#[test]
fn kept_groups_pmx_rejects_groups_with_other_ids() {
    use genetic_algorithms::operations::crossover::multi_group_pmx::multi_group_pmx;

    let gene = |id: i32| UniqueGenotype::new(id, id);
    let mut p1 = MultiUniqueChromosome::<i32>::new(vec![vec![0, 1, 2]]);
    let mut p2 = p1.clone();
    p1.set_dna(Cow::Owned(vec![gene(0), gene(1), gene(2)]));
    // Id 7 is not in the first parent, so the parents are no permutations of each other.
    p2.set_dna(Cow::Owned(vec![gene(0), gene(1), gene(7)]));

    assert!(matches!(
        multi_group_pmx(&p1, &p2),
        Err(GaError::CrossoverError(_))
    ));
}

/// The two alphabets of `kept_groups_full_run`.
fn two_alphabets() -> (Vec<i32>, Vec<i32>) {
    ((0..5).collect(), (10..15).collect())
}

/// Runs a `Ga` over two groups with the template and checks that every individual keeps
/// its groups and holds one valid permutation per group.
fn assert_groups_kept_after_run(
    crossover: Crossover,
    mutation: Mutation,
    mutation_probability: Option<f64>,
) {
    let (a0, a1) = two_alphabets();
    let template = MultiUniqueChromosome::<i32>::new(vec![a0.clone(), a1.clone()]);
    let expected_ranges = template.group_ranges();

    let init = {
        let (a0, a1) = (a0.clone(), a1.clone());
        move |_n: usize, _: Option<&[UniqueGenotype<i32>]>| {
            let mut dna = unique_random_initialization(&a0);
            dna.extend(unique_random_initialization(&a1));
            dna
        }
    };
    let mut ga = Ga::new()
        .with_population_size(20)
        .with_chromosome_template(template)
        .with_initialization_fn(init)
        // Genes that sit on their own position of the group: an integer count.
        .with_fitness_fn(|dna: &[UniqueGenotype<i32>]| {
            dna.iter()
                .enumerate()
                .filter(|(i, g)| g.id as usize == i % 5)
                .count() as f64
        })
        .with_selection_method(Selection::Random)
        .with_crossover_method(crossover)
        .with_mutation_method(mutation)
        .with_survivor_method(Survivor::Fitness)
        .with_problem_solving(ProblemSolving::Maximization)
        .with_max_generations(15)
        .with_rng_seed(42);
    if let Some(p) = mutation_probability {
        ga = ga.with_mutation_probability_max(p);
    }
    let mut ga = ga.build().expect("build() must accept the configuration");
    let population = ga.run().expect("the run must reach the end");

    let check = |c: &MultiUniqueChromosome<i32>, who: &str| {
        assert_eq!(c.group_ranges(), expected_ranges, "{who} lost its groups");
        assert_eq!(c.dna().len(), 10, "{who} has the wrong number of genes");
        for (group, (start, end)) in expected_ranges.iter().enumerate() {
            let mut values: Vec<i32> = c.dna()[*start..=*end].iter().map(|g| g.value).collect();
            values.sort_unstable();
            let alphabet = if group == 0 { &a0 } else { &a1 };
            assert_eq!(
                &values, alphabet,
                "{who}: group {group} is not a permutation"
            );
        }
    };
    for (i, c) in population.chromosomes.iter().enumerate() {
        check(c, &format!("individual {i}"));
    }
    check(&population.best_chromosome, "best_chromosome");
}

/// A run with a template keeps one valid permutation per group, for all four crossovers
/// that are valid for the type and both mutations, at the default mutation probability.
#[test]
fn kept_groups_full_run() {
    for crossover in [
        Crossover::MultiGroupPmx,
        Crossover::MultiGroupOx,
        Crossover::Rejuvenate,
        Crossover::Clone,
    ] {
        for mutation in [Mutation::Swap, Mutation::Inversion] {
            assert_groups_kept_after_run(crossover, mutation, None);
            // Every offspring mutates, so the mutation is certainly exercised.
            assert_groups_kept_after_run(crossover, mutation, Some(1.0));
        }
    }
}

/// The seed fill and the refills after an extension start from the template, so every
/// individual keeps the groups and holds one valid permutation per group.
#[test]
fn kept_groups_seeds_and_refills() {
    use genetic_algorithms::operations::Extension;
    use genetic_algorithms::traits::ExtensionConfig;

    let (a0, a1) = two_alphabets();
    let groups = vec![a0.clone(), a1.clone()];
    let template = MultiUniqueChromosome::<i32>::new(groups.clone());
    let expected_ranges = template.group_ranges();
    let seed = grouped_parent(&groups, &[vec![0, 1, 2, 3, 4], vec![4, 3, 2, 1, 0]], 3.0, 0);

    let init = {
        let (a0, a1) = (a0.clone(), a1.clone());
        move |_n: usize, _: Option<&[UniqueGenotype<i32>]>| {
            let mut dna = unique_random_initialization(&a0);
            dna.extend(unique_random_initialization(&a1));
            dna
        }
    };
    let mut ga = Ga::new()
        .with_population_size(20)
        .with_chromosome_template(template)
        .with_seeds(vec![seed])
        .with_initialization_fn(init)
        .with_fitness_fn(|dna: &[UniqueGenotype<i32>]| {
            dna.iter()
                .enumerate()
                .filter(|(i, g)| g.id as usize == i % 5)
                .count() as f64
        })
        .with_selection_method(Selection::Random)
        .with_crossover_method(Crossover::MultiGroupPmx)
        .with_mutation_method(Mutation::Swap)
        .with_survivor_method(Survivor::Fitness)
        .with_problem_solving(ProblemSolving::Maximization)
        .with_extension_method(Extension::MassExtinction)
        .with_extension_diversity_threshold(1e9)
        .with_extension_survival_rate(0.5)
        .with_max_generations(8)
        .with_rng_seed(42)
        .build()
        .expect("build() must accept the configuration");
    let population = ga.run().expect("the run must reach the end");

    let check = |c: &MultiUniqueChromosome<i32>, who: &str| {
        assert_eq!(c.group_ranges(), expected_ranges, "{who} lost its groups");
        assert_eq!(c.dna().len(), 10, "{who} has the wrong number of genes");
        for (group, (start, end)) in expected_ranges.iter().enumerate() {
            let mut values: Vec<i32> = c.dna()[*start..=*end].iter().map(|g| g.value).collect();
            values.sort_unstable();
            let alphabet = if group == 0 { &a0 } else { &a1 };
            assert_eq!(
                &values, alphabet,
                "{who}: group {group} is not a permutation"
            );
        }
    };
    for (i, c) in population.chromosomes.iter().enumerate() {
        check(c, &format!("individual {i}"));
    }
    check(&population.best_chromosome, "best_chromosome");
}

/// The children of `multi_group_ox` and `rejuvenate` keep the groups of their parents and
/// start unevaluated, also when the parents have a fitness and an age.
#[test]
fn kept_groups_ox_and_rejuvenate_children() {
    use genetic_algorithms::operations::crossover::multi_group_ox::multi_group_ox;
    use genetic_algorithms::operations::crossover::rejuvenate;

    let groups = vec![vec![0, 1, 2], vec![10, 11, 12], vec![100, 200]];
    let p1 = grouped_parent(&groups, &[vec![0, 1, 2], vec![2, 0, 1], vec![1, 0]], 5.0, 3);
    let p2 = grouped_parent(&groups, &[vec![2, 1, 0], vec![0, 1, 2], vec![0, 1]], 5.0, 3);

    let by_ox = multi_group_ox(&p1, &p2).expect("parents with groups must cross");
    let by_rejuvenate = rejuvenate(&p1, &p2).expect("parents with groups must rejuvenate");
    for (name, children) in [("multi_group_ox", by_ox), ("rejuvenate", by_rejuvenate)] {
        assert_eq!(children.len(), 2, "{name}");
        for child in &children {
            assert_eq!(
                child.group_ranges(),
                p1.group_ranges(),
                "{name}: child lost its groups"
            );
            assert_eq!(child.dna().len(), p1.dna().len(), "{name}");
            assert!(
                child.fitness().is_nan(),
                "{name}: child must start unevaluated"
            );
            assert_eq!(child.age(), 0, "{name}: child must start at age 0");
        }
    }

    // DNA that does not match the groups is an error, never a panic.
    let mut short_1 = p1.clone();
    let mut short_2 = p2.clone();
    short_1.set_dna(Cow::Owned(p1.dna()[..4].to_vec()));
    short_2.set_dna(Cow::Owned(p2.dna()[..4].to_vec()));
    assert!(
        matches!(
            multi_group_ox(&short_1, &short_2),
            Err(GaError::ConfigurationError(_))
        ),
        "expected ConfigurationError for DNA shorter than its groups"
    );
}

/// `Mutation::Insertion` adds a gene and breaks the groups, so `build()` rejects it.
#[test]
fn insertion_mutation_rejected_at_build() {
    let result = make_ga(Crossover::MultiGroupPmx, Mutation::Insertion);
    assert!(
        matches!(&result, Err(GaError::ConfigurationError(text)) if text.contains("Mutation::Insertion")),
        "Expected ConfigurationError naming Mutation::Insertion, got: {:?}",
        result.map(|_| ())
    );
}
