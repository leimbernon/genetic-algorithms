# Chromosome Types

> The built-in chromosomes: which one to choose and how to use them.

## Which one to use

| Type | DNA | Typical use |
|------|-----|-------------|
| `Binary` | `Vec<genotypes::Binary>` | Feature selection, knapsack, bit strings |
| `Range<T>` | `Vec<genotypes::Range<T>>` | Numeric parameters with bounds (`i32`, `i64`, `f32`, `f64`) |
| `ListChromosome<T>` | `Vec<genotypes::List<T>>` | Values of a finite allele set |
| `UniqueChromosome<T>` | `Vec<UniqueGenotype<T>>` | Permutations (TSP, orderings) |
| `MultiUniqueChromosome<T>` | several groups of `UniqueGenotype<T>` | Several independent permutations at once |
| `MultiRangeChromosome<T>` | `Vec<MultiRangeGenotype<T>>` | Numeric parameters with bounds and mutation rate per gene |
| `gp::GpChromosome<N>` | an expression tree | Genetic programming, see [below](#gpchromosome) |

All but `GpChromosome` implement `ChromosomeT` and `LinearChromosome`, have public `dna`, `fitness`
(`f64`), `age` (`usize`) and `fitness_fn` fields, and start with a NaN fitness, which means "not
evaluated yet".

The permutation types reject operators that would repeat or lose an element: `Ga::build()` returns
an error for them (`OperatorCompat`). `IslandGa`, `Nsga2Ga` and `IslandNsga2Ga` reject the same
operators from `build()`, `validate()` and `run()`, with a `GaError::ConfigurationError`, through
`LinearChromosome::check_operators`. The default crossover is `Uniform`, which `UniqueChromosome`
rejects, so choose one such as `Order` or `Pmx` with `with_crossover_method`. A permutation type of
your own is checked by these three engines only if it overrides `check_operators`; see
[traits.md](traits.md#operatorcompat-and-the-engines). The other multi-objective engines do not
check operators.

### MultiUniqueChromosome in `Ga`

`Ga` runs `MultiUniqueChromosome<T>` when you give it a template with `with_chromosome_template`. The
engine clones the template for every individual it creates, without its fitness, age or DNA, so every
individual keeps the groups of the template. The initialization function returns the whole DNA of one
individual: one permutation per group, one after the other.

```rust
use genetic_algorithms::chromosomes::MultiUniqueChromosome;
use genetic_algorithms::configuration::ProblemSolving;
use genetic_algorithms::ga::Ga;
use genetic_algorithms::genotypes::UniqueGenotype;
use genetic_algorithms::initializers::unique_random_initialization;
use genetic_algorithms::operations::{Crossover, Mutation, Selection, Survivor};
use genetic_algorithms::traits::{
    ConfigurationT, CrossoverConfig, LinearChromosome, MutationConfig, SelectionConfig,
    StoppingConfig,
};

// Two groups of five values: the DNA holds 10 genes, the groups are (0, 4) and (5, 9).
let first: Vec<i32> = (0..5).collect();
let second: Vec<i32> = (10..15).collect();
let template = MultiUniqueChromosome::<i32>::new(vec![first.clone(), second.clone()]);

let mut ga = Ga::new()
    .with_population_size(20)
    .with_chromosome_template(template)
    .with_initialization_fn(move |_n: usize, _: Option<&[UniqueGenotype<i32>]>| {
        let mut dna = unique_random_initialization(&first);
        dna.extend(unique_random_initialization(&second));
        dna
    })
    // The number of genes that sit on their own position inside the group.
    .with_fitness_fn(|dna: &[UniqueGenotype<i32>]| {
        dna.iter()
            .enumerate()
            .filter(|(i, gene)| gene.id as usize == i % 5)
            .count() as f64
    })
    .with_selection_method(Selection::Random)
    .with_crossover_method(Crossover::MultiGroupOx)
    .with_mutation_method(Mutation::Swap)
    .with_survivor_method(Survivor::Fitness)
    .with_problem_solving(ProblemSolving::Maximization)
    .with_max_generations(15)
    .with_rng_seed(42)
    .build()
    .expect("valid configuration");

let population = ga.run().expect("the run reaches the end");
// Every individual, and the best one, still has its two groups.
assert_eq!(population.best_chromosome.group_ranges(), vec![(0, 4), (5, 9)]);
```

The other engines do not support this type, because they create chromosomes without groups. Only `Ga`
takes a template.

Which operators suit the type:

- The valid crossovers are `MultiGroupPmx`, `MultiGroupOx`, `Clone` and `Rejuvenate`; the valid
  mutations are `Swap` and `Inversion`. `Ga::build()` rejects the others, `Insertion` among them,
  because an insertion adds a gene and breaks the groups. `Swap` and `Inversion` stay inside one group.
- Of the crossovers, only `MultiGroupOx` mixes the parents. The children of `MultiGroupPmx` equal the
  parents (see [crossover.md](operators/crossover.md#multigrouppmx-and-multigroupox)), and `Clone` and
  `Rejuvenate` copy them, so with those three the order of the genes changes by mutation alone.
- Without the template, `MultiGroupPmx` and `MultiGroupOx` return a `ConfigurationError` that names
  `with_chromosome_template`. `Clone` and `Rejuvenate` do not, and then the mutations move genes
  between groups, because the individuals have no groups.

Which mutation suits which type is in
[operators/mutation.md](operators/mutation.md).

## Usage

The engines create and evaluate chromosomes for you. By hand it looks like this:

```rust
use genetic_algorithms::chromosomes::{Binary, Range};
use genetic_algorithms::fitness::count_true;
use genetic_algorithms::genotypes::Range as RangeGene;
use genetic_algorithms::traits::{ChromosomeT, LinearChromosome};

let mut binary = Binary::new();
binary.dna_from_string("10101").unwrap(); // Err for anything but '0' and '1'
binary.set_fitness_fn(count_true);
binary.calculate_fitness();
assert_eq!(binary.fitness(), 3.0);
assert_eq!(binary.phenotype(), "10101");

let mut range = Range::<i32>::new();
range.dna.push(RangeGene::new(0, vec![(0, 10)], 7));
range.dna.push(RangeGene::new(1, vec![(0, 5)], 3));
range.set_fitness_fn(|dna| dna.iter().map(|gene| gene.value() as f64).sum());
range.calculate_fitness();
assert_eq!(range.fitness(), 10.0);
assert_eq!(range.dna().len(), 2);
```

To write a chromosome of your own, see [traits.md](traits.md#a-chromosome-of-your-own).

## ChromosomeLength

`ChromosomeLength` controls whether a chromosome's DNA length is fixed or allowed to vary during evolution. It is used by `Mutation::Insertion` and `Mutation::Deletion` to enforce length bounds, and by `Crossover::VariableLength` to describe alignment intent.

```rust
use genetic_algorithms::chromosomes::ChromosomeLength;

// Fixed: length-changing mutations return GaError::MutationError.
let fixed = ChromosomeLength::Fixed(10);

// Variable: Insertion grows up to max, Deletion shrinks down to min.
let variable = ChromosomeLength::Variable { min: 2, max: 20 };
```

**Variants:**

| Variant | Description |
|---------|-------------|
| `Fixed(usize)` | Chromosome length is constant. `Insertion` and `Deletion` return `GaError::MutationError`. |
| `Variable { min, max }` | Chromosome length may vary between `min` and `max` (inclusive). |

**Builder integration:**

```rust
use genetic_algorithms::chromosomes::{ChromosomeLength, Range};
use genetic_algorithms::ga::Ga;
use genetic_algorithms::operations::Mutation;
use genetic_algorithms::traits::{ConfigurationT, MutationConfig, SurvivorConfig};

let ga: Ga<Range<f64>> = Ga::new()
    .with_population_size(50)
    .with_chromosome_length(ChromosomeLength::Variable { min: 2, max: 20 })
    .with_mutation_method(Mutation::Insertion)
    .with_length_penalty(0.005) // optional parsimony pressure
    .build()
    .expect("valid configuration");
```

**Added in:** v3.0.0

## GpChromosome

`GpChromosome<N>` is the library-provided tree chromosome for Genetic Programming. It implements `ChromosomeT` but **not** `LinearChromosome` — `dna()`, `dna_mut()`, and `set_dna()` all panic. Use `GpGa<N>`, not `Ga<U>`, for tree chromosomes.

See [Genetic Programming guide](gp.md) for complete documentation.

**Key types in `gp` module:**

| Type | Description |
|------|-------------|
| `GpChromosome<N>` | Concrete tree chromosome wrapping a `Node<N>` |
| `GpGene` | Marker gene type (zero-sized; satisfies `ChromosomeT::Gene` bound) |
| `TreeChromosome` | Supertrait of `ChromosomeT` for tree chromosomes — provides `tree()`, `tree_mut()`, `depth()`, `node_count()` |
| `Node<N>` | Recursive expression tree (`Function { value, children }` or `Terminal(N)`) |
| `GpNode` | Trait to implement on your primitive-set enum |

**Added in:** v3.0.0

## Related

- [Genotypes Documentation](genotypes.md)
- [Traits Documentation](traits.md)
- [Genetic Programming](gp.md)
- [Mutation Operators](operators/mutation.md)
- [Selection Operators](operators/selection.md)
- [Source: `src/types/chromosomes/mod.rs`](../src/types/chromosomes/mod.rs)
- [Source: `src/engines/gp/chromosome.rs`](../src/engines/gp/chromosome.rs)
- [Examples](examples.md)
