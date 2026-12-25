# Adaptive Operator Selection (AOS)

> Dynamically selects crossover/mutation operators from a portfolio based on recent fitness-improvement credit.

## Overview

AOS chooses the operator of each couple from the rewards of the last ones. The GA may be configured with a portfolio of multiple operators (e.g., three crossover strategies and four mutation strategies), and AOS decides which one each couple uses.

Three strategies are available, each with different exploration-exploitation trade-offs:

- **Probability Matching (PM)**: Moves the probability of each operator towards its mean reward.
- **Adaptive Pursuit (AP)**: Like PM but more aggressive — pursues the current best arm with higher probability.
- **Multi-Armed Bandit (MAB)**: Uses UCB1 with epsilon-greedy exploration.

This module is pure data arithmetic — no `Instant`, no `rayon`, no `std::sync::Mutex`. It compiles for `wasm32-unknown-unknown`.

## Key Concepts

### AosStrategy

| Variant | Parameters | Description |
|---------|-----------|-------------|
| `ProbabilityMatching { alpha, learning_rate }` | alpha=0.8, learning_rate=0.3 (default) | Moves probabilities towards the rewards. `alpha` is the rate and `learning_rate` scales it: the step is `alpha * learning_rate`, `0.24` with the defaults. |
| `AdaptivePursuit { beta, c }` | beta=0.5, c=1.5 (default) | Pursues the best arm at the rate `beta`. Faster than PM. `c` scales it: the step is `min(beta * c, 1.0)`, `0.75` with the defaults. A step of `1.0` moves an arm exactly to its target. |
| `MultiArmedBandit { c, epsilon }` | c=1.0, epsilon=0.1 (default) | UCB1 with epsilon-greedy. Balances exploration via confidence bounds. |

Convenience constructors: `AosStrategy::pm_default()`, `AosStrategy::ap_default()`, `AosStrategy::mab_default()`.

> **Changed in 3.2.0.** Before 3.2.0 `learning_rate` and `c` were ignored: the step of PM was `alpha` and the step of AP was `beta`. From 3.2.0 on both are used, so seeded runs with a portfolio give other results once the exploration phase (half the reward window) is over. `pm_default()` is also the strategy of every portfolio that sets none, so those runs change too. Runs with `MultiArmedBandit` do not change. To get the old behaviour back, set `learning_rate = 1.0` for PM and `c = 1.0` for AP, for example `AosStrategy::ProbabilityMatching { alpha: 0.8, learning_rate: 1.0 }` and `AosStrategy::AdaptivePursuit { beta: 0.5, c: 1.0 }`.

### AosState

The runtime state machine for one operator portfolio:

| Method | Description |
|--------|-------------|
| `new(num_arms, strategy, window_size)` | Creates AOS state for `num_arms` operators. |
| `select_operator(&mut self, rng, generation)` | Selects an operator index from the portfolio. |
| `record_rewards(&mut self, &[(arm, reward)])` | Records the rewards of the arms that were used. |
| `update(&mut self)` | Computes the probabilities again. Call it after recording rewards. |
| `probabilities(&self)`, `selection_counts(&self)` | The current state, to inspect it. |

### Reward Model

The reward is the improvement of the first child over the first parent, divided by the best fitness of the population. It follows the direction of the problem, and it is negative when the child is worse. `aos::compute_normalized_reward` is the formula.

Rewards are stored in per-arm sliding window ring buffers of configurable size (`window_size`).

### Selection Process

1. **Exploration phase**: For the first `window_size / 2` generations, operators are selected uniformly at random (accumulating initial reward data).
2. **Steady-state phase**: After exploration, the strategy dispatches:
   - **PM/AP**: Roulette-wheel selection over arm probabilities.
   - **MAB**: Epsilon-greedy with UCB1 confidence bound.

## Usage Example

```rust
use genetic_algorithms::aos::AosStrategy;
use genetic_algorithms::chromosomes::{ChromosomeLength, Range};
use genetic_algorithms::ga::Ga;
use genetic_algorithms::genotypes::Range as Gene;
use genetic_algorithms::initializers::range_random_initialization;
use genetic_algorithms::operations::{Crossover, GaussianParams, Mutation};
use genetic_algorithms::traits::{ConfigurationT, StoppingConfig};

let alleles = vec![Gene::new(0, vec![(-5.12, 5.12)], 0.0_f64)];

let mut ga = Ga::<Range<f64>>::new()
    .with_chromosome_length(ChromosomeLength::Fixed(5))
    .with_population_size(100)
    .with_max_generations(200)
    .with_initialization_fn(move |n, _| range_random_initialization(n, Some(&alleles)))
    .with_fitness_fn(|dna: &[Gene<f64>]| dna.iter().map(|g| g.value * g.value).sum())
    // One of these is chosen for each couple.
    .with_crossover_portfolio(vec![
        Crossover::Uniform,
        Crossover::SinglePoint,
        Crossover::BlendAlpha,
    ])
    .with_mutation_portfolio(vec![
        Mutation::Swap,
        Mutation::Gaussian(GaussianParams { sigma: Some(0.1) }),
    ])
    .with_aos_strategy(AosStrategy::mab_default())
    .with_reward_window(30)
    .build()
    .unwrap();

println!("best fitness {}", ga.run().unwrap().best_chromosome.fitness);
```

## Configuration

| Builder method | Default | Description |
|----------------|---------|-------------|
| `with_crossover_portfolio(Vec<Crossover>)` | none | Replaces `with_crossover_method` |
| `with_mutation_portfolio(Vec<Mutation>)` | none | Replaces `with_mutation_method` |
| `with_aos_strategy(AosStrategy)` | `pm_default()` | How the operator is chosen |
| `with_reward_window(usize)` | `50` | Rewards kept for each operator |

You can set one portfolio or both. Only `Ga` uses them.

### In code of your own

```rust
use genetic_algorithms::aos::{AosState, AosStrategy};

let mut rng = rand::rng();
let mut aos = AosState::new(4, AosStrategy::pm_default(), 20);

for generation in 0..100 {
    let arm = aos.select_operator(&mut rng, generation);
    // Apply operator `arm` here and measure the improvement.
    let reward = if arm == 2 { 1.0 } else { 0.1 };
    aos.record_rewards(&[(arm, reward)]);
    aos.update();
}
assert_eq!(aos.total_selections(), 100);
```

## Performance Considerations

- All AOS operations are O(num_arms) — suitable for portfolios of up to ~20 operators.
- The module compiles for `wasm32-unknown-unknown` (no threading or time-dependency).
- Sliding window rewards use a ring buffer — O(1) per reward insertion.

## Reproducibility

Seeded `Ga` runs with AOS portfolios give the same result at any thread count. Operators are
chosen in couple order before the parallel crossover, and rewards are recorded in couple order
afterwards, so the bandit state does not depend on thread scheduling.

## See Also

- [Operations Overview](operations.md) — All operator categories and dispatch pattern
- [docs.rs/genetic_algorithms::aos](https://docs.rs/genetic_algorithms/latest/genetic_algorithms/aos/index.html) — Module API reference
- [aos_demo example](https://github.com/leimbernon/rust_genetic_algorithms/tree/main/examples/aos_demo.rs)
