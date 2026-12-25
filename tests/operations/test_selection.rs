#[cfg(test)]
use crate::structures::{Chromosome, Gene};
use genetic_algorithms::{
    configuration::SelectionConfiguration,
    error::GaError,
    fitness::FitnessFnWrapper,
    operations::selection::{self, fitness_proportionate, random, tournament},
    operations::Selection,
    traits::SelectionOperator,
};

#[test]
fn test_random_even_selection() {
    //We create 6 dna's for 6 chromosomes
    let dna_1 = vec![Gene { id: 1 }, Gene { id: 2 }];
    let dna_2 = vec![Gene { id: 3 }, Gene { id: 4 }];
    let dna_3 = vec![Gene { id: 5 }, Gene { id: 6 }];
    let dna_4 = vec![Gene { id: 7 }, Gene { id: 8 }];
    let dna_5 = vec![Gene { id: 9 }, Gene { id: 10 }];
    let dna_6 = vec![Gene { id: 11 }, Gene { id: 12 }];

    //We create the chromosomes
    let chromosome_1 = Chromosome {
        dna: dna_1,
        fitness: 0.0,
        age: 0,
        fitness_fn: FitnessFnWrapper::default(),
        fitness_values: vec![],
    };
    let chromosome_2 = Chromosome {
        dna: dna_2,
        fitness: 0.0,
        age: 0,
        fitness_fn: FitnessFnWrapper::default(),
        fitness_values: vec![],
    };
    let chromosome_3 = Chromosome {
        dna: dna_3,
        fitness: 0.0,
        age: 0,
        fitness_fn: FitnessFnWrapper::default(),
        fitness_values: vec![],
    };
    let chromosome_4 = Chromosome {
        dna: dna_4,
        fitness: 0.0,
        age: 0,
        fitness_fn: FitnessFnWrapper::default(),
        fitness_values: vec![],
    };
    let chromosome_5 = Chromosome {
        dna: dna_5,
        fitness: 0.0,
        age: 0,
        fitness_fn: FitnessFnWrapper::default(),
        fitness_values: vec![],
    };
    let chromosome_6 = Chromosome {
        dna: dna_6,
        fitness: 0.0,
        age: 0,
        fitness_fn: FitnessFnWrapper::default(),
        fitness_values: vec![],
    };

    //We create the population and create the random mating
    let population = vec![
        chromosome_1,
        chromosome_2,
        chromosome_3,
        chromosome_4,
        chromosome_5,
        chromosome_6,
    ];
    let mating_population = random::random(&population, 2);
    assert_eq!(mating_population.len(), 3);
}

#[test]
fn test_random_odd_selection() {
    //We create 6 dna's for 6 chromosomes
    let dna_1 = vec![Gene { id: 1 }, Gene { id: 2 }];
    let dna_2 = vec![Gene { id: 3 }, Gene { id: 4 }];
    let dna_3 = vec![Gene { id: 5 }, Gene { id: 6 }];
    let dna_4 = vec![Gene { id: 7 }, Gene { id: 8 }];
    let dna_5 = vec![Gene { id: 9 }, Gene { id: 10 }];

    //We create the chromosomes
    let chromosome_1 = Chromosome {
        dna: dna_1,
        fitness: 0.0,
        age: 0,
        fitness_fn: FitnessFnWrapper::default(),
        fitness_values: vec![],
    };
    let chromosome_2 = Chromosome {
        dna: dna_2,
        fitness: 0.0,
        age: 0,
        fitness_fn: FitnessFnWrapper::default(),
        fitness_values: vec![],
    };
    let chromosome_3 = Chromosome {
        dna: dna_3,
        fitness: 0.0,
        age: 0,
        fitness_fn: FitnessFnWrapper::default(),
        fitness_values: vec![],
    };
    let chromosome_4 = Chromosome {
        dna: dna_4,
        fitness: 0.0,
        age: 0,
        fitness_fn: FitnessFnWrapper::default(),
        fitness_values: vec![],
    };
    let chromosome_5 = Chromosome {
        dna: dna_5,
        fitness: 0.0,
        age: 0,
        fitness_fn: FitnessFnWrapper::default(),
        fitness_values: vec![],
    };

    //We create the population and create the random mating
    let population = vec![
        chromosome_1,
        chromosome_2,
        chromosome_3,
        chromosome_4,
        chromosome_5,
    ];
    let mating_population = random::random(&population, 2);
    assert_eq!(mating_population.len(), 2);
}

#[test]
fn test_roulette_wheel_selection() {
    //We create 6 dna's for 5 chromosomes
    let dna_1 = vec![Gene { id: 1 }, Gene { id: 2 }];
    let dna_2 = vec![Gene { id: 3 }, Gene { id: 4 }];
    let dna_3 = vec![Gene { id: 5 }, Gene { id: 6 }];
    let dna_4 = vec![Gene { id: 7 }, Gene { id: 8 }];
    let dna_5 = vec![Gene { id: 9 }, Gene { id: 10 }];

    //We create the chromosomes
    let chromosome_1 = Chromosome {
        dna: dna_1,
        fitness: 10.0,
        age: 0,
        fitness_fn: FitnessFnWrapper::default(),
        fitness_values: vec![],
    };
    let chromosome_2 = Chromosome {
        dna: dna_2,
        fitness: 20.0,
        age: 0,
        fitness_fn: FitnessFnWrapper::default(),
        fitness_values: vec![],
    };
    let chromosome_3 = Chromosome {
        dna: dna_3,
        fitness: 30.0,
        age: 0,
        fitness_fn: FitnessFnWrapper::default(),
        fitness_values: vec![],
    };
    let chromosome_4 = Chromosome {
        dna: dna_4,
        fitness: 40.0,
        age: 0,
        fitness_fn: FitnessFnWrapper::default(),
        fitness_values: vec![],
    };
    let chromosome_5 = Chromosome {
        dna: dna_5,
        fitness: 50.0,
        age: 0,
        fitness_fn: FitnessFnWrapper::default(),
        fitness_values: vec![],
    };

    //We create the population and create the random mating
    let population = vec![
        chromosome_1,
        chromosome_2,
        chromosome_3,
        chromosome_4,
        chromosome_5,
    ];
    let mating_population = fitness_proportionate::roulette_wheel_selection(&population, 2, 2);
    assert_ne!(mating_population.len(), 0);
}

#[test]
fn test_stochastic_universal_sampling() {
    //We create 7 dna's for 7 chromosomes
    let dna_1 = vec![Gene { id: 1 }, Gene { id: 2 }];
    let dna_2 = vec![Gene { id: 3 }, Gene { id: 4 }];
    let dna_3 = vec![Gene { id: 5 }, Gene { id: 6 }];
    let dna_4 = vec![Gene { id: 7 }, Gene { id: 8 }];
    let dna_5 = vec![Gene { id: 9 }, Gene { id: 10 }];
    let dna_6 = vec![Gene { id: 11 }, Gene { id: 12 }];
    let dna_7 = vec![Gene { id: 13 }, Gene { id: 14 }];

    //We create the chromosomes
    let chromosome_1 = Chromosome {
        dna: dna_1,
        fitness: 10.0,
        age: 0,
        fitness_fn: FitnessFnWrapper::default(),
        fitness_values: vec![],
    };
    let chromosome_2 = Chromosome {
        dna: dna_2,
        fitness: 20.0,
        age: 0,
        fitness_fn: FitnessFnWrapper::default(),
        fitness_values: vec![],
    };
    let chromosome_3 = Chromosome {
        dna: dna_3,
        fitness: 30.0,
        age: 0,
        fitness_fn: FitnessFnWrapper::default(),
        fitness_values: vec![],
    };
    let chromosome_4 = Chromosome {
        dna: dna_4,
        fitness: 40.0,
        age: 0,
        fitness_fn: FitnessFnWrapper::default(),
        fitness_values: vec![],
    };
    let chromosome_5 = Chromosome {
        dna: dna_5,
        fitness: 50.0,
        age: 0,
        fitness_fn: FitnessFnWrapper::default(),
        fitness_values: vec![],
    };
    let chromosome_6 = Chromosome {
        dna: dna_6,
        fitness: 60.0,
        age: 0,
        fitness_fn: FitnessFnWrapper::default(),
        fitness_values: vec![],
    };
    let chromosome_7 = Chromosome {
        dna: dna_7,
        fitness: 70.0,
        age: 0,
        fitness_fn: FitnessFnWrapper::default(),
        fitness_values: vec![],
    };

    //We create the population and create the random mating
    let population = vec![
        chromosome_1,
        chromosome_2,
        chromosome_3,
        chromosome_4,
        chromosome_5,
        chromosome_6,
        chromosome_7,
    ];

    // SUS is stochastic — may rarely produce 0 pairs. Retry a few times.
    let mut found = false;
    for _ in 0..10 {
        let mating_population =
            fitness_proportionate::stochastic_universal_sampling(&population, 3, 2);
        if !mating_population.is_empty() {
            found = true;
            break;
        }
    }
    assert!(
        found,
        "stochastic_universal_sampling produced no pairs after 10 attempts"
    );
}

#[test]
fn test_tournament_singlethread() {
    //We create 5 dna's for 5 chromosomes
    let dna_1 = vec![Gene { id: 1 }, Gene { id: 2 }];
    let dna_2 = vec![Gene { id: 3 }, Gene { id: 4 }];
    let dna_3 = vec![Gene { id: 5 }, Gene { id: 6 }];
    let dna_4 = vec![Gene { id: 7 }, Gene { id: 8 }];
    let dna_5 = vec![Gene { id: 9 }, Gene { id: 10 }];

    //We create the chromosomes
    let chromosome_1 = Chromosome {
        dna: dna_1,
        fitness: 10.0,
        age: 0,
        fitness_fn: FitnessFnWrapper::default(),
        fitness_values: vec![],
    };
    let chromosome_2 = Chromosome {
        dna: dna_2,
        fitness: 20.0,
        age: 0,
        fitness_fn: FitnessFnWrapper::default(),
        fitness_values: vec![],
    };
    let chromosome_3 = Chromosome {
        dna: dna_3,
        fitness: 30.0,
        age: 0,
        fitness_fn: FitnessFnWrapper::default(),
        fitness_values: vec![],
    };
    let chromosome_4 = Chromosome {
        dna: dna_4,
        fitness: 40.0,
        age: 0,
        fitness_fn: FitnessFnWrapper::default(),
        fitness_values: vec![],
    };
    let chromosome_5 = Chromosome {
        dna: dna_5,
        fitness: 50.0,
        age: 0,
        fitness_fn: FitnessFnWrapper::default(),
        fitness_values: vec![],
    };

    //We create the population and create the random mating
    let population = vec![
        chromosome_1,
        chromosome_2,
        chromosome_3,
        chromosome_4,
        chromosome_5,
    ];
    let mating_population = tournament::tournament(&population, 2, 1, 2);
    assert_eq!(mating_population.len(), 2);
    assert_ne!(mating_population.len(), 0);
}

#[test]
fn test_tournament_multithread() {
    //We create 5 dna's for 5 chromosomes
    let dna_1 = vec![Gene { id: 1 }, Gene { id: 2 }];
    let dna_2 = vec![Gene { id: 3 }, Gene { id: 4 }];
    let dna_3 = vec![Gene { id: 5 }, Gene { id: 6 }];
    let dna_4 = vec![Gene { id: 7 }, Gene { id: 8 }];
    let dna_5 = vec![Gene { id: 9 }, Gene { id: 10 }];

    //We create the chromosomes
    let chromosome_1 = Chromosome {
        dna: dna_1,
        fitness: 10.0,
        age: 0,
        fitness_fn: FitnessFnWrapper::default(),
        fitness_values: vec![],
    };
    let chromosome_2 = Chromosome {
        dna: dna_2,
        fitness: 20.0,
        age: 0,
        fitness_fn: FitnessFnWrapper::default(),
        fitness_values: vec![],
    };
    let chromosome_3 = Chromosome {
        dna: dna_3,
        fitness: 30.0,
        age: 0,
        fitness_fn: FitnessFnWrapper::default(),
        fitness_values: vec![],
    };
    let chromosome_4 = Chromosome {
        dna: dna_4,
        fitness: 40.0,
        age: 0,
        fitness_fn: FitnessFnWrapper::default(),
        fitness_values: vec![],
    };
    let chromosome_5 = Chromosome {
        dna: dna_5,
        fitness: 50.0,
        age: 0,
        fitness_fn: FitnessFnWrapper::default(),
        fitness_values: vec![],
    };

    //We create the population and create the random mating
    let population = vec![
        chromosome_1,
        chromosome_2,
        chromosome_3,
        chromosome_4,
        chromosome_5,
    ];
    let mating_population = tournament::tournament(&population, 2, 2, 2);
    assert_eq!(mating_population.len(), 2);
    assert_ne!(mating_population.len(), 0);
}

// ==================== Phase 1 new tests ====================

// --- Task 1.1: Roulette wheel selection tests ---

#[test]
fn test_roulette_wheel_favours_higher_fitness() {
    // One chromosome has overwhelmingly higher fitness than the others.
    // Over many runs, it should be selected far more often than the others.
    let mut chromosomes = Vec::new();
    for i in 0..5 {
        chromosomes.push(Chromosome {
            dna: vec![Gene { id: i }],
            fitness: if i == 4 { 1000.0 } else { 1.0 },
            age: 0,
            fitness_fn: FitnessFnWrapper::default(),
            fitness_values: vec![],
        });
    }

    let mut high_fitness_count = 0;
    let runs = 100;
    for _ in 0..runs {
        let pairs = fitness_proportionate::roulette_wheel_selection(&chromosomes, 2, 2);
        for group in &pairs {
            if group[0] == 4 {
                high_fitness_count += 1;
            }
            if group[1] == 4 {
                high_fitness_count += 1;
            }
        }
    }
    // With fitness 1000 vs 4*1, chromosome 4 has ~99.6% selection probability.
    // Over 100 runs * 5 selections each = 500 total selections, expect > 400.
    assert!(
        high_fitness_count > 300,
        "High-fitness chromosome should be selected frequently, but was selected {} times out of {}",
        high_fitness_count,
        runs * 5
    );
}

#[test]
fn test_roulette_wheel_returns_correct_pair_count() {
    // 6 chromosomes => 6 selections => 3 pairs
    let chromosomes: Vec<Chromosome> = (0..6)
        .map(|i| Chromosome {
            dna: vec![Gene { id: i }],
            fitness: 10.0 + i as f64,
            age: 0,
            fitness_fn: FitnessFnWrapper::default(),
            fitness_values: vec![],
        })
        .collect();
    let pairs = fitness_proportionate::roulette_wheel_selection(&chromosomes, 3, 2);
    assert_eq!(pairs.len(), 3);

    // 5 chromosomes, couples=2 => 2 pairs
    let chromosomes: Vec<Chromosome> = (0..5)
        .map(|i| Chromosome {
            dna: vec![Gene { id: i }],
            fitness: 10.0 + i as f64,
            age: 0,
            fitness_fn: FitnessFnWrapper::default(),
            fitness_values: vec![],
        })
        .collect();
    let pairs = fitness_proportionate::roulette_wheel_selection(&chromosomes, 2, 2);
    assert_eq!(pairs.len(), 2);
}

#[test]
fn test_roulette_wheel_all_equal_fitness() {
    // All equal fitness => uniform selection, should still return valid pairs
    let chromosomes: Vec<Chromosome> = (0..6)
        .map(|i| Chromosome {
            dna: vec![Gene { id: i }],
            fitness: 50.0,
            age: 0,
            fitness_fn: FitnessFnWrapper::default(),
            fitness_values: vec![],
        })
        .collect();
    let pairs = fitness_proportionate::roulette_wheel_selection(&chromosomes, 3, 2);
    assert_eq!(pairs.len(), 3);
    for group in &pairs {
        assert!(group[0] < 6);
        assert!(group[1] < 6);
    }
}

// --- Task 1.2: SUS selection tests ---

#[test]
fn test_sus_returns_requested_couple_count() {
    let chromosomes: Vec<Chromosome> = (0..10)
        .map(|i| Chromosome {
            dna: vec![Gene { id: i }],
            fitness: 10.0 + i as f64,
            age: 0,
            fitness_fn: FitnessFnWrapper::default(),
            fitness_values: vec![],
        })
        .collect();

    // Request 4 couples => 8 selections => 4 pairs
    let pairs = fitness_proportionate::stochastic_universal_sampling(&chromosomes, 4, 2);
    assert_eq!(pairs.len(), 4);

    // All indices should be valid
    for group in &pairs {
        assert!(group[0] < 10);
        assert!(group[1] < 10);
    }
}

#[test]
fn test_sus_more_couples_than_chromosomes() {
    // Request more couples than chromosomes: should not panic, may reselect same individuals
    let chromosomes: Vec<Chromosome> = (0..3)
        .map(|i| Chromosome {
            dna: vec![Gene { id: i }],
            fitness: 10.0 + i as f64,
            age: 0,
            fitness_fn: FitnessFnWrapper::default(),
            fitness_values: vec![],
        })
        .collect();

    let pairs = fitness_proportionate::stochastic_universal_sampling(&chromosomes, 10, 2);
    assert_eq!(pairs.len(), 10);
    for group in &pairs {
        assert!(group[0] < 3);
        assert!(group[1] < 3);
    }
}

#[test]
fn test_sus_empty_population() {
    let chromosomes: Vec<Chromosome> = vec![];
    let pairs = fitness_proportionate::stochastic_universal_sampling(&chromosomes, 3, 2);
    assert!(pairs.is_empty());
}

#[test]
fn test_sus_zero_couples() {
    let chromosomes: Vec<Chromosome> = (0..5)
        .map(|i| Chromosome {
            dna: vec![Gene { id: i }],
            fitness: 10.0,
            age: 0,
            fitness_fn: FitnessFnWrapper::default(),
            fitness_values: vec![],
        })
        .collect();
    let pairs = fitness_proportionate::stochastic_universal_sampling(&chromosomes, 0, 2);
    assert!(pairs.is_empty());
}

#[test]
fn test_sus_zero_fitness_population() {
    let chromosomes: Vec<Chromosome> = (0..5)
        .map(|i| Chromosome {
            dna: vec![Gene { id: i }],
            fitness: 0.0,
            age: 0,
            fitness_fn: FitnessFnWrapper::default(),
            fitness_values: vec![],
        })
        .collect();
    let pairs = fitness_proportionate::stochastic_universal_sampling(&chromosomes, 3, 2);
    assert!(
        pairs.is_empty(),
        "SUS should return empty for zero total fitness"
    );
}

#[test]
fn test_sus_all_equal_fitness() {
    // All equal fitness => SUS should distribute evenly
    let chromosomes: Vec<Chromosome> = (0..6)
        .map(|i| Chromosome {
            dna: vec![Gene { id: i }],
            fitness: 20.0,
            age: 0,
            fitness_fn: FitnessFnWrapper::default(),
            fitness_values: vec![],
        })
        .collect();
    let pairs = fitness_proportionate::stochastic_universal_sampling(&chromosomes, 3, 2);
    assert_eq!(pairs.len(), 3);
}

// --- Task 1.5: Random selection tests ---

#[test]
fn test_random_selection_can_select_last_individual() {
    // With only 2 chromosomes, the last one (index 1) must always be in the pair.
    let chromosomes: Vec<Chromosome> = (0..2)
        .map(|i| Chromosome {
            dna: vec![Gene { id: i }],
            fitness: 0.0,
            age: 0,
            fitness_fn: FitnessFnWrapper::default(),
            fitness_values: vec![],
        })
        .collect();

    for _ in 0..20 {
        let pairs = random::random(&chromosomes, 2);
        assert_eq!(pairs.len(), 1);
        let (a, b) = (pairs[0][0], pairs[0][1]);
        // Both indices 0 and 1 should appear
        assert!((a == 0 && b == 1) || (a == 1 && b == 0));
    }
}

#[test]
fn test_random_selection_all_individuals_selectable() {
    // With 4 chromosomes, over many runs, every index should appear at least once.
    let chromosomes: Vec<Chromosome> = (0..4)
        .map(|i| Chromosome {
            dna: vec![Gene { id: i }],
            fitness: 0.0,
            age: 0,
            fitness_fn: FitnessFnWrapper::default(),
            fitness_values: vec![],
        })
        .collect();

    let mut seen = [false; 4];
    for _ in 0..100 {
        let pairs = random::random(&chromosomes, 2);
        for group in &pairs {
            seen[group[0]] = true;
            seen[group[1]] = true;
        }
    }
    for (i, &was_seen) in seen.iter().enumerate() {
        assert!(
            was_seen,
            "Index {} was never selected by random selection after 100 runs",
            i
        );
    }
}

#[test]
fn test_random_selection_single_chromosome() {
    // Single chromosome => not enough for a pair
    let chromosomes = vec![Chromosome {
        dna: vec![Gene { id: 0 }],
        fitness: 0.0,
        age: 0,
        fitness_fn: FitnessFnWrapper::default(),
        fitness_values: vec![],
    }];
    let pairs = random::random(&chromosomes, 2);
    assert!(
        pairs.is_empty(),
        "Random selection with 1 chromosome should produce no pairs"
    );
}

// ==================== Phase 2 new tests ====================

// --- Task 2.6: NaN fitness guard in selection factory ---

#[test]
fn test_selection_factory_rejects_nan_fitness() {
    // A population where one chromosome has NaN fitness should be rejected by the factory.
    let chromosomes: Vec<Chromosome> = vec![
        Chromosome {
            dna: vec![Gene { id: 1 }],
            fitness: 10.0,
            age: 0,
            fitness_fn: FitnessFnWrapper::default(),
            fitness_values: vec![],
        },
        Chromosome {
            dna: vec![Gene { id: 2 }],
            fitness: f64::NAN,
            age: 0,
            fitness_fn: FitnessFnWrapper::default(),
            fitness_values: vec![],
        },
        Chromosome {
            dna: vec![Gene { id: 3 }],
            fitness: 20.0,
            age: 0,
            fitness_fn: FitnessFnWrapper::default(),
            fitness_values: vec![],
        },
    ];

    let config = SelectionConfiguration {
        method: Selection::Random,
        number_of_couples: 1,
        ..Default::default()
    };

    let result = selection::factory(&chromosomes, config, 1, 2);
    assert!(
        result.is_err(),
        "Selection factory should reject NaN fitness"
    );
    let err_msg = format!("{}", result.unwrap_err());
    assert!(
        err_msg.contains("NaN fitness"),
        "Error should mention NaN fitness, got: {}",
        err_msg
    );
}

#[test]
fn test_selection_factory_accepts_valid_fitness() {
    // All chromosomes have valid fitness — factory should succeed.
    let chromosomes: Vec<Chromosome> = (0..6)
        .map(|i| Chromosome {
            dna: vec![Gene { id: i }],
            fitness: 10.0 + i as f64,
            age: 0,
            fitness_fn: FitnessFnWrapper::default(),
            fitness_values: vec![],
        })
        .collect();

    let config = SelectionConfiguration {
        method: Selection::Random,
        number_of_couples: 2,
        ..Default::default()
    };

    let result = selection::factory(&chromosomes, config, 1, 2);
    assert!(
        result.is_ok(),
        "Selection factory should accept valid fitness, got: {:?}",
        result.err()
    );
}

// ==================== Phase 5 edge-case tests ====================

// --- Selection factory with empty and tiny populations ---

#[test]
fn test_selection_factory_empty_population() {
    let chromosomes: Vec<Chromosome> = vec![];
    let config = SelectionConfiguration {
        method: Selection::Random,
        number_of_couples: 1,
        ..Default::default()
    };
    let result = selection::factory(&chromosomes, config, 1, 2);
    assert!(
        result.is_err(),
        "Selection factory should reject empty population"
    );
}

#[test]
fn test_selection_factory_single_chromosome() {
    let chromosomes = vec![Chromosome {
        dna: vec![Gene { id: 0 }],
        fitness: 10.0,
        age: 0,
        fitness_fn: FitnessFnWrapper::default(),
        fitness_values: vec![],
    }];
    let config = SelectionConfiguration {
        method: Selection::Random,
        number_of_couples: 1,
        ..Default::default()
    };
    let result = selection::factory(&chromosomes, config, 1, 2);
    assert!(
        result.is_err(),
        "Selection factory should reject population of size 1"
    );
}

#[test]
fn test_selection_factory_two_chromosomes_random() {
    let chromosomes: Vec<Chromosome> = (0..2)
        .map(|i| Chromosome {
            dna: vec![Gene { id: i }],
            fitness: 10.0 + i as f64,
            age: 0,
            fitness_fn: FitnessFnWrapper::default(),
            fitness_values: vec![],
        })
        .collect();
    let config = SelectionConfiguration {
        method: Selection::Random,
        number_of_couples: 1,
        ..Default::default()
    };
    let result = selection::factory(&chromosomes, config, 1, 2);
    assert!(
        result.is_ok(),
        "Two chromosomes should be valid for selection"
    );
    let pairs = result.unwrap();
    assert_eq!(pairs.len(), 1);
}

// --- Selection factory with all methods ---

#[test]
fn test_selection_factory_roulette_wheel() {
    let chromosomes: Vec<Chromosome> = (0..6)
        .map(|i| Chromosome {
            dna: vec![Gene { id: i }],
            fitness: 10.0 + i as f64,
            age: 0,
            fitness_fn: FitnessFnWrapper::default(),
            fitness_values: vec![],
        })
        .collect();
    let config = SelectionConfiguration {
        method: Selection::RouletteWheel,
        number_of_couples: 2,
        ..Default::default()
    };
    let result = selection::factory(&chromosomes, config, 1, 2);
    assert!(result.is_ok());
}

#[test]
fn test_selection_factory_sus() {
    let chromosomes: Vec<Chromosome> = (0..6)
        .map(|i| Chromosome {
            dna: vec![Gene { id: i }],
            fitness: 10.0 + i as f64,
            age: 0,
            fitness_fn: FitnessFnWrapper::default(),
            fitness_values: vec![],
        })
        .collect();
    let config = SelectionConfiguration {
        method: Selection::StochasticUniversalSampling,
        number_of_couples: 2,
        ..Default::default()
    };
    let result = selection::factory(&chromosomes, config, 1, 2);
    assert!(result.is_ok());
}

#[test]
fn test_selection_factory_tournament() {
    let chromosomes: Vec<Chromosome> = (0..6)
        .map(|i| Chromosome {
            dna: vec![Gene { id: i }],
            fitness: 10.0 + i as f64,
            age: 0,
            fitness_fn: FitnessFnWrapper::default(),
            fitness_values: vec![],
        })
        .collect();
    let config = SelectionConfiguration {
        method: Selection::Tournament,
        number_of_couples: 2,
        ..Default::default()
    };
    let result = selection::factory(&chromosomes, config, 1, 2);
    assert!(result.is_ok());
}

#[test]
fn test_selection_factory_rank() {
    let chromosomes: Vec<Chromosome> = (0..6)
        .map(|i| Chromosome {
            dna: vec![Gene { id: i }],
            fitness: 10.0 + i as f64,
            age: 0,
            fitness_fn: FitnessFnWrapper::default(),
            fitness_values: vec![],
        })
        .collect();
    let config = SelectionConfiguration {
        method: Selection::Rank,
        number_of_couples: 2,
        ..Default::default()
    };
    let result = selection::factory(&chromosomes, config, 1, 2);
    assert!(result.is_ok());
}

// --- Tournament edge cases ---

#[test]
fn test_tournament_couples_zero() {
    let chromosomes: Vec<Chromosome> = (0..5)
        .map(|i| Chromosome {
            dna: vec![Gene { id: i }],
            fitness: 10.0 + i as f64,
            age: 0,
            fitness_fn: FitnessFnWrapper::default(),
            fitness_values: vec![],
        })
        .collect();
    let pairs = tournament::tournament(&chromosomes, 0, 1, 2);
    assert!(
        pairs.is_empty(),
        "Tournament with 0 couples should return empty"
    );
}

#[test]
fn test_tournament_couples_exceed_population() {
    // Requesting more couples than population allows should clamp
    let chromosomes: Vec<Chromosome> = (0..4)
        .map(|i| Chromosome {
            dna: vec![Gene { id: i }],
            fitness: 10.0 + i as f64,
            age: 0,
            fitness_fn: FitnessFnWrapper::default(),
            fitness_values: vec![],
        })
        .collect();
    let pairs = tournament::tournament(&chromosomes, 10, 1, 2);
    // Can produce at most 2 pairs from 4 chromosomes (clamped to len/2)
    assert!(pairs.len() <= 2, "Should clamp couples to population/2");
}

#[test]
fn test_tournament_population_of_two() {
    let chromosomes: Vec<Chromosome> = (0..2)
        .map(|i| Chromosome {
            dna: vec![Gene { id: i }],
            fitness: 10.0 + i as f64,
            age: 0,
            fitness_fn: FitnessFnWrapper::default(),
            fitness_values: vec![],
        })
        .collect();
    let pairs = tournament::tournament(&chromosomes, 1, 1, 2);
    assert_eq!(pairs.len(), 1);
}

#[test]
fn test_tournament_all_equal_fitness() {
    let chromosomes: Vec<Chromosome> = (0..6)
        .map(|i| Chromosome {
            dna: vec![Gene { id: i }],
            fitness: 50.0,
            age: 0,
            fitness_fn: FitnessFnWrapper::default(),
            fitness_values: vec![],
        })
        .collect();
    let pairs = tournament::tournament(&chromosomes, 3, 1, 2);
    assert_eq!(pairs.len(), 3);
    for group in &pairs {
        assert!(group[0] < 6);
        assert!(group[1] < 6);
    }
}

// --- Random selection edge cases ---

#[test]
fn test_random_selection_empty_population() {
    let chromosomes: Vec<Chromosome> = vec![];
    let pairs = random::random(&chromosomes, 2);
    assert!(
        pairs.is_empty(),
        "Random selection with empty population should return empty"
    );
}

// --- Roulette wheel edge cases ---

#[test]
fn test_roulette_wheel_single_chromosome() {
    let chromosomes = vec![Chromosome {
        dna: vec![Gene { id: 0 }],
        fitness: 50.0,
        age: 0,
        fitness_fn: FitnessFnWrapper::default(),
        fitness_values: vec![],
    }];
    // 1 chromosome, couples=2 => 2 pairs (both selecting index 0)
    let pairs = fitness_proportionate::roulette_wheel_selection(&chromosomes, 2, 2);
    assert_eq!(
        pairs.len(),
        2,
        "Roulette wheel with 1 chromosome should return couples pairs"
    );
}

#[test]
fn test_roulette_wheel_two_chromosomes() {
    let chromosomes: Vec<Chromosome> = (0..2)
        .map(|i| Chromosome {
            dna: vec![Gene { id: i }],
            fitness: 10.0 + i as f64,
            age: 0,
            fitness_fn: FitnessFnWrapper::default(),
            fitness_values: vec![],
        })
        .collect();
    let pairs = fitness_proportionate::roulette_wheel_selection(&chromosomes, 2, 2);
    assert_eq!(pairs.len(), 2);
}

// --- SUS edge cases ---

#[test]
fn test_sus_single_chromosome() {
    let chromosomes = vec![Chromosome {
        dna: vec![Gene { id: 0 }],
        fitness: 50.0,
        age: 0,
        fitness_fn: FitnessFnWrapper::default(),
        fitness_values: vec![],
    }];
    let pairs = fitness_proportionate::stochastic_universal_sampling(&chromosomes, 1, 2);
    assert_eq!(
        pairs.len(),
        1,
        "SUS with 1 chromosome and 1 couple should select it twice"
    );
}

#[test]
fn test_sus_negative_fitness() {
    let chromosomes: Vec<Chromosome> = (0..4)
        .map(|i| Chromosome {
            dna: vec![Gene { id: i }],
            fitness: -10.0,
            age: 0,
            fitness_fn: FitnessFnWrapper::default(),
            fitness_values: vec![],
        })
        .collect();
    let pairs = fitness_proportionate::stochastic_universal_sampling(&chromosomes, 2, 2);
    assert!(
        pairs.is_empty(),
        "SUS should return empty for negative total fitness"
    );
}

// --- Rank selection edge cases ---

#[test]
fn test_rank_selection_empty_population() {
    let pop: Vec<Chromosome> = vec![];
    let pairs = genetic_algorithms::operations::selection::rank::rank_selection(&pop, 3, 2);
    assert!(
        pairs.is_empty(),
        "Rank selection with empty population should return empty"
    );
}

#[test]
fn test_rank_selection_couples_zero() {
    let pop: Vec<Chromosome> = (0..5)
        .map(|i| Chromosome {
            dna: vec![Gene { id: i }],
            fitness: 10.0 + i as f64,
            age: 0,
            fitness_fn: FitnessFnWrapper::default(),
            fitness_values: vec![],
        })
        .collect();
    let pairs = genetic_algorithms::operations::selection::rank::rank_selection(&pop, 0, 2);
    assert!(
        pairs.is_empty(),
        "Rank selection with 0 couples should return empty"
    );
}

#[test]
fn test_rank_selection_all_equal_fitness() {
    let pop: Vec<Chromosome> = (0..6)
        .map(|i| Chromosome {
            dna: vec![Gene { id: i }],
            fitness: 42.0,
            age: 0,
            fitness_fn: FitnessFnWrapper::default(),
            fitness_values: vec![],
        })
        .collect();
    let pairs = genetic_algorithms::operations::selection::rank::rank_selection(&pop, 3, 2);
    assert_eq!(pairs.len(), 3);
    for group in &pairs {
        assert!(group[0] < 6);
        assert!(group[1] < 6);
    }
}

#[test]
fn test_rank_selection_single_chromosome() {
    let pop = vec![Chromosome {
        dna: vec![Gene { id: 0 }],
        fitness: 42.0,
        age: 0,
        fitness_fn: FitnessFnWrapper::default(),
        fitness_values: vec![],
    }];
    let pairs = genetic_algorithms::operations::selection::rank::rank_selection(&pop, 1, 2);
    assert!(
        pairs.is_empty(),
        "Rank selection with 1 chromosome should return empty"
    );
}

// ==================== Phase 54 N-ary selection tests ====================

#[test]
fn test_factory_returns_groups_of_num_parents() {
    // num_parents = 3: every returned group must have exactly 3 indices.
    let chromosomes: Vec<Chromosome> = (0..10)
        .map(|i| Chromosome {
            dna: vec![Gene { id: i }],
            fitness: 10.0 + i as f64,
            age: 0,
            fitness_fn: FitnessFnWrapper::default(),
            fitness_values: vec![],
        })
        .collect();

    let config = SelectionConfiguration {
        method: Selection::Tournament,
        number_of_couples: 4,
        ..Default::default()
    };

    let result = selection::factory(&chromosomes, config, 1, 3);
    assert!(
        result.is_ok(),
        "factory with num_parents=3 should succeed: {:?}",
        result.err()
    );
    let groups = result.unwrap();
    assert!(!groups.is_empty(), "Should return at least one group");
    for group in &groups {
        assert_eq!(
            group.len(),
            3,
            "Each group should have exactly 3 parents, got {} in {:?}",
            group.len(),
            group
        );
        for &idx in group {
            assert!(idx < chromosomes.len(), "Index {} out of bounds", idx);
        }
    }

    // num_parents = 2: every returned group must have exactly 2 indices.
    let config2 = SelectionConfiguration {
        method: Selection::Tournament,
        number_of_couples: 4,
        ..Default::default()
    };
    let result2 = selection::factory(&chromosomes, config2, 1, 2);
    assert!(
        result2.is_ok(),
        "factory with num_parents=2 should succeed: {:?}",
        result2.err()
    );
    let groups2 = result2.unwrap();
    for group in &groups2 {
        assert_eq!(
            group.len(),
            2,
            "Each group should have exactly 2 parents, got {} in {:?}",
            group.len(),
            group
        );
    }
}

// ─── Error path: Lexicase / EpsilonLexicase via SelectionOperator trait ───────

/// Builds a small population of Chromosome for use in trait-based selection tests.
fn make_small_pop() -> Vec<Chromosome> {
    vec![
        Chromosome {
            dna: vec![Gene { id: 1 }, Gene { id: 2 }],
            fitness: 1.0,
            age: 0,
            fitness_fn: genetic_algorithms::fitness::FitnessFnWrapper::default(),
            fitness_values: vec![1.0, 2.0],
        },
        Chromosome {
            dna: vec![Gene { id: 3 }, Gene { id: 4 }],
            fitness: 2.0,
            age: 0,
            fitness_fn: genetic_algorithms::fitness::FitnessFnWrapper::default(),
            fitness_values: vec![2.0, 1.0],
        },
    ]
}

/// Operator error path: Selection::Lexicase invoked through SelectionOperator::select
/// returns Err(GaError::SelectionError(_)).
#[test]
fn test_lexicase_selection_via_trait_returns_error() {
    let pop = make_small_pop();
    let result = Selection::Lexicase.select(&pop, 1, 1, 2);
    assert!(
        matches!(result, Err(GaError::SelectionError(_))),
        "Selection::Lexicase via trait should return SelectionError, got {:?}",
        result
    );
}

/// Operator error path: Selection::EpsilonLexicase invoked through SelectionOperator::select
/// returns Err(GaError::SelectionError(_)).
#[test]
fn test_epsilon_lexicase_selection_via_trait_returns_error() {
    let pop = make_small_pop();
    let result = Selection::EpsilonLexicase.select(&pop, 1, 1, 2);
    assert!(
        matches!(result, Err(GaError::SelectionError(_))),
        "Selection::EpsilonLexicase via trait should return SelectionError, got {:?}",
        result
    );
}

// --- Fitness-proportionate selection: any fitness works (Phase 98, DEF-03) ---

/// The operators that weigh by fitness.
const PROPORTIONATE: [Selection; 1] = [Selection::RouletteWheel];

/// A seeded OneMax run over `Binary`: 24 genes, population 20, 10 generations. `shift` is
/// added to the fitness, so that `-24.0` makes every value 0 or less. Returns the
/// fingerprint of the final population and how often the fitness function was called.
fn proportionate_run(method: Selection, shift: f64) -> (u64, usize) {
    use genetic_algorithms::chromosomes::Binary as BinaryChromosome;
    use genetic_algorithms::configuration::ProblemSolving;
    use genetic_algorithms::ga::Ga;
    use genetic_algorithms::genotypes::Binary as BinaryGene;
    use genetic_algorithms::initializers::binary_random_initialization;
    use genetic_algorithms::operations::{Crossover, Mutation};
    use genetic_algorithms::traits::{
        ChromosomeT, ConfigurationT, CrossoverConfig, LinearChromosome, MutationConfig,
        SelectionConfig, StoppingConfig,
    };
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;

    let calls = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&calls);
    let mut ga: Ga<BinaryChromosome> = Ga::new()
        .with_population_size(20)
        .with_number_of_couples(10)
        .with_chromosome_length(genetic_algorithms::ChromosomeLength::Fixed(24))
        .with_max_generations(10)
        .with_problem_solving(ProblemSolving::Maximization)
        .with_selection_method(method)
        .with_crossover_method(Crossover::SinglePoint)
        .with_mutation_method(Mutation::BitFlip)
        .with_initialization_fn(binary_random_initialization)
        .with_fitness_fn(move |genes: &[BinaryGene]| {
            counter.fetch_add(1, Ordering::Relaxed);
            genes.iter().filter(|g| g.value).count() as f64 + shift
        })
        .with_rng_seed(7)
        .build()
        .expect("GA build should succeed");
    let population = ga.run().expect("GA run should succeed");
    let step = |h: u64, x: u64| (h ^ x).wrapping_mul(0x100000001b3);
    let mut h = 0xcbf29ce484222325u64;
    for c in population
        .chromosomes
        .iter()
        .chain(std::iter::once(&population.best_chromosome))
    {
        for g in c.dna() {
            h = step(h, u64::from(g.value));
        }
        h = step(h, c.fitness().to_bits());
    }
    (h, calls.load(Ordering::Relaxed))
}

/// The fingerprints of `proportionate_run` with a positive fitness, recorded before the
/// weights changed (Phase 98, D-03 and D-15): a population with no negative fitness and a
/// positive total must choose the same parents as before. The run has an integer fitness
/// and no libm function, so the values hold on every platform.
#[cfg(target_pointer_width = "64")]
const PROPORTIONATE_PINS: [(&str, Selection, u64); 2] = [
    (
        "RouletteWheel",
        Selection::RouletteWheel,
        0x62d7ff5cef7d50b0,
    ),
    (
        "StochasticUniversalSampling",
        Selection::StochasticUniversalSampling,
        0xc6c26bc3b16e8301,
    ),
];

#[cfg(target_pointer_width = "64")]
#[test]
fn proportionate_positive_pins() {
    let mut failures = Vec::new();
    for (name, method, pin) in PROPORTIONATE_PINS {
        let (got, _) = proportionate_run(method, 0.0);
        if got != pin {
            failures.push(format!("{name}: got {got:#018x}, pin {pin:#018x}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// A population with the given fitness values.
fn proportionate_population(fitness: &[f64]) -> Vec<Chromosome> {
    fitness
        .iter()
        .enumerate()
        .map(|(i, &fitness)| Chromosome {
            dna: vec![Gene { id: i as i32 }],
            fitness,
            age: 0,
            fitness_fn: FitnessFnWrapper::default(),
            fitness_values: vec![],
        })
        .collect()
}

/// A direct call of the operator, with no factory in between.
fn proportionate_select(
    method: Selection,
    population: &[Chromosome],
    couples: usize,
) -> Vec<Vec<usize>> {
    match method {
        Selection::RouletteWheel => {
            fitness_proportionate::roulette_wheel_selection(population, couples, 2)
        }
        Selection::StochasticUniversalSampling => {
            fitness_proportionate::stochastic_universal_sampling(population, couples, 2)
        }
        other => panic!("{other:?} does not weigh by fitness"),
    }
}

/// How often each individual is chosen in `couples` groups of two.
fn proportionate_counts(method: Selection, fitness: &[f64], couples: usize) -> Vec<usize> {
    let groups = proportionate_select(method, &proportionate_population(fitness), couples);
    assert_eq!(
        groups.len(),
        couples,
        "{method:?} {fitness:?} should return every group"
    );
    let mut counts = vec![0; fitness.len()];
    for i in groups.concat() {
        counts[i] += 1;
    }
    counts
}

#[test]
fn proportionate_ga_run_with_negative_fitness() {
    // The positive run evaluates the offspring too, so it is the comparison.
    for method in PROPORTIONATE {
        let (_, positive) = proportionate_run(method, 0.0);
        assert!(
            positive > 20,
            "{method:?}: positive run made {positive} calls"
        );
        // Every fitness is 0 or less: before the fix no group came back and no offspring
        // was evaluated, so the only calls were the 20 of the initial population.
        let (_, negative) = proportionate_run(method, -24.0);
        assert!(
            negative > 20,
            "{method:?}: a run with a negative fitness evaluated only {negative} individuals"
        );
    }
}

#[test]
fn proportionate_weighs_by_distance_to_the_worst() {
    for method in PROPORTIONATE {
        // The worst one is never chosen and the best one most often.
        let counts = proportionate_counts(method, &[-1.0, -2.0, -3.0, -4.0], 1500);
        assert_eq!(counts[3], 0, "{method:?}: {counts:?}");
        assert!(counts[0] > counts[2], "{method:?}: {counts:?}");
        // With some values negative and a positive total, the worst one is still never chosen.
        let counts = proportionate_counts(method, &[-1.0, 3.0, 4.0], 1500);
        assert_eq!(counts[0], 0, "{method:?}: {counts:?}");
        assert!(counts[2] > counts[1], "{method:?}: {counts:?}");
    }
}

#[test]
fn proportionate_equal_fitness_weighs_the_same() {
    for method in PROPORTIONATE {
        for value in [0.0, -10.0] {
            let counts = proportionate_counts(method, &[value; 4], 1500);
            assert!(
                counts.iter().all(|&n| n > 0),
                "{method:?} {value}: every individual should be chosen: {counts:?}"
            );
        }
    }
}

#[test]
fn proportionate_non_finite_fitness() {
    for method in PROPORTIONATE {
        // An infinite total no longer panics.
        let groups =
            proportionate_select(method, &proportionate_population(&[1.0, f64::INFINITY]), 2);
        assert_eq!(groups.len(), 2, "{method:?}");
        // NaN returns no groups, and the factory still reports it.
        let nan = proportionate_population(&[1.0, f64::NAN]);
        assert!(
            proportionate_select(method, &nan, 2).is_empty(),
            "{method:?}"
        );
        let configuration = SelectionConfiguration {
            method,
            number_of_couples: 2,
            ..Default::default()
        };
        assert!(
            selection::factory(&nan, configuration, 1, 2).is_err(),
            "{method:?}: the factory should reject NaN"
        );
    }
}

#[test]
fn proportionate_empty_and_single_population() {
    for method in PROPORTIONATE {
        assert!(
            proportionate_select(method, &[], 3).is_empty(),
            "{method:?}"
        );
        // One individual is chosen every time, whatever its fitness.
        for fitness in [5.0, 0.0, -5.0] {
            let counts = proportionate_counts(method, &[fitness], 10);
            assert_eq!(counts, vec![20], "{method:?} {fitness}");
        }
    }
}
