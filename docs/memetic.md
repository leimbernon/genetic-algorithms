# Memetic Algorithms

> Local search integration with GA — combines global evolutionary exploration with local refinement.

## Overview

Memetic algorithms (also called hybrid or cultural GAs) embed a local search step into the GA loop. After offspring are created via crossover and mutation, a local search operator refines promising individuals before they enter the survivor pool. This hybrid approach combines the global exploration of evolutionary search with the local exploitation of hill-climbing, annealing or gradient-based methods.

The library provides:
- An object-safe `ChromosomeLocalSearch<U>` trait for defining custom local search strategies.
- Built-in operators: `HillClimbingConfig` for `Range<f64>` / `Range<f32>`, and `PermutationHillClimbing` and `SimulatedAnnealing` for permutation chromosomes (`UniqueChromosome`).
- An optional O(1) delta-evaluation hook (`MoveDelta`) for permutation operators, for objectives such as tour length where a move can be priced without re-evaluating the whole solution.
- Application strategies to control when and how local search is applied.
- Two modes: **Lamarckian** (offspring replaced with improved version) and **Baldwinian** (fitness updated, DNA preserved).
- Deterministic per-call RNG streams for reproducibility across thread counts.

## Choosing an operator

| Chromosome | Operator | How to register |
|------------|----------|-----------------|
| `Range<f64>`, `Range<f32>` | `HillClimbing` (random perturbation) | `with_local_search(LocalSearch::HillClimbing)` |
| `UniqueChromosome<T>` | `PermutationHillClimbing` | `with_local_search(LocalSearch::PermutationHillClimbing(cfg))`, or the struct through `with_local_search_operator` |
| `UniqueChromosome<T>` | `SimulatedAnnealing` | `with_local_search(LocalSearch::SimulatedAnnealing(cfg))`, or the struct through `with_local_search_operator` |
| anything | your own operator | `with_local_search_operator(Arc::new(op))` |

Rules of thumb for permutation problems (TSP, scheduling, assignment):

- **`PermutationHillClimbing`** is the simple default. It never accepts a worse move, so it converges to a local optimum quickly. It pays one full fitness evaluation per move unless you attach a delta hook.
- **`SimulatedAnnealing`** accepts worse moves with a probability that falls as it cools, so it can leave local optima. Its budget is fixed by `max_iterations`, and with a delta hook most proposals cost a delta call instead of a full evaluation.
- Both only reorder genes, so the result is always a valid permutation of the input.

## Key Concepts

### The `ChromosomeLocalSearch<U>` Trait

Defined in `genetic_algorithms::traits::operators`:

Its method `improve(&self, individual, fitness_fn, ctx) -> Result<usize, GaError>` receives:

- `individual`: the chromosome to refine (DNA can be mutated in place)
- `fitness_fn`: the penalised fitness function (already includes constraint penalties if configured); evaluates candidate DNA
- `ctx`: per-call context carrying deterministic RNG, generation index, optional deadline, and `ProblemSolving` direction

A second method, `requires_permutation()`, defaults to `false`, so a custom operator is not type-checked. An operator that returns `true` is rejected by `Ga::build()` on a chromosome that is not permutation-encoded (see [The `build()` guard](#the-build-guard)). The built-in permutation operators return `true`.

`improve` returns the number of improvements made (accepted iterations). A result worse than the input is reverted by the engine.

### The `LocalSearchContext`

Per-call context handed to the operator. Constructed by the engine for each call.

Public fields: `rng` (the random numbers of this call), `generation`, `deadline` and `problem_solving`.

Helpers:
- `ctx.is_better(candidate, current)` — true if candidate is strictly better per `ProblemSolving`
- `ctx.expired()` — true if the global deadline has passed
- `ctx.penalties_active()` — true when constraint functions and a penalty strategy are configured. The `fitness_fn` is then penalised, so a delta hook (which knows only the raw objective) must not be used. The built-in permutation operators check this themselves.
- `ctx.count_delta_evaluations(n)` — records `n` delta-hook calls that returned a value. A custom operator that has its own cheap evaluation can report it here; the total lands in `LocalSearchStats.delta_evaluations`.

### `HillClimbingConfig`

Built-in random hill climbing for `Range<f64>` and `Range<f32>` chromosomes.

| Parameter       | Type   | Default | Description |
|-----------------|--------|---------|-------------|
| `step_size`     | `f64`  | `0.1`   | Perturbation magnitude per iteration. |
| `max_iterations`| `usize`| `20`    | Maximum iterations per application. |

Bounds are taken from the gene's `ranges[0]`. Works on `Range<f64>` and `Range<f32>`; other types are rejected at `build()`.

### `LocalSearchMode`

| Variant | Description |
|---------|-------------|
| `Lamarckian` | Improved DNA and fitness replace the original. Genetic changes are inherited by offspring. |
| `Baldwinian` | Only fitness is updated; original DNA is preserved. Learning affects selection but not inheritance. With an Adaptive constraint penalty the individual learns the refined raw objective and keeps the penalty of its own DNA (see [Constraints](constraints.md#things-to-know)). |

### `LocalSearchApplicationStrategy`

Controls which offspring receive local search:

| Variant | Description |
|---------|-------------|
| `AllOffspring` | Apply local search to every offspring. |
| `BestN { n }` | Apply to the top `n` offspring by fitness. |
| `Probabilistic { probability }` | Apply with probability `p` to each offspring. |
| `EveryNGenerations { interval }` | Apply only every `interval` generations. |

The enum variants carry named fields (`BestN { n }`, `Probabilistic { probability }`, `EveryNGenerations { interval }`).

## Permutation local search

### Moves and neighbourhoods

Permutation operators explore reorder-only moves, described by `PermutationMove`. The index semantics are a published contract: delta hooks decode these variants, so they never change. Every index is `< dna.len()`.

| Move | Meaning | Inverse |
|------|---------|---------|
| `Swap(i, j)`, `i < j` | exchanges the genes at `i` and `j` | itself |
| `Insert(from, to)`, `from != to` | removes the gene at `from` and re-inserts it so it ends at index `to`; the genes between shift by one | `Insert(to, from)` |
| `Reverse(i, j)`, `i < j` | reverses `dna[i..=j]` (inclusive); this is a 2-opt move on a tour | itself |

`PermutationNeighbourhood` selects the move family:

| Variant | Moves | Count |
|---------|-------|-------|
| `Swap` | pair exchange | `n(n-1)/2` |
| `Insertion` | remove and reinsert | `n(n-1)` |
| `TwoOpt` (default) | segment reversal, needs `n >= 3` | `n(n-1)/2` |
| `Mixed` | hill climbing: variable-neighbourhood descent Swap, then Insertion, then TwoOpt, restarting at Swap after every accepted move. Simulated annealing: a uniformly random move type per proposal | — |

### `PermutationHillClimbing`

Register it with `with_local_search(LocalSearch::PermutationHillClimbing(config))`.

| Field | Default | Meaning |
|-------|---------|---------|
| `neighbourhood` | `TwoOpt` | which moves are explored |
| `acceptance` | `FirstImprovement` | how a move is accepted |
| `max_iterations` | `1000` | moves evaluated before the search stops |
| `max_no_improve` | `500` | consecutive non-improving moves before the search stops |

- `FirstImprovement` applies the first strictly improving move of a randomised scan and keeps scanning from the new state.
- `BestImprovement { sample_size }` evaluates a whole pass and applies the best strictly improving move. With `sample_size: Some(k)` a pass evaluates `k` random moves drawn with replacement, so "no improving move" means a *sampled* local optimum. `None` evaluates the whole neighbourhood.
- `max_iterations` counts **moves evaluated**: every neighbour tried counts once, accepted or not. The search also stops at a true local optimum, after `max_no_improve` consecutive non-improving moves, and when the run deadline passes.
- **Never worsens:** a move is accepted only when it is finite and strictly better in the problem direction, so the result is never worse than the input and its stored fitness equals `fitness_fn(dna)`.
- `sample_size: Some(0)` and `max_no_improve: 0` are rejected by `validate()` (use `usize::MAX` to disable `max_no_improve`).

The defaults (`max_iterations` 1000, `max_no_improve` 500) are the cheapest configuration within 1 % of the best mean tour length in a TSP sweep.

### `SimulatedAnnealing`

Register it with `with_local_search(LocalSearch::SimulatedAnnealing(config))`.

| Field | Default | Meaning |
|-------|---------|---------|
| `neighbourhood` | `TwoOpt` | which moves are proposed (`Mixed` draws a random move type per proposal) |
| `max_iterations` | `1000` | annealing proposals (calibration samples are extra) |
| `initial_temperature` | `None` | `None` auto-calibrates `T0`; `Some(t)` fixes it |
| `target_acceptance` | `0.3` | probability of accepting an average uphill loss at `T0` |
| `calibration_samples` | `30` | moves sampled to estimate the mean uphill loss |
| `final_temperature_ratio` | `0.01` | `T_end / T0`, used to derive the cooling rate |
| `cooling_rate` | `None` | `None` derives the rate from the budget; `Some(a)` overrides |

**Acceptance.** A move that improves the fitness is always accepted. A worse move, with direction-corrected gain `gain < 0`, is accepted with probability `exp(gain / T)`. The temperature cools geometrically, `T <- alpha * T`.

**Calibrating `T0`.** With `initial_temperature: None` the operator samples up to `calibration_samples` random moves from the starting solution, keeps the uphill losses and sets

```text
T0 = mean_loss / -ln(target_acceptance)
```

so an average loss is accepted with probability `target_acceptance` at the start. This is scale-free: the same configuration works whether the fitness is in the units or in the millions. When no sampled move is uphill (a flat start) the fallback is `T0 = 1e-3 * max(|fitness|, 1)`.

**Cooling.** With `cooling_rate: None`

```text
alpha = final_temperature_ratio ^ (1 / max_iterations)
```

so the schedule ends at `T0 * final_temperature_ratio` exactly at the end of the budget.

**Best so far.** The walk accepts worse moves, but the operator returns the best solution it saw, so the result is never worse than the input.

**Defaults.** `target_acceptance` is 0.3. A 5-seed TSP sweep over 0.3, 0.4 and 0.5 gave the best mean tour length on a random 50-city instance at 0.3, and 0.3 sits inside the usual 0.3 to 0.5 literature range. The sample is small, so treat it as a starting point: the sweep is reproducible with `cargo test --release --test test_engines tsp_parameter_sweep -- --ignored --nocapture`.

**Evaluations.** `max_iterations` counts proposals only. Calibration samples and a baseline evaluation of a non-finite stored fitness are extra evaluations; they appear in `LocalSearchStats.evaluations` but do not count against `max_iterations`.

`validate()` rejects `target_acceptance`, `final_temperature_ratio` and `cooling_rate` outside `(0, 1)`, a non-finite or non-positive `initial_temperature`, and `calibration_samples == 0` when `initial_temperature` is `None`.

## The delta hook (`MoveDelta`)

For some objectives a move can be priced without re-evaluating the whole solution. The classic case is the tour length of a TSP, where reversing a segment changes only two edges. The `MoveDelta<G>` trait lets you tell the operator that cost:

Its only method is `delta(&self, dna: &[G], mv: PermutationMove) -> Option<f64>`.

A closure `Fn(&[G], PermutationMove) -> Option<f64> + Send + Sync` implements it through a blanket impl.

**Contract**

- `dna` is the **current** DNA, before the move is applied. Move semantics are exactly the ones in the table above (`Swap`, `Insert`, `Reverse`).
- Return `Some(new_fitness - old_fitness)`, in the same units and with the same sign as the fitness function. The operator applies the `Minimization` / `Maximization` direction itself, so the hook never reasons about it.
- Return `None` to say "evaluate this move fully": the operator applies the move and calls the fitness function. A hook can answer for `Reverse` and return `None` for `Swap` and `Insert`.
- **Penalties bypass the hook.** The hook knows only the raw objective. While `ctx.penalties_active()` is `true` the fitness function is penalised, so the hook is never called and every move is fully evaluated.
- **Final re-evaluation.** After any call that used the hook, the operator evaluates the final DNA once with the fitness function, stores that value, and restores the start DNA when the result is not strictly better than the start. A wrong hook therefore costs search quality, never a stale or worse stored fitness.
- A `NaN` or infinite delta is never accepted.
- A panicking hook propagates like a panicking fitness function.

**Counting.** Only calls that return `Some` are counted, in `LocalSearchStats.delta_evaluations`. A `None` is followed by a full evaluation counted in `LocalSearchStats.evaluations`, so a move is never counted twice.

**Example: 2-opt on a TSP tour.** Reversing `dna[i..=j]` removes the edges `(a, b)` and `(c, d)` and adds `(a, c)` and `(b, d)`, where `a` precedes `i`, `b = dna[i]`, `c = dna[j]` and `d` follows `j` (indices wrap around the cyclic tour):

```rust
use genetic_algorithms::chromosomes::{ChromosomeLength, UniqueChromosome};
use genetic_algorithms::ga::Ga;
use genetic_algorithms::genotypes::UniqueGenotype;
use genetic_algorithms::initializers::unique_random_initialization;
use genetic_algorithms::operations::{
    Crossover, Mutation, PermutationMove, SimulatedAnnealing, SimulatedAnnealingConfig,
};
use genetic_algorithms::traits::{ConfigurationT, CrossoverConfig, MutationConfig, StoppingConfig};
use std::sync::Arc;

type Matrix = Arc<Vec<Vec<f64>>>;

fn reverse_delta(
    dist: Matrix,
) -> impl Fn(&[UniqueGenotype<i32>], PermutationMove) -> Option<f64> + Send + Sync {
    move |dna, mv| match mv {
        PermutationMove::Reverse(i, j) => {
            let n = dna.len();
            if i == 0 && j == n - 1 {
                // Reversing the whole tour gives the same cycle.
                return Some(0.0);
            }
            let a = dna[(i + n - 1) % n].value as usize;
            let b = dna[i].value as usize;
            let c = dna[j].value as usize;
            let d = dna[(j + 1) % n].value as usize;
            Some(dist[a][c] + dist[b][d] - dist[a][b] - dist[c][d])
        }
        _ => None,
    }
}

// Twelve cities on a line, so the best tour goes there and back: 22.
let dist: Matrix = Arc::new(
    (0..12).map(|a: i32| (0..12).map(|b| f64::from((a - b).abs())).collect()).collect(),
);
let annealing = SimulatedAnnealing::new(SimulatedAnnealingConfig::default())
    .with_delta(Arc::new(reverse_delta(dist.clone())));

let mut ga = Ga::<UniqueChromosome<i32>>::new()
    .with_chromosome_length(ChromosomeLength::Fixed(12))
    .with_population_size(20)
    .with_max_generations(20)
    .with_initialization_fn(|_, _| unique_random_initialization(&(0..12).collect::<Vec<i32>>()))
    .with_fitness_fn(move |tour: &[UniqueGenotype<i32>]| {
        (0..tour.len())
            .map(|i| dist[tour[i].value as usize][tour[(i + 1) % tour.len()].value as usize])
            .sum()
    })
    .with_crossover_method(Crossover::Order)
    .with_mutation_method(Mutation::Inversion)
    .with_local_search_operator(Arc::new(annealing))
    .build()
    .unwrap();
println!("best tour {}", ga.run().unwrap().best_chromosome.fitness);
```

The whole-tour case `Reverse(0, n - 1)` is special-cased: the reversed tour is the same cycle, so the delta is exactly `0.0`, and the four-edge formula would otherwise name the same edges twice.

**Attaching it.** The hook is only available on the struct form of the operator, registered through `with_local_search_operator`, as above. The `LocalSearch` enum variants cannot carry it.

`PermutationHillClimbing::with_delta` works the same way.

## Enum variants vs structs

`LocalSearch::PermutationHillClimbing(cfg)` and `LocalSearch::SimulatedAnnealing(cfg)` are the quickest way to switch the operator on, but they carry no hook. For a delta hook, build the struct (`PermutationHillClimbing::new(cfg)` or `SimulatedAnnealing::new(cfg)`), call `.with_delta(...)` and register it with `with_local_search_operator`. A registered operator takes precedence over the `LocalSearch` enum.

The enum variants only run inside `Ga` (or through `ChromosomeLocalSearch::improve` with a `LocalSearchContext`). The legacy `LocalSearchOperator::improve` path returns `GaError::LocalSearchError` for them.

## The `build()` guard

`Ga::build()` rejects a permutation operator on a chromosome that is not permutation-encoded, with `GaError::ConfigurationError`:

- The `LocalSearch::PermutationHillClimbing` and `LocalSearch::SimulatedAnnealing` variants are checked against `OperatorCompat::is_permutation_encoding()` of the chromosome type. `UniqueChromosome` reports `true`; `Range<T>`, `Binary` and the other built-in types report `false`.
- A struct registered with `with_local_search_operator` is checked when its `requires_permutation()` is `true` (both built-in permutation operators return `true`). A custom operator keeps the default `false` and is not type-checked.
- `MultiUniqueChromosome` is not supported: moves would cross group boundaries. Write your own operator for it.

## Builder order

`with_local_search_configuration` replaces the **whole** `LocalSearchConfiguration`, including its `method`. Call it **before** `with_local_search`, or the method you set is overwritten by the default:

```rust
use genetic_algorithms::configuration::LocalSearchConfiguration;
use genetic_algorithms::chromosomes::UniqueChromosome;
use genetic_algorithms::ga::Ga;
use genetic_algorithms::operations::{
    LocalSearch, LocalSearchApplicationStrategy, PermutationHillClimbingConfig,
};
use genetic_algorithms::traits::{ConfigurationT, LocalSearchConfig};

let ga = Ga::<UniqueChromosome<i32>>::new()
    .with_local_search_configuration(LocalSearchConfiguration {
        application_strategy: LocalSearchApplicationStrategy::BestN { n: 10 },
        ..Default::default()
    })
    .with_local_search(LocalSearch::PermutationHillClimbing(
        PermutationHillClimbingConfig::default(),
    ));
```

`with_local_search_operator` is independent of this order.

## Writing Your Own Operator

Implement `ChromosomeLocalSearch<U>` for your type and register it with `Ga::with_local_search_operator`. A custom operator takes precedence over the built-in `LocalSearch` enum.

```rust
use genetic_algorithms::chromosomes::Binary;
use genetic_algorithms::error::GaError;
use genetic_algorithms::ga::Ga;
use genetic_algorithms::operations::LocalSearchContext;
use genetic_algorithms::traits::{
    ChromosomeLocalSearch, ChromosomeT, ConfigurationT, LinearChromosome,
};
use rand::Rng;
use std::sync::Arc;

/// Flips one bit at a time and keeps the change when it helps.
struct FlipOneBit {
    tries: usize,
}

impl ChromosomeLocalSearch<Binary> for FlipOneBit {
    fn improve(
        &self,
        individual: &mut Binary,
        fitness_fn: &(dyn Fn(&[<Binary as ChromosomeT>::Gene]) -> f64 + Sync),
        ctx: &mut LocalSearchContext<'_>,
    ) -> Result<usize, GaError> {
        let mut improvements = 0;
        for _ in 0..self.tries {
            if ctx.expired() {
                break;
            }
            let i = ctx.rng.random_range(0..individual.dna().len());
            individual.dna_mut()[i].value ^= true;
            let fitness = fitness_fn(individual.dna());
            if ctx.is_better(fitness, individual.fitness()) {
                individual.set_fitness(fitness);
                improvements += 1;
            } else {
                individual.dna_mut()[i].value ^= true;
            }
        }
        Ok(improvements)
    }
}

let ga = Ga::<Binary>::new().with_local_search_operator(Arc::new(FlipOneBit { tries: 10 }));
```

**Operator Contract:**
- Store the fitness that matches the DNA (checked in debug builds; a non-deterministic fitness function trips the check)
- Use only `ctx.rng` for randomness — never `make_rng()` or thread-local RNGs
- Poll `ctx.expired()` in long loops; return current count if deadline reached
- A worse or non-finite result is reverted by the engine
- An error stops the GA run with `GaError` after restoring the affected individual
- Panics propagate and stop the run

See [`examples/memetic_nqueens.rs`](https://github.com/leimbernon/rust_genetic_algorithms/tree/main/examples/memetic_nqueens.rs) for a complete N-Queens example with a min-conflicts swap operator.

## Statistics

When local search is configured, `GenerationStats.local_search` is `Some(LocalSearchStats)` (`None` when disabled; zeroed when configured but skipped, for example off-cycle with `EveryNGenerations`).

| Field | Meaning |
|-------|---------|
| `applied` | offspring candidates that received local search this generation |
| `improved` | candidates whose fitness **strictly** improved (a candidate left unchanged or equal is not counted) |
| `improvements` | total accepted improvements across all candidates |
| `best_delta` | best fitness gain observed, positive for improvement in either direction |
| `evaluations` | full fitness calls made by local search, including calls made by a custom operator through the provided function |
| `delta_evaluations` | delta-hook calls that returned a value; **not** included in `evaluations` |
| `elapsed` | wall-clock milliseconds spent in local search (always 0 on wasm32) |

`GaObserver::on_local_search(&LocalSearchStats)` receives the same struct, and `LogObserver`, `TracingObserver` and `MetricsObserver` report it. Run an example with `RUST_LOG=debug` to see the per-generation local-search lines from `LogObserver`.

## Good to Know

- **Penalised fitness**: When a penalty strategy is configured, the `fitness_fn` handed to the operator already returns penalised fitness. The engine does not penalise the result again, and delta hooks are bypassed.
- **FeasibilityRules ignored**: `ConstraintHandling::FeasibilityRules` does not affect local search.
- **Reproducibility**: The local search step is reproducible for any thread count (per-call RNG keyed by seed, generation, candidate index), and so is a whole seeded `Ga` run: with `with_rng_seed` it gives the same result at any rayon thread count. The guarantee also holds for seeded `IslandGa`, `Nsga2Ga` and `IslandNsga2Ga` runs (see [RNG Seed](configuration.md#rng-seed-reproducibility)). User code that starts its own rayon work inside a local search operator and draws from `make_rng()` there is not covered; use `ctx.rng`.
- **Deadline**: No new local search calls start after `with_max_duration_secs`; on wasm32 there is no deadline and `elapsed` stays 0.
- **FixedFitness**: The fitness closest to the target is better. A context built by hand without `with_fitness_target` has no target and prefers the lower fitness.
- **Lexicase**: Under `run_lexicase`, an operator must update per-case scores itself.
- **Fitness function required**: Local search needs `with_fitness_fn`; it does not work with a batch evaluator alone.

## Usage Example

```rust
use genetic_algorithms::chromosomes::{ChromosomeLength, Range};
use genetic_algorithms::configuration::LocalSearchConfiguration;
use genetic_algorithms::ga::Ga;
use genetic_algorithms::genotypes::Range as Gene;
use genetic_algorithms::initializers::range_random_initialization;
use genetic_algorithms::operations::{
    GaussianParams, HillClimbingConfig, LocalSearch, LocalSearchApplicationStrategy,
    LocalSearchMode, Mutation,
};
use genetic_algorithms::traits::{
    ConfigurationT, LocalSearchConfig, MutationConfig, StoppingConfig,
};

let alleles = vec![Gene::new(0, vec![(-5.12, 5.12)], 0.0_f64)];

let mut ga = Ga::<Range<f64>>::new()
    .with_chromosome_length(ChromosomeLength::Fixed(5))
    .with_population_size(100)
    .with_max_generations(100)
    .with_initialization_fn(move |n, _| range_random_initialization(n, Some(&alleles)))
    .with_fitness_fn(|dna: &[Gene<f64>]| -> f64 {
        dna.iter()
            .map(|g| 10.0 + g.value.powi(2) - 10.0 * (2.0 * std::f64::consts::PI * g.value).cos())
            .sum()
    })
    .with_mutation_method(Mutation::Gaussian(GaussianParams { sigma: Some(0.1) }))
    .with_local_search_configuration(LocalSearchConfiguration {
        method: LocalSearch::HillClimbing,
        hill_climbing: HillClimbingConfig { step_size: 0.05, max_iterations: 20 },
        application_strategy: LocalSearchApplicationStrategy::BestN { n: 5 },
        mode: LocalSearchMode::Lamarckian,
    })
    .build()
    .unwrap();
println!("best fitness {}", ga.run().unwrap().best_chromosome.fitness);
```

## Worked example: TSP with a 2-opt delta hook

[`examples/tsp_local_search.rs`](https://github.com/leimbernon/rust_genetic_algorithms/tree/main/examples/tsp_local_search.rs) runs three GAs with identical settings and the same number of generations on 40 cities placed on a circle, whose optimal tour (the regular polygon, `n * 2 * sin(pi / n)`) is known exactly:

1. a plain GA,
2. a memetic GA with `LocalSearch::PermutationHillClimbing`,
3. a memetic GA with `SimulatedAnnealing` and the 2-opt `reverse_delta` hook above.

```sh
cargo run --example tsp_local_search --release
RUST_LOG=debug cargo run --example tsp_local_search --release
```

Design choices, in the order the example makes them:

- **`UniqueChromosome<i32>`.** A tour is a permutation of the city ids and the type guarantees each city appears exactly once. A `Range<i32>` chromosome could not, and the permutation operators would be rejected at `build()`.
- **Order crossover (OX).** It copies a slice of one parent and fills the rest in the other parent's order, so relative city order is kept and the child is always a valid permutation.
- **Inversion mutation.** Reversing a random segment is a random 2-opt move.
- **A callback** prints the best tour length and the gap to the optimum every 10 generations.
- **A final table** lists, per variant: best tour, gap, full fitness evaluations (counted with a wrapper around the fitness function), the part of those made by local search, and delta evaluations.

**The comparison is at equal generations, not at equal evaluations.** The memetic variants spend far more work per generation, so reading "memetic wins" off the table without the evaluation columns would be misleading. One reference run (seed 42, release, default rayon pool; any thread count prints the same):

| variant | best tour | gap | full evaluations | of which local search | delta evaluations |
|---------|-----------|-----|------------------|-----------------------|-------------------|
| plain GA | 22.1723 | 253.25 % | 3 660 | 0 | 0 |
| memetic HC | 6.2767 | 0.00 % | 2 902 389 | 2 898 729 | 0 |
| memetic SA + 2-opt delta | 6.9005 | 9.94 % | 7 260 | 3 600 | 3 708 000 |

Hill climbing without a hook pays for each move with a full evaluation, so on this instance it used about 790 times the evaluations of the plain GA. Simulated annealing with the hook needed only 3 600 extra full evaluations (the one verifying call after each of the 3 600 applications) and moved its work to about 3.7 million cheap delta calls. Whether a delta call is cheaper than a full evaluation depends on your objective: for a tour length it is O(1) against O(n).

The library has no TSP-specific code. The distance matrix, tour length and delta hook all live in the example.

## Performance Considerations

- Local search runs in parallel with the `parallel` feature (uses `par_iter` for offspring refinement).
- Hill climbing does one evaluation per iteration per selected individual. For `max_iterations=20` applied to `BestN(5)`, each local search cycle costs ~100 extra fitness evaluations.
- `PermutationHillClimbing` on a whole population (`AllOffspring`) can cost millions of evaluations (see the table above). Use a `BestN` or `Probabilistic` application strategy, a smaller `max_iterations`, or `BestImprovement { sample_size: Some(k) }` to bound the cost.
- A delta hook (`MoveDelta`) is the largest lever when your objective allows O(1) move pricing, and it only pays on moves it answers: return `None` for the rest.
- The evaluation count includes fitness calls made by a custom operator through the provided fitness function. Delta calls are counted separately.
- Benchmark: `cargo bench --bench local_search` compares the plain GA, memetic hill climbing and memetic simulated annealing with a 2-opt delta hook on a 30-city circle and a 50-city random instance.

## See Also

- [Operations Overview](operations.md) — All operator categories including local search
- [docs.rs/genetic_algorithms::operations::local_search](https://docs.rs/genetic_algorithms/latest/genetic_algorithms/operations/local_search/index.html) — Module API reference
- [memetic_rastrigin example](https://github.com/leimbernon/rust_genetic_algorithms/tree/main/examples/memetic_rastrigin.rs)
- [memetic_nqueens example](https://github.com/leimbernon/rust_genetic_algorithms/tree/main/examples/memetic_nqueens.rs)
- [tsp_local_search example](https://github.com/leimbernon/rust_genetic_algorithms/tree/main/examples/tsp_local_search.rs)
