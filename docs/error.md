# Error Handling

> All fallible operations return `GaError`, a single enum covering configuration mistakes, operator failures, initialization problems, and I/O issues.

## Overview

The `GaError` enum is the single error type for the entire crate. All fallible operations return `Result<T, GaError>`, and the `?` operator works seamlessly for error propagation. The enum implements `std::error::Error` and `std::fmt::Display`.

## GaError Enum Variants

| Variant | Description | When It Occurs |
|---------|-------------|----------------|
| `ConfigurationError(String)` | Generic configuration error. | Missing or invalid parameters in GaConfiguration. |
| `ValidationError(String)` | Validation check failed. | DNA length mismatch, duplicate IDs. |
| `CrossoverError(String)` | Crossover operation failed. | An operator that the chromosome does not support. |
| `MutationError(String)` | Mutation operation failed. | Unsupported mutation for chromosome type. |
| `InitializationError(String)` | Population initialization failed. | Missing initialization function, gene creation failure. |
| `SelectionError(String)` | Selection operation failed. | Empty population, insufficient individuals. |
| `InvalidIslandConfiguration(String)` | Island model configuration error. | Invalid number of islands, migration parameters. |
| `InvalidNichingConfiguration(String)` | Niching configuration error. | Invalid sigma_share, alpha values. |
| `InvalidNsga2Configuration(String)` | NSGA-II configuration error. | Missing objectives, invalid population parameters. |
| `InvalidNsga3Configuration(String)` | NSGA-III configuration error. | Missing reference points, invalid num_objectives. |
| `InvalidMoeaDConfiguration(String)` | MOEA/D configuration error. | Missing weight vectors, invalid neighborhood settings. |
| `InvalidSpea2Configuration(String)` | SPEA2 configuration error. | Invalid archive_size, missing objectives. |
| `InvalidSmsEmoaConfiguration(String)` | SMS-EMOA configuration error. | Invalid hypervolume reference point. |
| `InvalidIbeaConfiguration(String)` | IBEA configuration error. | Missing objective functions. |
| `InvalidConstraintConfiguration(String)` | Constraint configuration error. | Negative penalty coefficients, invalid dynamic parameters. |
| `InvalidIndicatorConfiguration(String)` | Quality indicator configuration error. | Empty point sets, dimension mismatches. |
| `MigrationError(String)` | Island migration failed. | Migrant selection or transfer failure. |
| `CheckpointError(String)` | Checkpoint save/load failed. | I/O errors, serialization failures (requires `serde` feature). |
| `LocalSearchError(String)` | Local search operation failed. | Hill climbing failure, bounds violation. |
| `TreeDepthExceeded(String)` | GP tree depth limit violated. | Subtree crossover or mutation produced a tree deeper than `max_depth`. |
| `InternalError(String)` | An internal invariant was broken. | A panic in a fitness function that shares a cache with other threads. |
| `TreeSizeExceeded(String)` | GP tree node count limit violated. | Subtree crossover or mutation produced a tree with more nodes than `max_node_count`. |

## Usage Example

`build()` checks the configuration, and `run()` returns the errors of the operators. Both return a `GaError`, so `?` works for the two:

```rust
use genetic_algorithms::chromosomes::{Binary, ChromosomeLength};
use genetic_algorithms::error::GaError;
use genetic_algorithms::ga::Ga;
use genetic_algorithms::initializers::binary_random_initialization;
use genetic_algorithms::traits::ConfigurationT;

fn best_fitness(population_size: usize) -> Result<f64, GaError> {
    let mut ga = Ga::<Binary>::new()
        .with_population_size(population_size)
        .with_chromosome_length(ChromosomeLength::Fixed(32))
        .with_initialization_fn(binary_random_initialization)
        .with_fitness_fn(|dna| dna.iter().filter(|g| g.value).count() as f64)
        .build()?;
    Ok(ga.run()?.best_chromosome.fitness)
}

match best_fitness(0) {
    Ok(fitness) => println!("Best fitness: {fitness}"),
    Err(GaError::ConfigurationError(message)) => println!("Fix the configuration: {message}"),
    Err(error) => println!("The run failed: {error}"),
}
```

The multi-objective engines work in the same way. Their `build()` returns the variant of the engine, for example `InvalidNsga3Configuration`. An operator that the chromosome type rejects is the exception: `Nsga2Ga` and `IslandNsga2Ga` return `ConfigurationError` for it.

## Operator Failures

An operator that the chromosome does not support returns an error from `run()`, for example `Mutation::Polynomial` on a `Binary` chromosome. `UniqueChromosome` declares which operators it accepts, so there the `build()` of `Ga`, `IslandGa`, `Nsga2Ga` and `IslandNsga2Ga` rejects the others with a `ConfigurationError`. The tables in [Operations](operations.md) list what each operator accepts.

## Performance Considerations

- `GaError` is `Clone` + `PartialEq` — suitable for storing in collections and comparing.
- All error messages are `String` (heap-allocated). In hot paths (e.g., inside the generation loop), errors should be exceptional.

## See Also

- [Configuration](configuration.md) — Valid configuration patterns to avoid configuration errors
- [docs.rs/genetic_algorithms::error](https://docs.rs/genetic_algorithms/latest/genetic_algorithms/error/index.html) — Module API reference
