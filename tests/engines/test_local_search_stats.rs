//! Tests for LocalSearchStats and GenerationStats default/serialization behavior.

use genetic_algorithms::stats::{GenerationStats, LocalSearchStats};

#[test]
fn test_local_search_stats_default_all_zero() {
    let stats = LocalSearchStats::default();
    assert_eq!(stats.applied, 0);
    assert_eq!(stats.improved, 0);
    assert_eq!(stats.improvements, 0);
    assert_eq!(stats.best_delta, 0.0);
    assert_eq!(stats.evaluations, 0);
    assert_eq!(stats.elapsed, 0.0);
}

#[test]
fn test_generation_stats_default_compiles() {
    let stats = GenerationStats::default();
    assert_eq!(stats.generation, 0);
    assert_eq!(stats.best_fitness, 0.0);
    assert_eq!(stats.worst_fitness, 0.0);
    assert_eq!(stats.avg_fitness, 0.0);
    assert_eq!(stats.fitness_std_dev, 0.0);
    assert_eq!(stats.population_size, 0);
    assert_eq!(stats.diversity, 0.0);
    assert_eq!(stats.dynamic_mutation_probability, None);
    assert_eq!(stats.avg_node_count, 0.0);
    assert_eq!(stats.cache_hits, None);
    assert_eq!(stats.cache_misses, None);
    assert_eq!(stats.true_fitness_calls, None);
    assert_eq!(stats.local_search, None);
}

#[test]
fn test_generation_stats_from_fitness_values_local_search_none() {
    let stats = GenerationStats::from_fitness_values(0, &[1.0, 2.0, 3.0], true);
    assert_eq!(stats.local_search, None);
}

#[test]
fn test_generation_stats_from_fitness_values_empty_local_search_none() {
    let stats = GenerationStats::from_fitness_values(0, &[], true);
    assert_eq!(stats.local_search, None);
}

#[cfg(feature = "serde")]
mod serde_tests {
    use super::*;
    use serde_json;

    #[test]
    fn test_local_search_stats_serde_roundtrip() {
        let original = LocalSearchStats {
            applied: 10,
            improved: 3,
            improvements: 7,
            best_delta: 0.42,
            evaluations: 250,
            elapsed: 15.3,
        };

        let json = serde_json::to_string(&original).expect("serialize");
        let deserialized: LocalSearchStats = serde_json::from_str(&json).expect("deserialize");

        assert_eq!(deserialized.applied, original.applied);
        assert_eq!(deserialized.improved, original.improved);
        assert_eq!(deserialized.improvements, original.improvements);
        assert_eq!(deserialized.best_delta, original.best_delta);
        assert_eq!(deserialized.evaluations, original.evaluations);
        assert_eq!(deserialized.elapsed, original.elapsed);
    }

    #[test]
    fn test_local_search_stats_serde_default_fields() {
        // Test that missing fields deserialize to defaults (forward compatibility)
        let json = r#"{}"#;
        let deserialized: LocalSearchStats = serde_json::from_str(json).expect("deserialize empty");

        assert_eq!(deserialized.applied, 0);
        assert_eq!(deserialized.improved, 0);
        assert_eq!(deserialized.improvements, 0);
        assert_eq!(deserialized.best_delta, 0.0);
        assert_eq!(deserialized.evaluations, 0);
        assert_eq!(deserialized.elapsed, 0.0);
    }

    #[test]
    fn test_generation_stats_serde_roundtrip_with_local_search() {
        let original = GenerationStats {
            generation: 5,
            best_fitness: 1.5,
            worst_fitness: 3.2,
            avg_fitness: 2.1,
            fitness_std_dev: 0.8,
            population_size: 100,
            diversity: 0.8,
            dynamic_mutation_probability: Some(0.1),
            avg_node_count: 10.0,
            cache_hits: Some(50),
            cache_misses: Some(10),
            true_fitness_calls: Some(90),
            local_search: Some(LocalSearchStats {
                applied: 20,
                improved: 5,
                improvements: 12,
                best_delta: 0.75,
                evaluations: 400,
                elapsed: 25.5,
            }),
        };

        let json = serde_json::to_string(&original).expect("serialize");
        let deserialized: GenerationStats = serde_json::from_str(&json).expect("deserialize");

        assert_eq!(deserialized.generation, original.generation);
        assert_eq!(deserialized.best_fitness, original.best_fitness);
        assert_eq!(deserialized.local_search, original.local_search);
    }

    #[test]
    fn test_generation_stats_serde_roundtrip_local_search_none() {
        let original = GenerationStats {
            generation: 5,
            best_fitness: 1.5,
            worst_fitness: 3.2,
            avg_fitness: 2.1,
            fitness_std_dev: 0.8,
            population_size: 100,
            diversity: 0.8,
            dynamic_mutation_probability: Some(0.1),
            avg_node_count: 10.0,
            cache_hits: Some(50),
            cache_misses: Some(10),
            true_fitness_calls: Some(90),
            local_search: None,
        };

        let json = serde_json::to_string(&original).expect("serialize");
        let deserialized: GenerationStats = serde_json::from_str(&json).expect("deserialize");

        assert_eq!(deserialized.generation, original.generation);
        assert_eq!(deserialized.best_fitness, original.best_fitness);
        assert_eq!(deserialized.local_search, None);
    }

    #[test]
    fn test_generation_stats_serde_missing_local_search_field() {
        // Test backward compatibility: v3.0.0 checkpoints don't have local_search field
        let json = r#"{
            "generation": 5,
            "best_fitness": 1.5,
            "worst_fitness": 3.2,
            "avg_fitness": 2.1,
            "fitness_std_dev": 0.8,
            "population_size": 100,
            "diversity": 0.8,
            "dynamic_mutation_probability": 0.1,
            "avg_node_count": 10.0,
            "cache_hits": 50,
            "cache_misses": 10,
            "true_fitness_calls": 90
        }"#;
        let deserialized: GenerationStats = serde_json::from_str(json).expect("deserialize");

        assert_eq!(deserialized.generation, 5);
        assert_eq!(deserialized.local_search, None);
    }
}
