# Genotypes

> The built-in gene types, and how to write your own.

## Gene types

| Type | Holds | Chromosome |
|------|-------|------------|
| `Binary` | a `bool` | `chromosomes::Binary` |
| `Range<T>` | a number inside one or more ranges | `chromosomes::Range<T>` |
| `List<T>` | one value of a finite allele set | `chromosomes::ListChromosome<T>` |
| `UniqueGenotype<T>` | one element of a permutation | `chromosomes::UniqueChromosome<T>`, `MultiUniqueChromosome<T>` |
| `MultiRangeGenotype<T>` | a number with bounds and a mutation rate of its own | `chromosomes::MultiRangeChromosome<T>` |

All of them implement `GeneT`, whose `id()` identifies the gene inside its chromosome. The
numeric ones (`f32` and `f64`) also implement [`RealGene`](traits.md#realgene).

## Usage

```rust
use genetic_algorithms::genotypes::{Binary, List, Range};
use genetic_algorithms::traits::GeneT;

// Binary: the fields are public.
let mut bit = Binary { id: 1, value: false };
bit.set_id(2);
bit.set_value(true);
assert_eq!((bit.id(), bit.value()), (2, true));

// Range: id, allowed ranges and value.
let mut number = Range::new(1, vec![(0, 10), (20, 30)], 5);
number.set_value(25);
assert_eq!(number.value(), 25);

// List: the id is the index into the allele set, and the value follows it.
let mut colour = List::new(0, vec!["red", "green", "blue"], "red").unwrap();
colour.set_id(2);
assert_eq!(colour.value(), "blue");
```

`Range::set_value` does not check the value against the ranges. The operators and the initializers
keep it inside them.

## A gene of your own

```rust
use genetic_algorithms::traits::GeneT;

#[derive(Clone, Default)]
struct Task {
    id: i32,
    minutes: u32,
}

impl GeneT for Task {
    fn id(&self) -> i32 {
        self.id
    }
    fn set_id(&mut self, id: i32) -> &mut Self {
        self.id = id;
        self
    }
}
```

`GeneT` requires `Default + Clone + Send + Sync`. See [traits.md](traits.md) for a chromosome that
uses a custom gene.

## Related

- [chromosomes.md](chromosomes.md) — Chromosome types
- [initializers.md](initializers.md) — Random DNA for each gene type
- [Source: src/types/genotypes/mod.rs](../src/types/genotypes/mod.rs)
