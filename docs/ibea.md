# IBEA

> Indicator-Based Evolutionary Algorithm — uses the I_epsilon+ binary indicator with exponential fitness scaling.

## Description

IBEA (Zitzler & Kunzli 2004) is a multi-objective evolutionary algorithm that uses a **pairwise indicator function** (the additive epsilon indicator I_eps+) to assign fitness values, eliminating the need for Pareto dominance ranking or diversity metrics like crowding distance.

**Indicator fitness:**
- `I_eps+(a, b)` = minimum additive shift needed for `b` to dominate `a`. A positive value means `a` is better; 0.0 means `a` is dominated by or equal to `b`.
- Fitness `F(x) = sum_{y != x} -exp(-I_eps+(y, x) / c)` where `c` is the maximum absolute indicator value (adaptive scaling). **Higher fitness = better** — a positive I_eps+ (x is worse than y) reduces x's fitness.

Per generation, IBEA:
1. Compute the pairwise I_eps+ indicator matrix for the population.
2. Compute indicator-based fitness for each individual.
3. **Environmental selection:** iteratively remove the individual with the lowest indicator fitness, recalculating fitnesses after each removal, until the population reaches the target size.
4. Create offspring via binary tournament + crossover + mutation.
5. Merge offspring into the population.
6. Trim population back to pop_size to prevent unbounded growth.

IBEA does **not** require a reference point (unlike SMS-EMOA) and works with any binary quality indicator that can be paired with the exponential scaling scheme.

## When to Use

- **Problem type:** Multi-objective (2+ objectives)
- **Number of objectives:** 2+
- **Variable type:** Continuous, binary, permutation, or `List<T>`
- **Key strength:** No reference point needed. Flexible indicator framework — the I_eps+ indicator captures dominance relationships without expensive hypervolume computation.
- **Key weakness:** O(N^2) pairwise indicator computation per generation. Environmental selection iteratively removes one at a time and recalculates; each removal updates the fitness of the rest in O(N).

## Quick Reference

### Mandatory Parameters

| Parameter | Type | Default | Description |
|-----------|------|---------|-------------|
| `num_objectives` | `usize` | `2` | Number of objectives (>= 2). |
| `population_size` | `usize` | `100` | Population size (>= 2). |
| `max_generations` | `usize` | `250` | Maximum generations. |
| `init_fn` | `Fn` | — | Chromosome initialization function. |
| `U` | `VectorFitness` | — | A chromosome that computes the objectives. |

### Optional Parameters

| Parameter | Type | Default | Description |
|-----------|------|---------|-------------|
| `objective_directions` | `Vec<ObjectiveDirection>` | All `Minimize` | Per-objective Min/Max. |
| `ga_config` | `GaConfiguration` | `Default` | Crossover, mutation, chromosome length and seed. |
| `with_observer` | `Arc<dyn IbeaObserver<U>>` | none | Lifecycle observer. |

## Example

```rust
use genetic_algorithms::ibea::configuration::IbeaConfiguration;

let ibea_config = IbeaConfiguration::new()
    .with_num_objectives(2)
    .with_population_size(100)
    .with_max_generations(250);
```

Pass it to `IbeaGa::new(ibea_config, ga_config)`, then call `with_initialization_fn`, `build` and `run`. The objectives come from the chromosome: [A complete run](multi_objective.md#a-complete-run) shows the whole program, and [ibea_zdt1.rs](../examples/ibea_zdt1.rs) one with this engine.

## Configuration Tips

- IBEA's O(N^2) fitness computation is the main bottleneck. For large populations (> 200), consider using SMS-EMOA or NSGA-II instead.
- The iterative environmental selection removes one individual at a time and recalculates all fitnesses — this is the dominant cost. The algorithm removes enough to accommodate the incoming offspring.
- Unlike SMS-EMOA, IBEA does not require a reference point, making it easier to configure for arbitrary problems.

## When to Choose This vs SMS-EMOA

| Factor | IBEA | SMS-EMOA |
|--------|------|----------|
| Indicator | I_eps+ (additive epsilon) | Hypervolume (S-metric) |
| Reference point | Not needed | Required |
| Objectives | 2+ (pairwise O(N^2)) | 2 |
| Cost per generation | O(K*N) after the O(N^2) matrix | O(F^2 log F) for a front of F |
| Selection mode | Batch offspring | Steady-state (mu+1, one offspring) |
| Diversity mechanism | Implicit via indicator fitness | Implicit via hypervolume |

## References

- Zitzler, E., & Kunzli, S. (2004). Indicator-based selection in multiobjective search. _Parallel Problem Solving from Nature - PPSN VIII_, LNCS 3242, 832-842.

## See Also

- [SMS-EMOA](sms_emoa.md) — Hypervolume-based alternative with reference point
- [NSGA-II](engines.md#nsga2gau--nsga-ii) — Fast Pareto ranking alternative
- [Multi-Objective Concepts](multi_objective.md) — Shared MO primitives and quality indicators
- [Engines Overview](engines.md) — Full engine decision matrix
- [docs.rs/genetic_algorithms::ibea](https://docs.rs/genetic_algorithms/latest/genetic_algorithms/ibea/index.html) — Module API reference
