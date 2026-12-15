# Core Traits

> Fundamental traits for genes, chromosomes, and genetic algorithm configuration.

## Overview

The core traits define the essential abstractions for building genetic algorithms in this library. They provide the interfaces for representing genes, chromosomes, and the overall configuration of a genetic algorithm. By implementing these traits, users can customize the genetic representation, fitness evaluation, and algorithm behavior to suit a wide variety of optimization problems.

The `GeneT` trait represents the smallest unit of genetic information, allowing for unique identification and cloning. The `ChromosomeT` trait models a sequence of genes (the DNA), along with metadata such as fitness and age, and provides efficient methods for manipulating genetic material using Rust's `Cow` for zero-copy or minimal-copy operations. The `ConfigurationT` trait exposes a builder-style API for specifying all aspects of the genetic algorithm, including population size, selection and crossover methods, mutation parameters, and stopping criteria.

These traits are the foundation for extending and customizing the library. Users typically implement their own gene and chromosome types to encode problem-specific information, and use the configuration trait to tune the algorithm for their optimization task.

## Key Concepts

### GeneT

| Method         | Signature                                 | Description                                  |
|----------------|-------------------------------------------|----------------------------------------------|
| `new`          | `fn new() -> Self`                        | Creates a new gene instance.                 |
| `default`      | `fn default(mut self) -> Self`            | Resets gene to its default state.            |
| `get_id`       | `fn get_id(&self) -> i32`                 | Retrieves the unique identifier of the gene. |
| `set_id`       | `fn set_id(&mut self, id: i32) -> &mut Self` | Sets the unique identifier for the gene.     |

### ChromosomeT

| Method               | Signature                                                                 | Description                                               |
|----------------------|---------------------------------------------------------------------------|-----------------------------------------------------------|
| `new`                | `fn new() -> Self`                                                        | Creates a new chromosome instance.                        |
| `default`            | `fn default(mut self) -> Self`                                            | Resets chromosome state (fitness, age, DNA).              |
| `new_gene`           | `fn new_gene() -> Self::Gene`                                             | Creates a new default-initialized gene.                   |
| `get_dna`            | `fn get_dna(&self) -> &[Self::Gene]`                                      | Returns the chromosome's DNA as a slice.                  |
| `set_dna`            | `fn set_dna<'a>(&mut self, dna: Cow<'a, [Self::Gene]>) -> &mut Self`      | Sets DNA efficiently using `Cow` for zero/minimal copy.   |
| `set_gene`           | `fn set_gene(&mut self, gene_index: usize, gene: Self::Gene) -> &mut Self`| Replaces a gene at a specific index.                      |
| `set_fitness_fn`     | `fn set_fitness_fn<F>(&mut self, fitness_fn: F) -> &mut Self`             | Installs a fitness function.                              |
| `calculate_fitness`  | `fn calculate_fitness(&mut self)`                                         | Computes and sets fitness using the installed function.   |
| `get_fitness`        | `fn get_fitness(&self) -> f64`                                            | Retrieves the current fitness value.                      |
| `set_fitness`        | `fn set_fitness(&mut self, fitness: f64) -> &mut Self`                    | Sets the fitness value.                                   |
| `set_age`            | `fn set_age(&mut self, age: i32) -> &mut Self`                            | Sets the age of the chromosome.                           |
| `get_age`            | `fn get_age(&self) -> i32`                                                | Gets the age of the chromosome.                           |
| `get_fitness_distance`| `fn get_fitness_distance(&self, fitness_target: &f64) -> f64`            | Computes distance to a target fitness.                    |

### ConfigurationT

| Method                          | Signature                                                        | Description                                              |
|----------------------------------|------------------------------------------------------------------|----------------------------------------------------------|
| `new`                           | `fn new() -> Self`                                               | Creates a new configuration instance.                    |
| `with_adaptive_ga`              | `fn with_adaptive_ga(&mut self, adaptive_ga: bool) -> &mut Self` | Enables adaptive GA features.                            |
| `with_threads`                  | `fn with_threads(&mut self, number_of_threads: i32) -> &mut Self`| Sets the number of threads for parallel execution.        |
| `with_logs`                     | `fn with_logs(&mut self, log_level: LogLevel) -> &mut Self`      | Sets the logging level.                                  |
| `with_survivor_method`          | `fn with_survivor_method(&mut self, method: Survivor) -> &mut Self`| Sets survivor selection method.                        |
| `with_problem_solving`          | `fn with_problem_solving(&mut self, problem_solving: ProblemSolving) -> &mut Self`| Sets problem-solving mode.          |
| `with_max_generations`          | `fn with_max_generations(&mut self, max_generations: i32) -> &mut Self`| Sets max number of generations.                     |
| `with_fitness_target`           | `fn with_fitness_target(&mut self, fitness_target: f64) -> &mut Self`| Sets target fitness value.                          |
| `with_population_size`          | `fn with_population_size(&mut self, population_size: i32) -> &mut Self`| Sets population size.                              |
| `with_genes_per_chromosome`     | `fn with_genes_per_chromosome(&mut self, genes_per_chromosome: i32) -> &mut Self`| Sets number of genes per chromosome.         |
| `with_needs_unique_ids`         | `fn with_needs_unique_ids(&mut self, needs_unique_ids: bool) -> &mut Self`| Requires unique gene IDs.                        |
| `with_alleles_can_be_repeated`  | `fn with_alleles_can_be_repeated(&mut self, alleles_can_be_repeated: bool) -> &mut Self`| Allows repeated alleles.          |
| `with_number_of_couples`        | `fn with_number_of_couples(&mut self, number_of_couples: i32) -> &mut Self`| Sets number of mating couples.                   |
| `with_selection_method`         | `fn with_selection_method(&mut self, selection_method: Selection) -> &mut Self`| Sets selection method.                      |
| `with_crossover_number_of_points`| `fn with_crossover_number_of_points(&mut self, number_of_points: i32) -> &mut Self`| Sets crossover points.                 |
| `with_crossover_probability_max`| `fn with_crossover_probability_max(&mut self, probability_max: f64) -> &mut Self`| Sets max crossover probability.         |
| `with_crossover_probability_min`| `fn with_crossover_probability_min(&mut self, probability_min: f64) -> &mut Self`| Sets min crossover probability.         |
| `with_crossover_method`         | `fn with_crossover_method(&mut self, method: Crossover) -> &mut Self`| Sets crossover method.                        |
| `with_sbx_eta`                  | `fn with_sbx_eta(&mut self, eta: f64) -> &mut Self`              | Sets SBX distribution index.                         |
| `with_blend_alpha`              | `fn with_blend_alpha(&mut self, alpha: f64) -> &mut Self`        | Sets BLX-α crossover alpha parameter.                 |
| `with_mutation_probability_max` | `fn with_mutation_probability_max(&mut self, probability_max: f64) -> &mut Self`| Sets max mutation probability.         |
| `with_mutation_probability_min` | `fn with_mutation_probability_min(&mut self, probability_min: f64) -> &mut Self`| Sets min mutation probability.         |
| `with_mutation_method`          | `fn with_mutation_method(&mut self, method: Mutation) -> &mut Self`| Sets mutation method.                          |
| `with_mutation_step`            | `fn with_mutation_step(&mut self, step: f64) -> &mut Self`       | Sets step size for Creep mutation.                   |
| `with_mutation_sigma`           | `fn with_mutation_sigma(&mut self, sigma: f64) -> &mut Self`     | Sets sigma for Gaussian mutation.                    |
| `with_save_progress`            | `fn with_save_progress(&mut self, save_progress: bool) -> &mut Self`| Enables saving progress.                       |
| `with_save_progress_interval`   | `fn with_save_progress_interval(&mut self, save_progress_interval: i32) -> &mut Self`| Sets save interval.           |
| `with_save_progress_path`       | `fn with_save_progress_path(&mut self, save_progress_path: String) -> &mut Self`| Sets save path.                       |
| `with_elitism`                  | `fn with_elitism(&mut self, elitism_count: usize) -> &mut Self`  | Sets number of elite chromosomes.                    |
| `with_stopping_criteria`        | `fn with_stopping_criteria(&mut self, criteria: StoppingCriteria) -> &mut Self`| Sets compound stopping criteria.           |

## Usage

### Basic Example

Implementing a custom gene and chromosome:

```rust
use std::borrow::Cow;
use my_ga_lib::traits::{GeneT, ChromosomeT, ConfigurationT};

// Custom gene type
#[derive(Default, Clone)]
pub struct MyGene {
    id: i32,
    value: f64,
}

impl GeneT for MyGene {
    fn new() -> Self {
        MyGene { id: 0, value: 0.0 }
    }
    fn default(mut self) -> Self {
        self.id = 0;
        self.value = 0.0;
        self
    }
    fn get_id(&self) -> i32 {
        self.id
    }
    fn set_id(&mut self, id: i32) -> &mut Self {
        self.id = id;
        self
    }
}

// Custom chromosome type
#[derive(Default, Clone)]
pub struct MyChromosome {
    dna: Vec<MyGene>,
    fitness: f64,
    age: i32,
    fitness_fn: Option<Box<dyn Fn(&[MyGene]) -> f64 + Send + Sync>>,
}

impl ChromosomeT for MyChromosome {
    type Gene = MyGene;

    fn new() -> Self {
        MyChromosome::default()
    }

    fn get_dna(&self) -> &[Self::Gene] {
        &self.dna
    }

    fn set_dna<'a>(&mut self, dna: Cow<'a, [Self::Gene]>) -> &mut Self {
        match dna {
            Cow::Borrowed(slice) => self.dna = slice.to_vec(),
            Cow::Owned(vec) => self.dna = vec,
        }
        self
    }

    fn set_fitness_fn<F>(&mut self, fitness_fn: F) -> &mut Self
    where
        F: Fn(&[Self::Gene]) -> f64 + Send + Sync + 'static,
    {
        self.fitness_fn = Some(Box::new(fitness_fn));
        self
    }

    fn calculate_fitness(&mut self) {
        if let Some(ref f) = self.fitness_fn {
            self.fitness = f(&self.dna);
        }
    }

    fn get_fitness(&self) -> f64 {
        self.fitness
    }

    fn set_fitness(&mut self, fitness: f64) -> &mut Self {
        self.fitness = fitness;
        self
    }

    fn set_age(&mut self, age: i32) -> &mut Self {
        self.age = age;
        self
    }

    fn get_age(&self) -> i32 {
        self.age
    }
}
```

### Advanced Example

Configuring the genetic algorithm using the builder pattern and manipulating DNA efficiently:

```rust
use std::borrow::Cow;
use my_ga_lib::traits::{GeneT, ChromosomeT, ConfigurationT};
use my_ga_lib::operators::{Selection, Crossover, Mutation, Survivor};
use my_ga_lib::stopping::StoppingCriteria;
use my_ga_lib::logging::LogLevel;

// Assume MyGene and MyChromosome are implemented as above

// Example: Efficient DNA manipulation using Cow
let mut chromosome = MyChromosome::new();
let dna_vec = vec![MyGene::new(); 10];
chromosome.set_dna(Cow::Owned(dna_vec)); // Zero-copy if you own the Vec

// Example: Setting a fitness function and calculating fitness
chromosome.set_fitness_fn(|dna| {
    dna.iter().map(|gene| gene.value).sum()
});
chromosome.calculate_fitness();
println!("Fitness: {}", chromosome.get_fitness());

// Example: Using the configuration builder
let mut config = MyConfiguration::new()
    .with_population_size(100)
    .with_genes_per_chromosome(10)
    .with_selection_method(Selection::Tournament)
    .with_crossover_method(Crossover::Uniform)
    .with_mutation_method(Mutation::Swap)
    .with_mutation_probability_max(0.1)
    .with_mutation_probability_min(0.01)
    .with_survivor_method(Survivor::AgeBased)
    .with_max_generations(1000)
    .with_fitness_target(1.0)
    .with_threads(4)
    .with_logs(LogLevel::Info)
    .with_stopping_criteria(StoppingCriteria::AnyReached)
    .with_elitism(2);

// Now pass `config` to your genetic algorithm runner.
```

## API Reference

### `GeneT`

Trait for gene representation.

**Methods:**

| Name     | Signature                                         | Description                                  |
|----------|---------------------------------------------------|----------------------------------------------|
| `new`    | `fn new() -> Self`                                | Creates a new gene instance.                 |
| `default`| `fn default(mut self) -> Self`                    | Resets gene to default state.                |
| `get_id` | `fn get_id(&self) -> i32`                         | Gets the gene's unique identifier.           |
| `set_id` | `fn set_id(&mut self, id: i32) -> &mut Self`      | Sets the gene's unique identifier.           |

### `ChromosomeT`

Trait for chromosome representation.

**Associated Types:**

| Name     | Description                                  |
|----------|----------------------------------------------|
| `Gene`   | The gene type used by the chromosome.        |

**Methods:**

| Name                  | Signature                                                                 | Description                                               |
|-----------------------|---------------------------------------------------------------------------|-----------------------------------------------------------|
| `new`                 | `fn new() -> Self`                                                        | Creates a new chromosome instance.                        |
| `default`             | `fn default(mut self) -> Self`                                            | Resets chromosome state.                                  |
| `new_gene`            | `fn new_gene() -> Self::Gene`                                             | Creates a new gene.                                       |
| `get_dna`             | `fn get_dna(&self) -> &[Self::Gene]`                                      | Returns DNA as slice.                                     |
| `set_dna`             | `fn set_dna<'a>(&mut self, dna: Cow<'a, [Self::Gene]>) -> &mut Self`      | Sets DNA efficiently using `Cow`.                         |
| `set_gene`            | `fn set_gene(&mut self, gene_index: usize, gene: Self::Gene) -> &mut Self`| Replaces gene at index.                                   |
| `set_fitness_fn`      | `fn set_fitness_fn<F>(&mut self, fitness_fn: F) -> &mut Self`             | Installs fitness function.                                |
| `calculate_fitness`   | `fn calculate_fitness(&mut self)`                                         | Computes and sets fitness.                                |
| `get_fitness`         | `fn get_fitness(&self) -> f64`                                            | Gets current fitness value.                               |
| `set_fitness`         | `fn set_fitness(&mut self, fitness: f64) -> &mut Self`                    | Sets fitness value.                                       |
| `set_age`             | `fn set_age(&mut self, age: i32) -> &mut Self`                            | Sets chromosome age.                                      |
| `get_age`             | `fn get_age(&self) -> i32`                                                | Gets chromosome age.                                      |
| `get_fitness_distance`| `fn get_fitness_distance(&self, fitness_target: &f64) -> f64`             | Computes distance to target fitness.                      |

### `TreeChromosome`

Supertrait of [`ChromosomeT`] for tree-structured chromosomes used by the Genetic Programming engine (`GpGa<N>`). Implementors expose the root expression tree and tree-level statistics. This trait does **not** extend `LinearChromosome` — tree chromosomes have no flat DNA slice (`dna()`, `dna_mut()`, `set_dna()` all panic on `GpChromosome<N>`).

**Associated Types:**

| Name | Description |
|------|-------------|
| `GpNodeType: GpNode` | The primitive set enum stored in this chromosome's expression tree. |

**Methods:**

| Name | Signature | Description |
|------|-----------|-------------|
| `tree` | `fn tree(&self) -> &Node<Self::GpNodeType>` | Returns a reference to the root node of the expression tree. |
| `tree_mut` | `fn tree_mut(&mut self) -> &mut Node<Self::GpNodeType>` | Returns a mutable reference to the root node. |
| `depth` | `fn depth(&self) -> usize` | Returns the depth of the expression tree. |
| `node_count` | `fn node_count(&self) -> usize` | Returns the total number of nodes in the tree. |

The only built-in implementor is [`GpChromosome<N>`](../src/engines/gp/chromosome.rs). See [Genetic Programming](gp.md) for the full guide.

### `GpNode`

User-implemented trait that defines the function and terminal set for Genetic Programming. Implement on your own enum and use as the type parameter `N` in `GpChromosome<N>` and `GpGa<N>`.

**Built-in primitive sets:**

- **`MathNode`** — arithmetic functions and numeric terminals (Add, Sub, Mul, ProtectedDiv, Const(f64), Var(usize)). Suitable for symbolic regression with f64 precision.
- **`MathNode32`** — arithmetic functions and numeric terminals with f32 precision (Add, Sub, Mul, ProtectedDiv, Const(f32), Var(usize)). Suitable for symbolic regression when f32 performance or memory is preferred.
- **`BoolNode`** — Boolean logic functions (And, Or, Not, Gt, Lt). Suitable for classification tree learning.

**Required methods:**

| Name | Signature | Description |
|------|-----------|-------------|
| `arity` | `fn arity(&self) -> usize` | Number of child arguments this node consumes (0 = terminal). |
| `evaluate` | `fn evaluate(&self, args: &[f64]) -> f64` | Evaluate this node given pre-evaluated child values. |
| `sample_random_terminal` | `fn sample_random_terminal(rng: &mut impl Rng) -> Self` | Produce a fresh terminal node (used during init and subtree mutation). |
| `all_functions` | `fn all_functions() -> Vec<Self>` | Enumerate all non-terminal variants (used by point mutation). |

**Provided methods:**

| Name | Signature | Description |
|------|-----------|-------------|
| `is_terminal` | `fn is_terminal(&self) -> bool` | Default impl returns `self.arity() == 0`. |

**MathNode32 variant table:**

| Variant | Arity | Operation |
|---------|-------|-----------|
| `Add` | 2 | `args[0] + args[1]` |
| `Sub` | 2 | `args[0] - args[1]` |
| `Mul` | 2 | `args[0] * args[1]` |
| `ProtectedDiv` | 2 | `args[0] / args[1]` (returns 1.0 when `|args[1]| < 1e-6`) |
| `Const(f32)` | 0 | Ephemeral random constant (ERC) — value sampled from `[-1, 1]` during init |
| `Var(usize)` | 0 | Variable placeholder — injected by `eval_with_vars` |

**Variable injection with `eval_with_vars`:**

`Node<MathNode32>::eval_with_vars(&[f32]) -> f32` is the native f32 evaluation method for variable injection, analogous to the f64 version for `MathNode`. `Var(i)` nodes return `vars[i]`, falling back to `0.0_f32` when `i` is out of bounds. All other nodes are evaluated using f32 arithmetic internally.

```rust
use genetic_algorithms::gp::{MathNode32, Node};

// Tree represents "x0 + x1"
let tree: Node<MathNode32> = Node::Function {
    value: MathNode32::Add,
    children: vec![
        Box::new(Node::Terminal(MathNode32::Var(0))),
        Box::new(Node::Terminal(MathNode32::Var(1))),
    ],
};
let result = tree.eval_with_vars(&[3.0_f32, 5.0_f32]);
assert!((result - 8.0_f32).abs() < 1e-4);
```

**Fitness sanitization:**

f32 evaluation can produce `inf` or `NaN` (e.g., from overflow in multiplication or division by near-zero values). The GP engine expects finite `f64` fitness values for selection and survivor logic. Use `sanitize_f32_fitness` (from the `gp` module) in your fitness function before returning `f64`:

```rust
use genetic_algorithms::gp::{MathNode32, Node, sanitize_f32_fitness};

let fitness_fn = |tree: &Node<MathNode32>| -> f64 {
    let mse: f32 = /* compute MSE using tree.eval_with_vars(...) */ 0.0_f32;
    sanitize_f32_fitness(mse as f64, false) // false = minimization
};
```

- **Minimization** (`is_maximization = false`): returns `f64::MAX` for non-finite input
- **Maximization** (`is_maximization = true`): returns `f64::MIN` for non-finite input
- Finite values pass through unchanged

**Precision note:** f32 GP uses ~1e-4 relative tolerance (`F32_TOL`) for convergence checks. `ProtectedDiv` threshold is `1e-6` (vs `1e-10` for f64 `MathNode`).

**Serde support:**

`MathNode32` derives `Serialize`/`Deserialize` behind the `serde` feature flag with proper bounds for checkpoint round-trip. See [Serialization (serde feature)](gp.md#serialization-serde-feature) for usage with `serde_stacker`.

### `RealGene`

Trait for real-valued gene arithmetic used by DE, Scatter Search, CMA-ES, PSO and EDA engines.

**Trait signature:**

```rust
pub trait RealGene: GeneT {
    fn real_value(&self) -> f64;
    fn with_real_value(&self, value: f64) -> Self;
    fn bounds(&self) -> Option<(f64, f64)> { None }
}
```

**Behaviour table:**

| impl | `real_value()` | `with_real_value(NaN)` | `with_real_value(5.0)` on (0,1) | `bounds()` |
|------|----------------|------------------------|----------------------------------|------------|
| `Range<f64>` | exact widening | **returns NaN** (no clamp) | **returns 5.0** (no clamp) | first entry |
| `MultiRangeGenotype<f64>` | exact widening | **returns NaN** (no clamp) | **returns 5.0** (no clamp) | `(lo, hi)` |
| `Range<f32>` | exact widening | **keeps previous value** (D-01) | **clamps to 1.0** (envelope) | first entry |
| `MultiRangeGenotype<f32>` | exact widening | **keeps previous value** (D-01) | **clamps to hi** | `(lo, hi)` |

**Key differences (f32 vs f64):**
- **D-01**: f32 `with_real_value` rejects non-finite inputs (NaN/±inf) and keeps the previous value. f64 impls do not clamp and allow NaN to pass through.
- **D-02**: f32 `with_real_value` clamps finite out-of-range values in f64 before narrowing. f64 impls do not clamp.
- **D-05 / A2**: `Range<f32>::bounds()` returns the first entry (mirroring f64), but `with_real_value` clamps to the envelope `(min lo, max hi)` across all entries. PSO/EDA use `bounds()` (range 0), while DE/CMA-ES/Scatter rely on the envelope clamp.

**f32 usage example (CMA-ES on shifted sphere):**

```rust
use genetic_algorithms::cma::{CmaConfiguration, CmaEngine};
use genetic_algorithms::genotypes::Range as RangeGene;
use genetic_algorithms::chromosomes::Range as RangeChromosome;

const OPT: f64 = 0.1; // off the f32 grid

fn shifted_sphere(dna: &[RangeGene<f32>]) -> f64 {
    dna.iter()
        .map(|g| { let d = g.value as f64 - OPT; d * d })
        .sum()
}

let config = CmaConfiguration::default_for_dim(5)
    .with_max_generations(600)
    .with_sigma0(0.3);

fn init(n: usize) -> Vec<RangeChromosome<f32>> {
    use genetic_algorithms::genotypes::Range as RangeGene;
    use std::borrow::Cow;
    use genetic_algorithms::rng;
    rng::set_seed(Some(42));
    let mut r = rng::make_rng();
    (0..n).map(|_| {
        let dna: Vec<RangeGene<f32>> = (0..5)
            .map(|j| {
                let v = r.random::<f32>() * 10.0 - 5.0;
                RangeGene::new(j as i32, vec![(-5.0f32, 5.0f32)], v)
            }).collect();
        let mut c = RangeChromosome::<f32>::new();
        c.set_dna(Cow::Owned(dna));
        c
    }).collect()
}

let mut engine = CmaEngine::new(config, init, shifted_sphere);
let result = engine.run().unwrap();
// Every gene of result.best is within F32_TOL (1e-4) of OPT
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

**Checkpoint note:** f32 genes serialise shortest-roundtrip and reload bit-exactly. A null gene value fails to load with `GaError::CheckpointError`. Out-of-range numbers such as 1e39 deserialise to f32 infinity — checkpoint files are trusted input (T-85-10). Library-produced f32 populations never contain non-finite genes (D-01).

**Limitations:**
- Non-finite or inverted bounds are not validated; inverted bounds skip the clamp.
- `Mutation::Value` on bounds `(f32::MIN, f32::MAX)`, and `Value`/`Uniform` on infinite bounds, panic in rand's range sampling, as they do for `f64`.

### `ConfigurationT`

Trait for genetic algorithm configuration.

**Methods:**

| Name                          | Signature                                                        | Description                                              |
|-------------------------------|------------------------------------------------------------------|----------------------------------------------------------|
| `new`                         | `fn new() -> Self`                                               | Creates a new configuration.                             |
| `with_adaptive_ga`            | `fn with_adaptive_ga(&mut self, adaptive_ga: bool) -> &mut Self` | Enables adaptive GA features.                            |
| `with_threads`                | `fn with_threads(&mut self, number_of_threads: i32) -> &mut Self`| Sets number of threads.                                  |
| `with_logs`                   | `fn with_logs(&mut self, log_level: LogLevel) -> &mut Self`      | Sets logging level.                                      |
| `with_survivor_method`        | `fn with_survivor_method(&mut self, method: Survivor) -> &mut Self`| Sets survivor selection method.                        |
| `with_problem_solving`        | `fn with_problem_solving(&mut self, problem_solving: ProblemSolving) -> &mut Self`| Sets problem-solving mode.          |
| `with_max_generations`        | `fn with_max_generations(&mut self, max_generations: i32) -> &mut Self`| Sets max generations.                               |
| `with_fitness_target`         | `fn with_fitness_target(&mut self, fitness_target: f64) -> &mut Self`| Sets target fitness.                                |
| `with_population_size`        | `fn with_population_size(&mut self, population_size: i32) -> &mut Self`| Sets population size.                              |
| `with_genes_per_chromosome`   | `fn with_genes_per_chromosome(&mut self, genes_per_chromosome: i32) -> &mut Self`| Sets genes per chromosome.                 |
| `with_needs_unique_ids`       | `fn with_needs_unique_ids(&mut self, needs_unique_ids: bool) -> &mut Self`| Requires unique gene IDs.                        |
| `with_alleles_can_be_repeated`| `fn with_alleles_can_be_repeated(&mut self, alleles_can_be_repeated: bool) -> &mut Self`| Allows repeated alleles.          |
| `with_number_of_couples`      | `fn with_number_of_couples(&mut self, number_of_couples: i32) -> &mut Self`| Sets number of couples.                         |
| `with_selection_method`       | `fn with_selection_method(&mut self, selection_method: Selection) -> &mut Self`| Sets selection method.                      |
| `with_crossover_number_of_points`| `fn with_crossover_number_of_points(&mut self, number_of_points: i32) -> &mut Self`| Sets crossover points.                 |
| `with_crossover_probability_max`| `fn with_crossover_probability_max(&mut self, probability_max: f64) -> &mut Self`| Sets max crossover probability.         |
| `with_crossover_probability_min`| `fn with_crossover_probability_min(&mut self, probability_min: f64) -> &mut Self`| Sets min crossover probability.         |
| `with_crossover_method`       | `fn with_crossover_method(&mut self, method: Crossover) -> &mut Self`| Sets crossover method.                        |
| `with_sbx_eta`                | `fn with_sbx_eta(&mut self, eta: f64) -> &mut Self`              | Sets SBX distribution index.                         |
| `with_blend_alpha`            | `fn with_blend_alpha(&mut self, alpha: f64) -> &mut Self`        | Sets BLX-α crossover alpha parameter.                 |
| `with_mutation_probability_max`| `fn with_mutation_probability_max(&mut self, probability_max: f64) -> &mut Self`| Sets max mutation probability.         |
| `with_mutation_probability_min`| `fn with_mutation_probability_min(&mut self, probability_min: f64) -> &mut Self`| Sets min mutation probability.         |
| `with_mutation_method`        | `fn with_mutation_method(&mut self, method: Mutation) -> &mut Self`| Sets mutation method.                          |
| `with_mutation_step`          | `fn with_mutation_step(&mut self, step: f64) -> &mut Self`       | Sets step size for Creep mutation.                   |
| `with_mutation_sigma`         | `fn with_mutation_sigma(&mut self, sigma: f64) -> &mut Self`     | Sets sigma for Gaussian mutation.                    |
| `with_save_progress`          | `fn with_save_progress(&mut self, save_progress: bool) -> &mut Self`| Enables saving progress.                       |
| `with_save_progress_interval` | `fn with_save_progress_interval(&mut self, save_progress_interval: i32) -> &mut Self`| Sets save interval.           |
| `with_save_progress_path`     | `fn with_save_progress_path(&mut self, save_progress_path: String) -> &mut Self`| Sets save path.                       |
| `with_elitism`                | `fn with_elitism(&mut self, elitism_count: usize) -> &mut Self`  | Sets number of elite chromosomes.                    |
| `with_stopping_criteria`      | `fn with_stopping_criteria(&mut self, criteria: StoppingCriteria) -> &mut Self`| Sets compound stopping criteria.           |
| `with_chromosome_length`      | `fn with_chromosome_length(&mut self, len: ChromosomeLength) -> &mut Self`| Configures `Fixed`/`Variable` length policy. Required for `Mutation::Insertion`/`Deletion`. |
| `with_length_penalty`         | `fn with_length_penalty(&mut self, penalty: f64) -> &mut Self`   | Enables parsimony pressure during survivor selection. |

## Observer Traits

The observer system provides structured, lifecycle-aware hooks into the GA run loop. Unlike
the legacy `Reporter` trait, observers are stored as `Arc<dyn GaObserver + Send + Sync>` and
receive `&self` references, enabling interior mutability and safe sharing across island threads.

### `GaObserver<U>`

Defined in `src/observe/observer/mod.rs`. All methods have default no-op implementations.

| Hook                             | When it fires                                           |
|----------------------------------|---------------------------------------------------------|
| `on_run_start`                   | Once before the first generation                        |
| `on_generation_start`            | Start of each generation, before any operators          |
| `on_selection_complete`          | After parent selection                                  |
| `on_crossover_complete`          | After crossover produces offspring                      |
| `on_mutation_complete`           | After mutation is applied                               |
| `on_fitness_evaluation_complete` | After fitness evaluation of the new population          |
| `on_survivor_selection_complete` | After survivor selection prunes the population          |
| `on_new_best`                    | When the population's best fitness improves             |
| `on_stagnation`                  | Each time the stagnation counter increments             |
| `on_extension_triggered`         | When an extension strategy fires due to low diversity   |
| `on_generation_end`              | End of each generation, after statistics collected      |
| `on_run_end`                     | Once after the GA loop exits                            |

Attach via `.with_observer(Arc::new(my_observer))` on the `Ga` builder.

### `IslandGaObserver<U>`

Island-model-specific hooks. Implement alongside `GaObserver<U>` to observe island
runs and migration events.

| Hook                        | When it fires                                  |
|-----------------------------|------------------------------------------------|
| `on_island_run_start`       | When an island's run starts                    |
| `on_island_run_end`         | When an island's run ends                      |
| `on_island_generation_end`  | At the end of each generation per island       |
| `on_migration_triggered`    | When migration between islands fires           |

### `Nsga2Observer<U>`

NSGA-II-specific hooks for observing Pareto front assignment and sort timing.

| Hook                           | When it fires                                       |
|--------------------------------|-----------------------------------------------------|
| `on_pareto_front_assigned`     | After Pareto fronts are assigned                    |
| `on_non_dominated_sort_complete` | After non-dominated sorting completes             |
| `on_crowding_distance_calculated` | After crowding distance calculation completes    |

### `AllObserver<U>`

Supertrait that combines `GaObserver<U>`, `IslandGaObserver<U>`, and `Nsga2Observer<U>`.
A blanket `impl` automatically applies to any type implementing all three. Used internally
by `CompositeObserver`.

### Built-in Observer Implementations

| Type                  | Feature flag        | Description                                                              |
|-----------------------|---------------------|--------------------------------------------------------------------------|
| `NoopObserver`        | always available    | Zero-sized no-op observer. Useful as a placeholder.                      |
| `LogObserver`         | always available    | Logs generation statistics using the `log` crate.                        |
| `CompositeObserver<U>` | always available   | Fan-out dispatch: forwards every hook to a list of inner observers.      |
| `TracingObserver`     | `observer-tracing`  | Emits structured `tracing` spans and events per hook.                    |
| `MetricsObserver`     | `observer-metrics`  | Collects numeric metrics into a thread-safe `MetricsStore`.              |

### Comparison: `Reporter` vs `GaObserver`

| Aspect          | `Reporter`                         | `GaObserver`                               |
|-----------------|------------------------------------|--------------------------------------------|
| Storage         | `Box<dyn Reporter + Send>`         | `Arc<dyn GaObserver + Send + Sync>`        |
| Mutability      | `&mut self`                        | `&self` (interior mutability)              |
| Hooks           | 4 lifecycle hooks                  | 12 hooks (lifecycle + operator + special)  |
| Thread safety   | `Send` only                        | `Send + Sync`                              |
| Island support  | No                                 | Yes (via `IslandGaObserver`)               |
| NSGA-II support | No                                 | Yes (via `Nsga2Observer`)                  |

## Related

- [chromosomes.md](chromosomes.md)
- [genotypes.md](genotypes.md)
- [configuration.md](configuration.md)
- [operators/selection.md](operators/selection.md)
- [operators/crossover.md](operators/crossover.md)
- [operators/mutation.md](operators/mutation.md)
- [operators/survivor.md](operators/survivor.md)
- [fitness.md](fitness.md)
- [population.md](population.md)
- [src/traits.rs](../src/traits.rs)
- [src/traits/gene.rs](../src/traits/gene.rs)
- [src/traits/chromosome.rs](../src/traits/chromosome.rs)
- [src/traits/configuration.rs](../src/traits/configuration.rs)
