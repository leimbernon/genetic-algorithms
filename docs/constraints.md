# Constraints

> Constraint handling system for single-objective GA with three penalty strategies and Deb's feasibility rules.

## Overview

The constraint handling system provides strategies for enforcing constraints on single-objective optimization problems. You give the engine one or more constraint functions. Each returns how much a solution violates a constraint, and the engine uses the total to make an infeasible solution rank worse than a feasible one. It can do that with a **penalty** added to the fitness, with **Deb's feasibility rules**, or with both.

The library provides:
- **Three penalty strategies**: Static, Dynamic and Adaptive. `PenaltyStrategy::None` applies no penalty. Combined with the feasibility rules, it ranks infeasible individuals below feasible ones, and it does not discard them.
- **Feasibility rules** (`ConstraintHandling::FeasibilityRules`), applied to the whole population in every generation.
- A `total_violation()` helper function to add up per-constraint violations in your own code.
- `Ga::with_repair_operator`, which takes a closure that repairs infeasible chromosomes. It runs on the initial population and on the offspring of every generation, before the penalty is applied.

**Penalty direction**: For **Minimization** and **FixedFitness** problems, penalties are **added** to the raw fitness (violations increase the score, making the candidate worse). For **Maximization** problems, penalties are **subtracted** from the raw fitness (violations decrease the score, making the candidate worse). This ensures violations always make the penalised fitness worse regardless of the optimisation direction.

## Key Concepts

### PenaltyStrategy

| Variant | Formula (Minimization) | Formula (Maximization) | Description |
|---------|------------------------|------------------------|-------------|
| `None` | No penalty | No penalty | Infeasible solutions handled only by feasibility rules |
| `Static { coefficient }` | `fitness + R * sum(violations)` | `fitness - R * sum(violations)` | Fixed penalty coefficient R |
| `Dynamic { c, alpha, beta }` | `fitness + (C*g)^a * sum(v^b)` | `fitness - (C*g)^a * sum(v^b)` | Joines & Houck (1994) — penalty increases with generation |
| `Adaptive { initial_coefficient, window_size }` | `fitness + R * sum(violations)` | `fitness - R * sum(violations)` | Bean & Hadj-Alouane (1997) — R starts at `initial_coefficient`. After each window of `window_size` generations it is raised by 10 % if the best individual was infeasible for the whole window, and lowered by 10 % if it was feasible for the whole window (see [How the Adaptive coefficient moves](#how-the-adaptive-coefficient-moves)) |

> **Note**: For `FixedFitness`, penalties are added (same as Minimization). The formulas above show Minimization; for Maximization the penalty is subtracted so violations always worsen the penalised fitness.

### ConstraintHandling

| Variant | Description |
|---------|-------------|
| `FeasibilityRules` | Deb's feasibility rules (Deb, 2000): (1) Between two feasible individuals, the one with better fitness wins. (2) Feasible always beats infeasible. (3) Between two infeasible individuals, the one with lower total violation wins. |

#### How the rules work in a run

With `ConstraintHandling::FeasibilityRules` and constraint functions set:

- The rules are applied to parents and offspring together in every generation, before elitism and survivor selection. This holds in `run()` and in `run_lexicase()`.
- A feasible individual keeps its fitness. An infeasible individual gets a fitness computed from the worst feasible fitness in the population and its own violation. It therefore ranks below every feasible individual, and infeasible individuals are ordered by violation. This means the fitness you read for an infeasible individual is not its objective value.
- The order holds at any scale. When the worst feasible fitness is so large that adding a violation would be lost in rounding (for example 1e30), each higher violation still gets a fitness that is worse by at least the smallest possible step. A feasible fitness beyond 1.7e308 on the worse side (`f64::MAX` or infinity when minimising) is moved to 1.7e308, because no finite value would rank below it.
- A feasible individual always replaces an infeasible best. Among infeasible bests, the one with the lower violation wins.
- Only a feasible individual can stop the run through the fitness target. An infeasible individual that reaches the target value does not count.
- When a penalty strategy is also set, the rules take precedence. The penalty then only shapes the fitness that local search sees, and the Adaptive coefficient does not move.

### Constraint Violation Format

Each constraint function receives the DNA of one individual and returns a violation as an `f64`: 0 means satisfied and any positive value means violated. The engine adds up the values of all constraint functions itself, and an individual is feasible when the total is not positive. `total_violation(&[f64])` is a helper for your own code, for example to check a result afterwards:

```rust,ignore
let violations = vec![
    (2.0 - x).max(0.0),  // x >= 2
    (x - 5.0).max(0.0),  // x <= 5
];
let total = genetic_algorithms::constraints::total_violation(&violations);
```

## Usage Example

```rust,ignore
use genetic_algorithms::chromosomes::Range as RangeChromosome;
use genetic_algorithms::configuration::ProblemSolving;
use genetic_algorithms::constraints::PenaltyStrategy;
use genetic_algorithms::ga::Ga;
use genetic_algorithms::genotypes::Range as RangeGene;
use genetic_algorithms::initializers::range_random_initialization;
use genetic_algorithms::operations::{Crossover, GaussianParams, Mutation, Selection, Survivor};
use genetic_algorithms::traits::{
    ConfigurationT, CrossoverConfig, LinearChromosome, MutationConfig, SelectionConfig,
    StoppingConfig,
};
use genetic_algorithms::ChromosomeLength;

// Minimize x^2 subject to x >= 2 and x <= 5. The optimum is x = 2.
let alleles = vec![RangeGene::new(0, vec![(0.0_f64, 10.0_f64)], 0.0)];

// One closure per constraint. Closures of different types do not fit in one
// `Vec`, so write the element type out: closures that capture nothing then
// coerce to function pointers.
let constraints: Vec<fn(&[RangeGene<f64>]) -> f64> = vec![
    |dna| (2.0 - dna[0].value).max(0.0), // x >= 2
    |dna| (dna[0].value - 5.0).max(0.0), // x <= 5
];

let mut ga: Ga<RangeChromosome<f64>> = Ga::new()
    .with_chromosome_length(ChromosomeLength::Fixed(1))
    .with_population_size(100)
    .with_initialization_fn(move |genes_per_chromosome, _| {
        range_random_initialization(genes_per_chromosome, Some(&alleles))
    })
    .with_fitness_fn(|dna: &[RangeGene<f64>]| -> f64 {
        let x = dna[0].value;
        x * x
    })
    .with_selection_method(Selection::Tournament)
    .with_crossover_method(Crossover::BlendAlpha)
    .with_mutation_method(Mutation::Gaussian(GaussianParams { sigma: None }))
    .with_survivor_method(Survivor::Fitness)
    .with_problem_solving(ProblemSolving::Minimization)
    .with_constraint_fns(constraints)
    .with_penalty_strategy(PenaltyStrategy::Static { coefficient: 100.0 })
    .with_max_generations(200)
    .build()
    .expect("Valid configuration");

let population = ga.run().expect("GA run failed");
println!("best x = {}", population.best_chromosome.dna()[0].value);
```

See `examples/constrained_g1.rs` for a larger example with three constraints.

## Configuration

Configure constraints on `Ga` using:

```rust,ignore
// Static penalty
.with_penalty_strategy(PenaltyStrategy::Static { coefficient: 100.0 })

// Dynamic penalty (Joines & Houck 1994)
.with_penalty_strategy(PenaltyStrategy::Dynamic {
    c: 0.5,
    alpha: 1.0,
    beta: 2.0,
})

// Adaptive penalty (Bean & Hadj-Alouane 1997)
.with_penalty_strategy(PenaltyStrategy::Adaptive {
    initial_coefficient: 1.0,
    window_size: 10,
})

// Deb's feasibility rules, with or without a penalty strategy
.with_constraint_handling(ConstraintHandling::FeasibilityRules)
```

The constraint functions are provided with `.with_constraint_fns(vec![..])`, one function per constraint, each returning one `f64`:

```rust,ignore
let constraints: Vec<fn(&[RangeGene<f64>]) -> f64> = vec![
    |dna| (2.0 - dna[0].value).max(0.0),
    |dna| (dna[1].value - 5.0).max(0.0),
];

.with_constraint_fns(constraints)
```

## How the Adaptive coefficient moves

`PenaltyStrategy::Adaptive` starts with the penalty coefficient at `initial_coefficient`. In every generation it looks at the best individual of the population (the lowest fitness when minimising, the highest when maximising) and records whether that individual is feasible. At the end of each window of `window_size` generations it changes the coefficient:

- **The best was infeasible in every generation of the window**: the coefficient is multiplied by 1.1, so infeasible solutions are punished harder.
- **The best was feasible in every generation of the window**: the coefficient is divided by 1.1, so the search can get closer to the boundary of the feasible region.
- **A mixed window**: nothing changes.

Worked example with `window_size` 10: generations 1 to 10 all have an infeasible best, so at the end of generation 10 the coefficient goes from 1.0 to 1.1. Generations 11 to 20 have a feasible best in 7 generations and an infeasible one in 3, so it stays at 1.1. Generations 21 to 30 all have a feasible best, so at the end of generation 30 it goes back to 1.0. A `window_size` of 0 never adjusts the coefficient.

Lowering stops at 0.001 and raising stops at 1e12. An `initial_coefficient` outside that range is not pulled into it: one below 0.001 is not lowered further (the first raise takes it to at least 0.001), and one above 1e12 is not raised further.

When the coefficient changes, every individual and the best so far are priced again on the new coefficient. This needs no fitness function calls. As a consequence, the **reported best fitness may move at a window boundary even though the solution is the same**. This is expected, and it is not progress: a re-priced best does not reset the stagnation counter or count as an improvement. Pricing again also rounds the last digits, so after the first change a new best must beat the old one by more than that rounding error (far below any difference you would see in practice).

With the feasibility rules on, the coefficient does not move.

> **Upgrading from 3.1**: the direction used to be documented the other way round. The 3.2.0 behaviour follows Bean & Hadj-Alouane (1997): an infeasible best raises the coefficient. See [MIGRATION.md](../MIGRATION.md).

## Things to know

- **Constraint functions run several times per individual per generation** (when it is scored, when the feasibility rules rank it, when the best so far is updated, and when the fitness target is checked). Keep them cheap and free of side effects, and make them deterministic: the same DNA must give the same result.
- **A constraint that returns NaN or infinity** counts as infeasible under the feasibility rules and ranks below every individual with a finite violation. The fitness written for it is finite (it is scored as 1.0 more than the largest finite violation in the population), so fitness-proportionate selection, statistics and checkpoints keep working. With a penalty strategy and no rules, an individual whose total violation is NaN gets no penalty at all.
- **The Dynamic penalty is priced when an individual is scored.** An individual keeps the penalty of the generation in which it was scored, and generation 0 gives a factor of 0, so individuals of the initial population carry no Dynamic penalty. Use a different strategy, or the feasibility rules, if that matters for your problem.
- **Local search** ignores the feasibility rules. It sees the fitness penalised by the penalty strategy only.
- **Baldwinian local search with the Adaptive penalty**: the individual keeps its DNA, so it also keeps the penalty of that DNA. The fitness stored for it is the raw objective of the refined solution plus the penalty of its own violation on the current coefficient. An infeasible individual therefore stays penalised even when local search found a feasible solution next to it, and the fitness stays consistent when the coefficient moves. It can be worse than before the search, when the operator gave up objective value to repair a violation. With any other penalty strategy, or with the feasibility rules on, the individual stores the penalised fitness of the refined solution, as in 3.1.
- **The hall of fame** keeps the fitness an entry had when it was added. It is not re-priced when the Adaptive coefficient moves.

## Resuming a constrained run

A checkpoint does not record the constraint settings, so the engine cannot tell how the saved fitness was priced. With constraint functions set, whatever the strategy and also with the feasibility rules, the engine therefore evaluates every loaded individual and the best so far once. This costs the population size plus one fitness evaluations (fewer with a fitness cache). It then scores them once with the settings of the resumed run.

This makes it safe to:

- add constraints to a checkpoint of an unconstrained run, and
- change the penalty strategy or the feasibility rules between the saved run and the resumed one.

The same happens when `run()` is called again on the same `Ga`.

Without `with_fitness_fn` and without a batch evaluator, the engine calls `calculate_fitness()` on each individual, which works for chromosome types that compute their own fitness. A built-in chromosome type needs `with_fitness_fn` on a resume, because a checkpoint cannot store the function: without it the loaded individuals evaluate to 0.0, like their offspring.

- The Adaptive coefficient starts again at `initial_coefficient` on a resume. On a second `run()` it keeps the value reached in the first one. Its window starts anew in both cases.
- The Dynamic penalty counts generations from the start of each run, so the loaded individuals are priced as in generation 1.
- A gain learned by Baldwinian local search is lost for the loaded individuals, because their fitness is calculated again.
- Without constraint functions a resume keeps the saved fitness and makes no extra evaluation.

## See Also

- [Error Handling](error.md) — GaError enum variants for constraint configuration errors
- [Hall of Fame](hall_of_fame.md) — Elite solution archive
- [Niching](niching.md) — Fitness sharing together with constraints
- [docs.rs/genetic_algorithms::constraints](https://docs.rs/genetic_algorithms/latest/genetic_algorithms/constraints/index.html) — Module API reference
- [constrained_g1 example](https://github.com/leimbernon/rust_genetic_algorithms/tree/main/examples/constrained_g1.rs)
