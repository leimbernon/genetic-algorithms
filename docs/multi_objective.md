# Multi-Objective Concepts

> Shared utilities for all multi-objective engines: Pareto dominance, non-dominated sorting, crowding distance, reference point generation, and quality indicators.

## Overview

The `multi_objective` module hosts the building blocks shared by all six multi-objective engines (NSGA-II, NSGA-III, MOEA/D, SPEA2, SMS-EMOA, IBEA). It provides non-dominated sorting, Pareto individual and front types, dominance predicates, quality indicators, and the `ObjectiveFn` type alias.

Every multi-objective engine re-exports these symbols for backward compatibility — existing user code continues to work via paths like `genetic_algorithms::nsga2::pareto::ParetoIndividual`.

## A complete run

The engines take the objectives from the chromosome. Write a chromosome whose `calculate_fitness` stores one value per objective, and return them from `VectorFitness::fitness_values`. The scalar `fitness` is not used.

```rust
use genetic_algorithms::chromosomes::ChromosomeLength;
use genetic_algorithms::configuration::GaConfiguration;
use genetic_algorithms::genotypes::Range as Gene;
use genetic_algorithms::initializers::range_random_initialization;
use genetic_algorithms::nsga2::{configuration::Nsga2Configuration, Nsga2Ga};
use genetic_algorithms::operations::mutation::ValueMutable;
use genetic_algorithms::traits::{
    ChromosomeT, ConfigurationT, LinearChromosome, OperatorCompat, RealValuedMutation,
    VectorFitness,
};
use std::borrow::Cow;

/// ZDT1: `f1` and `f2` cannot both be at their minimum.
#[derive(Debug, Clone, Default)]
struct Zdt1 {
    dna: Vec<Gene<f64>>,
    fitness: f64,
    objectives: Vec<f64>,
}

impl ChromosomeT for Zdt1 {
    type Gene = Gene<f64>;
    fn calculate_fitness(&mut self) {
        let x = self.dna[0].value;
        let rest = &self.dna[1..];
        let g = 1.0 + 9.0 * rest.iter().map(|g| g.value).sum::<f64>() / rest.len() as f64;
        self.objectives = vec![x, g * (1.0 - (x / g).sqrt())];
    }
    fn fitness(&self) -> f64 { self.fitness }
    fn set_fitness(&mut self, fitness: f64) -> &mut Self { self.fitness = fitness; self }
    fn age(&self) -> usize { 0 }
    fn set_age(&mut self, _: usize) -> &mut Self { self }
}

impl LinearChromosome for Zdt1 {
    fn dna(&self) -> &[Gene<f64>] { &self.dna }
    fn dna_mut(&mut self) -> &mut [Gene<f64>] { &mut self.dna }
    fn set_dna<'a>(&mut self, dna: Cow<'a, [Gene<f64>]>) -> &mut Self {
        self.dna = dna.into_owned();
        self
    }
    fn set_fitness_fn<F>(&mut self, _: F) -> &mut Self
    where
        F: Fn(&[Gene<f64>]) -> f64 + Send + Sync + 'static,
    {
        self
    }
}

impl VectorFitness for Zdt1 {
    fn fitness_values(&self) -> &[f64] { &self.objectives }
    fn set_fitness_values(&mut self, values: Vec<f64>) { self.objectives = values; }
}

// The defaults are enough for mutations that move genes, such as `Swap`.
impl ValueMutable for Zdt1 {}
impl RealValuedMutation for Zdt1 {}
impl OperatorCompat for Zdt1 {}

let mut engine = Nsga2Ga::<Zdt1>::new(
    Nsga2Configuration::new()
        .with_num_objectives(2)
        .with_population_size(60)
        .with_max_generations(50),
    GaConfiguration::default().with_chromosome_length(ChromosomeLength::Fixed(10)),
)
.with_initialization_fn(|n, _| {
    range_random_initialization(n, Some(&[Gene::new(0, vec![(0.0, 1.0)], 0.0)]))
})
.build()
.unwrap();

let front = engine.run().unwrap();
assert!(!front.is_empty());
for solution in &front.individuals {
    println!("{:?}", solution.objectives);
}
```

The other engines are used in the same way. Change the engine and its configuration:

| Engine | Configuration | Guide |
|--------|---------------|-------|
| `nsga2::Nsga2Ga` | `Nsga2Configuration` | [NSGA-II](engines.md#nsga2gau--nsga-ii) |
| `nsga3::Nsga3Ga` | `Nsga3Configuration` | [NSGA-III](nsga3.md) |
| `moead::MoeaDGa` | `MoeaDConfiguration` | [MOEA/D](moead.md) |
| `spea2::Spea2Ga` | `Spea2Configuration` | [SPEA2](spea2.md) |
| `sms_emoa::SmsEmoaGa` | `SmsEmoaConfiguration` | [SMS-EMOA](sms_emoa.md) |
| `ibea::IbeaGa` | `IbeaConfiguration` | [IBEA](ibea.md) |

What they share:

- Every objective is minimised unless `with_objective_directions` says otherwise.
- `run()` returns a `ParetoFront`; `NSGA-II` also has `run_with_callback`.
- From `GaConfiguration` they read the crossover, the mutation, the chromosome length and the seed. They have their own parent and survivor selection, population size and generation limit, and ignore those of `GaConfiguration`.
- The default mutation probability is `0.1`.
- Only `Nsga2Ga` and `IslandNsga2Ga` check the crossover and the mutation against the chromosome type, through `LinearChromosome::check_operators`; with the other engines, choosing valid operators is up to you.
- The chromosome length has to be `ChromosomeLength::Fixed`.
- `Crossover::Sbx`, `BlendAlpha` and `Arithmetic` accept only the built-in `Range<T>`, whose fitness has a single value, so they do not work here. Use `Uniform`, `SinglePoint` or `MultiPoint`. For real-valued mutation, implement the methods of `ValueMutable` or `RealValuedMutation` in your type; see [Traits](traits.md).

## Key Types

| Type | Description |
|------|-------------|
| `ObjectiveDirection` | `Minimize` or `Maximize` per objective. |
| `ObjectiveFn<G>` | Closure signature `fn(&[G]) -> f64` for one objective. |
| `ParetoIndividual<U>` | Chromosome + objective vector + rank + crowding distance + constraint violation. |
| `ParetoFront<U>` | Ordered collection of non-dominated individuals. |
| `RunOutcome<F>` | A Pareto front `F` plus the generations fully executed and the termination cause. Returned by `run_with_callback` of `Nsga2Ga` and `IslandNsga2Ga`. |

## Non-Dominated Sorting

The `non_dominated_sort` module provides:

- **`non_dominated_sort(objectives)`** — Fast non-dominated sorting (Deb et al. 2002). Returns fronts, each front being a `Vec<usize>` of indices into the input.
- **`non_dominated_sort_with_directions(objectives, directions)`** — Direction-aware variant supporting per-objective Minimize/Maximize.
- **`assign_ranks(ranks, fronts)`** — Populates a rank vector from sorted fronts.

Non-dominated sorting is O(M*N^2) in the worst case (M objectives, N individuals).

## Quality Indicators

The `indicators` module provides pure functions for evaluating Pareto front quality. All functions treat the objectives as minimised and return `Result<f64, GaError>`.

| Function | Description | Lower Bound | Direction |
|----------|-------------|-------------|-----------|
| `hypervolume(points, reference_point)` | Dominated hypervolume (S-metric), exact for two or more objectives. | 0 | Higher is better |
| `generational_distance(front, true_front, power)` | GD — average distance from each point to the nearest true Pareto point. | 0 | Lower is better |
| `inverted_generational_distance(front, true_front, power)` | IGD — average distance from each true Pareto point to the nearest found point. | 0 | Lower is better |
| `spread(front, extreme_points)` | Spread (Delta) — measures the spread of the front. | 0 | Lower is better |

### Hypervolume

The dominated hypervolume (or S-metric) measures the volume of objective space that is dominated by a set of points with respect to a reference point. It is the only unary quality indicator that is strictly monotonic with respect to Pareto dominance: if front A dominates front B, A's hypervolume is larger.

The value is exact for two or more objectives: it is never sampled or approximated, and the number of objectives has no limit. The cost is O(n^(d-1) log n) for n points and d objectives, so each further objective multiplies the time by about the number of points. With many objectives or many points a call can take a long time without any error; for more than 4 or 5 objectives prefer [NSGA-III](nsga3.md) or [MOEA/D](moead.md), which do not compute it. `SmsEmoaGa` calls it in every generation, see [SMS-EMOA](sms_emoa.md).

Available via `genetic_algorithms::multi_objective::indicators::hypervolume`.

### Generational Distance (GD)

GD measures the convergence of an obtained Pareto front to the true Pareto front by computing the average Euclidean distance from each obtained point to the nearest point on the true front. Lower values indicate better convergence.

### Inverted Generational Distance (IGD)

IGD is the mirror of GD: for each point on the true Pareto front, compute the distance to the nearest point on the obtained front, then average. IGD captures both convergence and diversity — an obtained front must cover the entire true front to achieve a low IGD value.

### Spread (Delta)

Spread measures the diversity of the obtained front by computing the relative gap between consecutive solutions on the front. A spread of 0 means perfectly uniform spacing.

## Usage Example

```rust
use genetic_algorithms::multi_objective::indicators::{
    generational_distance, hypervolume, inverted_generational_distance, spread,
};

let front = vec![vec![0.1, 0.9], vec![0.3, 0.6], vec![0.5, 0.4], vec![0.8, 0.2]];
let true_front =
    vec![vec![0.0, 1.0], vec![0.25, 0.75], vec![0.5, 0.5], vec![0.75, 0.25], vec![1.0, 0.0]];

// Every point has to be below the reference point.
let volume = hypervolume(&front, &[1.0, 1.0]).unwrap();
// The last argument is the power of the mean, usually 2.
let gd = generational_distance(&front, &true_front, 2.0).unwrap();
let igd = inverted_generational_distance(&front, &true_front, 2.0).unwrap();
// The extreme points of the true front.
let delta = spread(&front, &[vec![0.0, 1.0], vec![1.0, 0.0]]).unwrap();
println!("volume {volume:.3}, GD {gd:.3}, IGD {igd:.3}, spread {delta:.3}");
```

## Pareto Selection and Comparison

The `pareto` module provides:

- `ParetoIndividual<U>` — a wrapper type holding a chromosome, its objective vector (Vec<f64>), rank, crowding distance, and constraint violation.
- `ParetoFront<U>` — a container for non-dominated solutions, providing iteration, length, and access to the underlying individuals.
- `dominates_with_directions(a, b, directions)` — checks if individual a dominates individual b considering per-objective directions.

## See Also

- [NSGA-II](engines.md#nsga2gau--nsga-ii) — First MO engine, uses non-dominated sort + crowding distance
- [NSGA-III](nsga3.md) — Reference-point based many-objective extension
- [MOEA/D](moead.md) — Decomposition-based approach
- [SPEA2](spea2.md) — Archive-based strength Pareto approach
- [SMS-EMOA](sms_emoa.md) — Hypervolume contribution-based selection
- [IBEA](ibea.md) — Indicator-based selection
- [Engines Overview](engines.md) — Full engine decision matrix
