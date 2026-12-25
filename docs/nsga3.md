# NSGA-III

> Reference-point based Non-dominated Sorting Genetic Algorithm for many-objective optimization (3+ objectives).

## Description

NSGA-III (Deb & Jain 2014) extends NSGA-II for **many-objective** optimization by replacing crowding distance with **reference-point association** on the unit hyperplane. This solves the diversity-collapse problem that NSGA-II suffers at higher objective counts.

Reference points are auto-generated via the **Das-Dennis simplex lattice** with subdivision count `p`, or user-supplied as a custom set. The number of auto-generated points is `C(p + M - 1, M - 1)` where M is the number of objectives.

Per generation, NSGA-III:
1. **Non-dominated sort** the parent population (for tournament ranks).
2. **Create offspring** via binary tournament + crossover + mutation.
3. **Merge** parent + offspring (size 2N).
4. **Non-dominated sort** the combined population.
5. **Environmental selection:**
   a. Take all fronts that fit entirely into the next population.
   b. **Normalise** onto the unit hyperplane (translate by ideal, scale by ASF-derived intercepts).
   c. **Associate** each individual to its nearest reference point (perpendicular distance).
   d. **Niche preservation** — pick from under-populated niches, preferring the closest candidate.

## When to Use

- **Problem type:** Many-objective (3+ objectives)
- **Number of objectives:** 3+
- **Variable type:** Continuous (real-valued), binary
- **Key strength:** Maintains diversity at 3-15+ objectives where crowding distance collapses. Reference points distribute solutions evenly across the entire Pareto front.
- **Key weakness:** Reference point generation assumes the ideal and nadir are known/computable. Degenerate cases need epsilon clamping. The normalisation step (ASF-based intercepts) is O(M*|St|).

## Quick Reference

### Mandatory Parameters

| Parameter | Type | Default | Description |
|-----------|------|---------|-------------|
| `num_objectives` | `usize` | `3` | Number of objectives (>= 3 typical). |
| `population_size` | `usize` | `100` | Population size (>= 2). |
| `max_generations` | `usize` | `200` | Maximum generations. |
| `init_fn` | `Fn` | — | Chromosome initialization function. |
| `U` | `VectorFitness` | — | A chromosome that computes the objectives. |

### Optional Parameters

| Parameter | Type | Default | Description |
|-----------|------|---------|-------------|
| `objective_directions` | `Vec<ObjectiveDirection>` | All `Minimize` | Per-objective Min/Max. |
| `ga_config` | `GaConfiguration` | `Default` | Crossover, mutation, chromosome length and seed. |
| `with_observer` | `Arc<dyn Nsga3Observer<U>>` | none | Lifecycle observer. |

### Reference Points

Reference points are **mandatory** — configure either via:
- `with_reference_points_auto(p)` — Das-Dennis lattice with `p` divisions per objective. Typical `p = 12` for 3 objectives (91 points).
- `with_reference_points(points)` — custom `Vec<Vec<f64>>`. Each point must be non-negative and sum to approximately 1.0.

## Example

```rust
use genetic_algorithms::nsga3::configuration::Nsga3Configuration;

let nsga3_config = Nsga3Configuration::new()
    .with_num_objectives(3)
    .with_population_size(91)
    .with_max_generations(300)
    .with_reference_points_auto(12); // 91 points
```

Pass it to `Nsga3Ga::new(nsga3_config, ga_config)`, then call `with_initialization_fn`, `build` and `run`. The objectives come from the chromosome: [A complete run](multi_objective.md#a-complete-run) shows the whole program, and [nsga3_dtlz2.rs](../examples/nsga3_dtlz2.rs) one with this engine.

## Configuration Tips

- Population size should roughly match the number of reference points. For Das-Dennis with 3 objectives and `p = 12`, you get 91 points, so set pop_size around 91.
- For 5+ objectives, decrease `p` to keep the reference-set size manageable (e.g., `p = 6` for 5 objectives yields 252 points).
- Binary tournament in NSGA-III uses rank only (no crowding distance). Ties are broken randomly.
- The paper uses SBX crossover and polynomial mutation. See [What the engines share](multi_objective.md#a-complete-run) for the operators that work with your chromosome.

## When to Choose This vs MOEA/D

| Factor | NSGA-III | MOEA/D |
|--------|----------|--------|
| Mechanism | Reference-point niche preservation | Weight-vector decomposition |
| Objectives | 3+ (many-objective) | 2+ |
| Selection | Non-dominated sort + niche preservation | Scalarization + neighborhood |
| Speed | Normalize + associate per generation | Sub-problem iteration per generation |
| Pareto front | Uniform reference coverage | Even coverage depends on weight distribution |
| Parallelism | Batch offspring per generation | Sequential sub-problem iteration |

## References

- Deb, K., & Jain, H. (2014). An evolutionary many-objective optimization algorithm using reference-point-based nondominated sorting approach, part I: solving problems with box constraints. _IEEE Trans. on Evolutionary Computation_, 18(4), 577-601.

## See Also

- [MOEA/D](moead.md) — Decomposition-based alternative for 2+ objectives
- [NSGA-II](engines.md#nsga2gau--nsga-ii) — Baseline for 2 objectives
- [Multi-Objective Concepts](multi_objective.md) — Shared MO primitives and quality indicators
- [Engines Overview](engines.md) — Full engine decision matrix
- [docs.rs/genetic_algorithms::nsga3](https://docs.rs/genetic_algorithms/latest/genetic_algorithms/nsga3/index.html) — Module API reference
