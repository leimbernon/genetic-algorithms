# SMS-EMOA

> S-Metric Selection Evolutionary Multi-Objective Algorithm — a steady-state (mu+1) MOEA using hypervolume contribution for selection.

## Description

SMS-EMOA (Beume, Naujoks & Emmerich 2007) is a **steady-state** (mu+1) multi-objective evolutionary algorithm that uses **hypervolume contribution** to decide which individual is removed each generation. At each step, one offspring is created via selection + crossover + mutation, then the individual with the smallest contribution to the hypervolume of the worst non-dominated front is removed.

Per generation, SMS-EMOA:
1. Create one offspring via binary tournament + crossover + mutation.
2. Evaluate offspring objectives.
3. Merge offspring into the population (mu+1).
4. Non-dominated sort the population.
5. Identify the **worst front** (highest rank).
6. For each member of the worst front, compute **hypervolume contribution** — the reduction in hypervolume that removing that individual would cause.
7. Remove the individual with the smallest hypervolume contribution (back to mu individuals).

The hypervolume indicator simultaneously captures **convergence** (closer to the true Pareto front implies larger hypervolume) and **diversity** (well-spread solutions produce larger hypervolume), making SMS-EMOA a powerful unified approach.

## When to Use

- **Problem type:** Multi-objective
- **Number of objectives:** 2 or more. The cost of a generation grows quickly with each further objective, see the key weakness
- **Variable type:** Continuous (real-valued), binary
- **Key strength:** Hypervolume-based selection naturally balances convergence and diversity without requiring additional diversity preservation mechanisms.
- **Key weakness:** One offspring per generation, so a run needs many generations. The result depends on the reference point. The exact hypervolume costs O(n^(d-1) log n) for n points and d objectives, so the time grows quickly with the number of objectives and with the population. For more than 4 or 5 objectives use [NSGA-III](nsga3.md) or [MOEA/D](moead.md).

## Quick Reference

### Mandatory Parameters

| Parameter | Type | Default | Description |
|-----------|------|---------|-------------|
| `num_objectives` | `usize` | `2` | Number of objectives (2 or more). |
| `population_size` | `usize` | `100` | Population size (>= 2). |
| `max_generations` | `usize` | `250` | Maximum generations, which is the number of offspring. |
| `init_fn` | `Fn` | — | Chromosome initialization function. |
| `U` | `VectorFitness` | — | A chromosome that computes the objectives. |

### Optional Parameters

| Parameter | Type | Default | Description |
|-----------|------|---------|-------------|
| `objective_directions` | `Vec<ObjectiveDirection>` | All `Minimize` | Per-objective Min/Max. |
| `hypervolume_reference_point` | `Option<Vec<f64>>` | `None` (auto-computed) | Reference point for HV calculation. |
| `ga_config` | `GaConfiguration` | `Default` | Crossover, mutation, chromosome length and seed. |
| `with_observer` | `Arc<dyn SmsEmoaObserver<U>>` | none | Lifecycle observer. |

## Example

```rust
use genetic_algorithms::sms_emoa::configuration::SmsEmoaConfiguration;

let sms_config = SmsEmoaConfiguration::new()
    .with_num_objectives(2)
    .with_population_size(100)
    .with_max_generations(10_000) // one offspring each
    .with_hypervolume_reference_point(vec![1.1, 11.0]);
```

Pass it to `SmsEmoaGa::new(sms_config, ga_config)`, then call `with_initialization_fn`, `build` and `run`. The objectives come from the chromosome: [A complete run](multi_objective.md#a-complete-run) shows the whole program, and [sms_emoa_zdt1.rs](../examples/sms_emoa_zdt1.rs) one with this engine.

## Configuration Tips

- If `hypervolume_reference_point` is not set, it is auto-computed from the initial population as the worst value of each objective plus a margin of 1.0. For better control, set it to a point that is worse than all the solutions you want to keep.
- SMS-EMOA produces one offspring per generation, so `max_generations` is the number of fitness evaluations after the initial population. The default of 250 is low: use at least 50 times the population size.
- Every generation computes the hypervolume of the worst front once, and once more without each of its points, so the time grows quickly with the number of objectives and with the population (see [hypervolume](multi_objective.md#hypervolume)). For more than 4 or 5 objectives use [NSGA-III](nsga3.md) or [MOEA/D](moead.md).
- A solution that is worse than the reference point in any objective contributes nothing and is the first to be removed. Write the reference point in the units of the objectives, also with `Maximize`.

## When to Choose This vs IBEA

| Factor | SMS-EMOA | IBEA |
|--------|----------|------|
| Selection | Hypervolume contribution | I_eps+ indicator fitness |
| Indicator | Hypervolume (S-metric) | Additive epsilon (dominance shift) |
| Reference point | Required (auto or explicit) | Not needed |
| Objectives | 2+ (cost grows quickly with each one) | 2+ (pairwise O(N^2)) |
| Environmental selection | One removal per generation (steady-state) | Iterative removal + recalculation |
| Diversity | Implicit via hypervolume | Implicit via indicator |

## References

- Beume, N., Naujoks, B., & Emmerich, M. (2007). SMS-EMOA: Multiobjective selection based on dominated hypervolume. _European Journal of Operational Research_, 181(3), 1653-1669.

## See Also

- [IBEA](ibea.md) — Indicator-based alternative without reference point
- [NSGA-II](engines.md#nsga2gau--nsga-ii) — Fast Pareto ranking alternative
- [Multi-Objective Concepts](multi_objective.md) — Shared MO primitives and quality indicators
- [Engines Overview](engines.md) — Full engine decision matrix
- [docs.rs/genetic_algorithms::sms_emoa](https://docs.rs/genetic_algorithms/latest/genetic_algorithms/sms_emoa/index.html) — Module API reference
