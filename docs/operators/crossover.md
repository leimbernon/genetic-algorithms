# Crossover Operators

> How the parents are combined into offspring.

## Overview

A crossover operator takes two parents and returns two offspring. `Undx`, `Spx` and `Pcx` take three or more parents and compute one offspring; `Ga` adds a copy of the second parent.

## Available Operators

| Variant | Chromosomes | Description |
|---------|-------------|-------------|
| `Uniform` (default) | any | Each gene comes from either parent with equal probability |
| `SinglePoint` | any | Swaps the tails after one cut point |
| `MultiPoint` | any | Alternates segments between several cut points |
| `Arithmetic` | `Range<T>` | Weighted average of the parents |
| `BlendAlpha` | `Range<T>` | Random value in the interval of the parents, extended by alpha (BLX-α) |
| `Sbx` | `Range<T>` | Simulated binary crossover |
| `Undx { num_parents }` | real-valued | Normal distribution around the centroid of the parents |
| `Spx { num_parents }` | real-valued | Uniform sample of the expanded simplex of the parents |
| `Pcx { num_parents }` | real-valued | Normal distribution around the first parent |
| `Cycle` | permutation | Keeps every gene in the position of one of its parents |
| `Order` | permutation | Keeps a segment of one parent and the relative order of the other (OX) |
| `Pmx` | permutation | Keeps a segment and maps the conflicts (PMX) |
| `EdgeRecombination` | permutation | Keeps the neighbours of each gene |
| [`MultiGroupPmx`, `MultiGroupOx`](#multigrouppmx-and-multigroupox) | `MultiUniqueChromosome<T>` | PMX or OX inside each group; read the section before you choose |
| `VariableLength(AlignmentStrategy)` | any | Single point for parents of different lengths |
| `Clone` | any | Copies the parents |
| `Rejuvenate` | any | Copies the parents with age 0 |

"Permutation" means that no gene id is repeated in the DNA, as in `UniqueChromosome<T>`. "Real-valued" means that the genes implement [`RealGene`](../traits.md#realgene), as `Range<f64>` and `Range<f32>` do. `Ga::build()` returns an error for the combinations of operator and built-in chromosome that cannot work. `IslandGa`, `Nsga2Ga` and `IslandNsga2Ga` check only the permutation types, see [Chromosomes](../chromosomes.md).

### Common Parameters

| Builder | Default | Used by |
|---------|---------|---------|
| `with_crossover_method(Crossover)` | `Uniform` | — |
| `with_crossover_probability_max(f64)` | `1.0` | Probability that a group of parents crosses |
| `with_crossover_probability_min(f64)` | `0.0` | Lower bound with `with_adaptive_ga(true)` |
| `with_crossover_number_of_points(usize)` | none, required | `MultiPoint` |
| `with_sbx_eta(f64)` | `2.0` | `Sbx` |
| `with_blend_alpha(f64)` | `0.5` | `BlendAlpha` |
| `with_undx_sigma_xi(f64)` | `0.35 / sqrt(num_parents - 1)` | `Undx` |
| `with_undx_sigma_eta(f64)` | `0.35 / sqrt(num_parents)` | `Undx` |
| `with_pcx_sigma_eta(f64)`, `with_pcx_sigma_zeta(f64)` | `0.1` | `Pcx` |

The weight of `Arithmetic` is the field `CrossoverConfiguration::arithmetic_alpha`, `0.5` by default. It has no builder method.

In `Ga`, a group that does not cross makes no offspring. In `IslandGa`, it passes copies of its parents to the mutation.

## Usage

```rust
use genetic_algorithms::chromosomes::Range;
use genetic_algorithms::ga::Ga;
use genetic_algorithms::operations::Crossover;
use genetic_algorithms::traits::{ConfigurationT, CrossoverConfig};

let _builder = Ga::<Range<f64>>::new()
    .with_crossover_method(Crossover::Sbx)
    .with_sbx_eta(15.0)
    .with_crossover_probability_max(0.9);
```

An operator can also be called on its own:

```rust
use genetic_algorithms::chromosomes::Range;
use genetic_algorithms::configuration::CrossoverConfiguration;
use genetic_algorithms::genotypes::Range as Gene;
use genetic_algorithms::operations::{crossover, Crossover};
use genetic_algorithms::traits::{ChromosomeT, LinearChromosome};
use std::borrow::Cow;

let parent = |value: f64| {
    let mut c = Range::<f64>::new();
    c.set_dna(Cow::Owned(vec![Gene::new(0, vec![(0.0, 10.0)], value); 4]));
    c
};
let configuration = CrossoverConfiguration {
    method: Crossover::Arithmetic,
    ..Default::default()
};
let children = crossover::factory(&parent(2.0), &parent(4.0), configuration).unwrap();
assert_eq!(children.len(), 2);
assert!(children.iter().all(|c| c.dna().iter().all(|g| g.value == 3.0)));
```

## Operator Details

### Uniform, SinglePoint and MultiPoint

They exchange whole genes and never create new values, so the mutation has to do that. The parents need DNA of the same length. `SinglePoint` keeps genes that are close together in the DNA; `Uniform` mixes the most.

### Arithmetic, BlendAlpha and Sbx

They create new values between or around those of the parents, inside the range of the gene. A larger `eta` in `Sbx` keeps the children closer to the parents (typical values: 2 to 20). A larger alpha in `BlendAlpha` explores further outside the parents.

### Undx, Spx and Pcx

They need at least three parents. Choose the number in the variant, for example `Crossover::Undx { num_parents: 3 }`, and `Ga` selects groups of that size. The other engines select two parents and cannot use them. Call `crossover::factory_multi_parent` to use them outside an engine.

### Cycle, Order, Pmx and EdgeRecombination

They return valid permutations. Choose by what matters in the problem: the absolute position (`Cycle`, `Pmx`), the relative order (`Order`), or which genes are next to each other (`EdgeRecombination`, for example in a tour).

### MultiGroupPmx and MultiGroupOx

They work on `MultiUniqueChromosome<T>`, where the DNA holds several permutations. Genes never cross from one group to another. In `Ga` they work when you give the engine a template with `with_chromosome_template`, see the [example](../chromosomes.md#multiuniquechromosome-in-ga). Without a template, or in another engine, they return a `ConfigurationError`, because the chromosomes have no groups. You can also call them with `crossover::factory` on chromosomes made with `MultiUniqueChromosome::new(groups)`.

The two do not mix the parents alike. `MultiGroupPmx` keeps each group of one parent whole, so its children equal the parents and only the mutation changes the order of the genes. `MultiGroupOx` mixes the two parents in every group of four or more genes, so prefer it.

### VariableLength

For parents of different lengths; every other operator returns an error for them. `AlignmentStrategy::Trim` cuts both to the shorter one. `AlignmentStrategy::Pad` extends the shorter one to the longer. Use it in `Ga` or `IslandGa` with `ChromosomeLength::Variable { min, max }`.

### Clone and Rejuvenate

No genetic exchange, for runs that only mutate. The engines give every offspring age 0, so both behave the same there.

### Adaptive probability

With `with_adaptive_ga(true)`, `Ga` gives couples with a parent above the average a crossover probability that falls from the maximum to 0 as the parent approaches the best of the population, and the minimum probability to the others. "Above" follows `ProblemSolving`. `crossover::aga_probability` computes it for values where higher is better.

## Related

- [Operations Overview](../operations.md)
- [Mutation Operators](mutation.md)
- [`crossover` on docs.rs](https://docs.rs/genetic_algorithms/latest/genetic_algorithms/operations/crossover/index.html)
