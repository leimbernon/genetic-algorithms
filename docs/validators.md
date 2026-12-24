# Validators

> Checks that the library runs on a configuration, and that you can call on your own populations.

## Overview

You rarely need this module directly. `Ga::build()` and every `Ga::run()` validate the configuration
and return a `GaError` when something is wrong; the other engines have their own `validate()`, which
`build()` and `run()` call. The `validate()` of `IslandGa`, `Nsga2Ga` and `IslandNsga2Ga` includes the
operator check (`GaError::ConfigurationError` for a crossover or mutation that does not suit the
chromosome). The functions are public so that code that builds configurations or populations by hand
can check them early.

## What is checked

| Function (`validators::generic_validator`) | Input | Fails when |
|--------------------------------------------|-------|------------|
| `validate` | configuration, population and alleles, each optional | any check below that applies fails |
| `same_dna_length` | population | chromosomes have different DNA lengths |
| `unique_gene_ids` | population | a gene id is repeated inside one chromosome (checked for `Crossover::Cycle`) |
| `chromosome_length_not_bigger_than_alleles` | alleles, number of genes | there are more genes than alleles (not part of `validate`) |
| `fitness_target_is_some` | configuration, problem name | no fitness target is set (checked for `ProblemSolving::FixedFitness`) |
| `aga_crossover_probabilities` | configuration | adaptive GA without `probability_max > probability_min` |
| `number_of_couples_is_set` | configuration | the number of couples is 0 (`Ga::build()` fills it in with half the population size) |
| `validate_chromosome_length` | configuration | `ChromosomeLength::Variable` with `min == 0` or `min > max` |
| `validate_length_penalty` | configuration | the parsimony penalty is negative |
| `operator_compat_check` | configuration | the chromosome type rejects the crossover or the mutation (`OperatorCompat`). `Ga::build()` calls it; `IslandGa`, `Nsga2Ga` and `IslandNsga2Ga` reach it through `LinearChromosome::check_operators` |
| `local_search_check` | configuration, custom operator | the local search has no fitness function, or does not suit the chromosome type |

`validators::validator_factory::validate` takes the same arguments as `generic_validator::validate`
and is the entry point the engine uses.

## Usage

```rust
use genetic_algorithms::chromosomes::Binary;
use genetic_algorithms::configuration::{GaConfiguration, ProblemSolving};
use genetic_algorithms::population::Population;
use genetic_algorithms::traits::{ConfigurationT, SelectionConfig, StoppingConfig};
use genetic_algorithms::validators::generic_validator::same_dna_length;
use genetic_algorithms::validators::validator_factory::validate;

let mut short = Binary::new();
short.dna_from_string("101").unwrap();
let mut long = Binary::new();
long.dna_from_string("10101").unwrap();
let population = Population::new(vec![short, long]);

// The two chromosomes have different lengths.
assert!(same_dna_length(&population).is_err());

// FixedFitness needs a target.
let config = GaConfiguration::default()
    .with_number_of_couples(10)
    .with_problem_solving(ProblemSolving::FixedFitness);
assert!(validate::<Binary>(Some(&config), None, None).is_err());

let config = config.with_fitness_target(3.0);
assert!(validate::<Binary>(Some(&config), None, None).is_ok());
```

## Related

- [configuration.md](configuration.md) — Configuration options
- [error.md](error.md) — `GaError` variants
- [population.md](population.md) — Population management
- [Source: src/validators/generic_validator.rs](../src/validators/generic_validator.rs)
