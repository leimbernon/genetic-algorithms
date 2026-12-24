# Traits

> What to implement to use your own genes, chromosomes and operators.

You need this page only for types of your own. The built-in [chromosomes](chromosomes.md) and [genotypes](genotypes.md) implement every trait they support. The full signatures are on [docs.rs](https://docs.rs/genetic_algorithms/latest/genetic_algorithms/traits/index.html).

## Overview

| Trait | Implemented by | Needed for |
|-------|----------------|------------|
| `GeneT` | genes | Everything |
| `ChromosomeT` | chromosomes | Everything: fitness and age |
| `LinearChromosome` | chromosomes with a sequence of genes | All the engines but `GpGa` |
| `ValueMutable` | chromosomes | `Value`, `ListValue`, `BitFlip`, `Creep` and `Gaussian` mutations |
| `RealValuedMutation` | chromosomes | `Polynomial`, `Cauchy`, `LevyFlight`, `Uniform` and `SelfAdaptiveGaussian` mutations |
| `OperatorCompat` | chromosomes | `Ga::build()` rejects operators that do not suit the type; see [below](#operatorcompat-and-the-engines) for the other engines |
| `VectorFitness` | chromosomes | The multi-objective engines and lexicase selection |
| `SelfAdaptive` | chromosomes | Step sizes that evolve with the individual |
| [`RealGene`](#realgene) | genes | The DE, scatter search, CMA-ES, PSO and EDA engines |
| `TreeChromosome`, `GpNode` | trees | [Genetic programming](gp.md) |
| `ConfigurationT` and its parts | `Ga`, `GaConfiguration` | The [`with_…` builder methods](configuration.md) |
| `GaObserver` and others | observers | [Observing a run](observer.md) |

`ValueMutable`, `RealValuedMutation` and `OperatorCompat` have a default for every method, so an empty `impl` is enough. A `ValueMutable` method that you do not write swaps two genes and logs a warning, and one of `RealValuedMutation` returns an error.

### `OperatorCompat` and the engines

`Ga::build()` reads `OperatorCompat` directly. `IslandGa`, `Nsga2Ga` and `IslandNsga2Ga` do not: they
call `LinearChromosome::check_operators` from `validate()`, so `build()`, `validate()` and `run()`
return the same `GaError::ConfigurationError`. Its default accepts everything, so a type that does not
override it is never rejected. `UniqueChromosome` and `MultiUniqueChromosome` override it.

A permutation type of your own that implements only `OperatorCompat` is therefore checked by `Ga` but
not by these three engines. To have them check it too, override `check_operators` with a call to
`validators::generic_validator::operator_compat_check` for `Self`:

```rust,ignore
fn check_operators(configuration: &GaConfiguration) -> Result<(), GaError> {
    operator_compat_check::<Self>(configuration)
}
```

The other multi-objective engines do not check operators.

Import the traits whose methods you call. For example, `with_population_size` needs `ConfigurationT` in scope and `with_max_generations` needs `StoppingConfig`.

## A chromosome of your own

First check that a built-in one does not serve: with `Range<T>`, `Binary` or `ListChromosome<T>` you only write the fitness function. This example assigns tasks to machines with a gene that stores both:

```rust
use genetic_algorithms::chromosomes::ChromosomeLength;
use genetic_algorithms::configuration::ProblemSolving;
use genetic_algorithms::ga::Ga;
use genetic_algorithms::operations::mutation::ValueMutable;
use genetic_algorithms::operations::Mutation;
use genetic_algorithms::rng::make_rng;
use genetic_algorithms::traits::{
    ChromosomeT, ConfigurationT, GeneT, LinearChromosome, MutationConfig, OperatorCompat,
    RealValuedMutation, StoppingConfig,
};
use rand::Rng;
use std::borrow::Cow;

const MACHINES: usize = 3;
const HOURS: [f64; 6] = [3.0, 3.0, 2.0, 2.0, 1.0, 1.0];

/// A task and the machine that does it.
#[derive(Debug, Clone, Default)]
struct Job {
    task: usize,
    machine: usize,
}

impl GeneT for Job {
    // Two genes with the same id count as equal, for example in `DeterministicCrowding`.
    fn id(&self) -> i32 {
        (self.task * MACHINES + self.machine) as i32
    }
    fn set_id(&mut self, id: i32) -> &mut Self {
        self.task = id as usize / MACHINES;
        self.machine = id as usize % MACHINES;
        self
    }
}

#[derive(Debug, Clone, Default)]
struct Schedule {
    dna: Vec<Job>,
    fitness: f64,
    age: usize,
}

impl ChromosomeT for Schedule {
    type Gene = Job;
    fn calculate_fitness(&mut self) {
        // The hours of the busiest machine.
        let mut load = [0.0; MACHINES];
        for job in &self.dna {
            load[job.machine] += HOURS[job.task];
        }
        self.fitness = load.into_iter().fold(0.0, f64::max);
    }
    fn fitness(&self) -> f64 { self.fitness }
    fn set_fitness(&mut self, fitness: f64) -> &mut Self { self.fitness = fitness; self }
    fn age(&self) -> usize { self.age }
    fn set_age(&mut self, age: usize) -> &mut Self { self.age = age; self }
}

impl LinearChromosome for Schedule {
    fn dna(&self) -> &[Job] { &self.dna }
    fn dna_mut(&mut self) -> &mut [Job] { &mut self.dna }
    fn set_dna<'a>(&mut self, dna: Cow<'a, [Job]>) -> &mut Self {
        self.dna = dna.into_owned();
        self
    }
    // This type knows its fitness, so it does not store a function.
    fn set_fitness_fn<F>(&mut self, _: F) -> &mut Self
    where
        F: Fn(&[Job]) -> f64 + Send + Sync + 'static,
    {
        self
    }
}

impl ValueMutable for Schedule {
    // `Mutation::Value` moves a task to a random machine.
    fn value_mutate(&mut self) {
        let mut rng = make_rng(); // takes part in the seed of the run
        let task = rng.random_range(0..self.dna.len());
        self.dna[task].machine = rng.random_range(0..MACHINES);
    }
}
impl RealValuedMutation for Schedule {}
impl OperatorCompat for Schedule {}

let mut ga = Ga::<Schedule>::new()
    .with_population_size(40)
    .with_chromosome_length(ChromosomeLength::Fixed(HOURS.len()))
    .with_initialization_fn(|n, _| {
        let mut rng = make_rng();
        (0..n).map(|task| Job { task, machine: rng.random_range(0..MACHINES) }).collect()
    })
    .with_mutation_method(Mutation::Value)
    .with_problem_solving(ProblemSolving::Minimization)
    .with_max_generations(60)
    .build()
    .unwrap();
let best = ga.run().unwrap().best_chromosome.clone();
assert_eq!(best.fitness(), 4.0); // 12 hours in 3 machines
```

Points that are easy to miss:

- `set_dna` receives a `Cow`. Take it with `into_owned()`, which does not copy a vector that is already owned.
- To take the fitness from `with_fitness_fn`, store the function of `set_fitness_fn` in an `Arc` and call it in `calculate_fitness`.
- `calculate_fitness` runs in parallel, so the type has to be `Send + Sync`.
- Draw random numbers from `rng::make_rng()`, so that `with_rng_seed` also covers them.
- With the `serde` feature, `Ga` also asks for `serde::Serialize` and `serde::Deserialize` on the chromosome and its genes, for the checkpoints.

## Operators of your own

`Selection`, `Crossover`, `Mutation`, `Survivor` and `Extension` are closed lists, so the engines cannot take new variants. These are the places for your own logic:

| To change | Use |
|-----------|-----|
| The mutation | `Mutation::Value` with your `ValueMutable`, as above |
| Local search | `ChromosomeLocalSearch` and `Ga::with_local_search_operator`; see [Memetic](memetic.md) |
| The evaluation of the whole population | `BatchFitnessEvaluator` and `Ga::with_batch_evaluator` |
| Which individuals are worth evaluating | `SurrogateModel` and `Ga::with_surrogate` |
| Infeasible individuals | `Ga::with_repair_operator`; see [Constraints](constraints.md) |

## RealGene

Trait for real-valued gene arithmetic used by DE, Scatter Search, CMA-ES, PSO and EDA engines.

It has three methods: `real_value()` reads the gene as `f64`, `with_real_value(f64)` returns a copy with another value, and `bounds()` returns the limits, if any.

The built-in implementations differ when the value is not valid:

| impl | `real_value()` | `with_real_value(NaN)` | `with_real_value(5.0)` on (0,1) | `bounds()` |
|------|----------------|------------------------|----------------------------------|------------|
| `Range<f64>` | exact widening | **returns NaN** (no clamp) | **returns 5.0** (no clamp) | first entry |
| `MultiRangeGenotype<f64>` | exact widening | **returns NaN** (no clamp) | **returns 5.0** (no clamp) | `(lo, hi)` |
| `Range<f32>` | exact widening | **keeps previous value** | **clamps to 1.0** (envelope) | first entry |
| `MultiRangeGenotype<f32>` | exact widening | **keeps previous value** | **clamps to hi** | `(lo, hi)` |

**Key differences (f32 vs f64):**
- f32 `with_real_value` rejects non-finite inputs (NaN/±inf) and keeps the previous value. f64 impls do not clamp and allow NaN to pass through.
- f32 `with_real_value` clamps finite out-of-range values in f64 before narrowing. f64 impls do not clamp.
- `Range<f32>::bounds()` returns the first entry (mirroring f64), but `with_real_value` clamps to the envelope `(min lo, max hi)` across all entries. PSO/EDA use `bounds()` (range 0), while DE/CMA-ES/Scatter rely on the envelope clamp.

**Example with `f32` (CMA-ES):**

```rust
use genetic_algorithms::chromosomes::Range;
use genetic_algorithms::cma::{CmaConfiguration, CmaEngine};
use genetic_algorithms::genotypes::Range as Gene;
use genetic_algorithms::initializers::range_random_initialization;
use genetic_algorithms::traits::{ChromosomeT, LinearChromosome};
use std::borrow::Cow;

let population = |n: usize| -> Vec<Range<f32>> {
    let alleles = [Gene::new(0, vec![(-5.0f32, 5.0)], 0.0)];
    (0..n)
        .map(|_| {
            let mut c = Range::new();
            c.set_dna(Cow::Owned(range_random_initialization(5, Some(&alleles))));
            c
        })
        .collect()
};
// Do the arithmetic in f64: only the genes are f32.
let distance = |dna: &[Gene<f32>]| dna.iter().map(|g| (f64::from(g.value) - 0.1).powi(2)).sum();

let config = CmaConfiguration::default_for_dim(5).with_max_generations(600);
let result = CmaEngine::new(config, population, distance).run().unwrap();
assert!(result.best.dna().iter().all(|g| (g.value - 0.1).abs() < 1e-3));
```

**Precision floor (measured 5-D, 3 seeds):**

| Engine | Tolerance | Floor at 0.1 | Floor at 1000.1 |
|--------|-----------|--------------|-----------------|
| CMA-ES | 1e-4 | ~1e-17 | ~3e-9 |
| PSO    | 1e-4 | ~6e-17 | ~3e-9 |
| DE     | 1e-4 | ~1e-16 | ~3e-9 |
| Scatter| 1e-4 | ~1e-12 | ~1e-8 |
| EDA    | 1e-2 | ~5e-14 | ~7e-5 |

Fitness floor formula: `dim * (ulp(x*) / 2)^2` where `ulp` is the f32 unit in the last place.
Tests use `F32_TOL = 1e-4` relative gene error. An f64 shadow state is a deferred follow-up.

**Checkpoint note:** f32 genes serialise shortest-roundtrip and reload bit-exactly. A null gene value fails to load with `GaError::CheckpointError`. Out-of-range numbers such as 1e39 deserialise to f32 infinity — checkpoint files are trusted input. Library-produced f32 populations never contain non-finite genes.

**Limitations:**
- Non-finite or inverted bounds are not validated; inverted bounds skip the clamp.
- `Mutation::Value` on bounds `(f32::MIN, f32::MAX)`, and `Value`/`Uniform` on infinite bounds, panic in rand's range sampling, as they do for `f64`.

## Related

- [Chromosomes](chromosomes.md) and [Genotypes](genotypes.md)
- [Multi-objective chromosomes](multi_objective.md#a-complete-run)
- [Observer](observer.md)
- [Configuration](configuration.md)
