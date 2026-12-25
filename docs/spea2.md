# SPEA2

> Strength Pareto Evolutionary Algorithm 2 — an archive-based multi-objective EA with k-nearest neighbour density estimation.

## Description

SPEA2 (Zitzler, Laumanns & Thiele 2001) is a multi-objective evolutionary algorithm that maintains a **fixed-size external archive** of non-dominated solutions alongside the main population.

Fitness assignment combines two components:
- **Raw strength** `R(i)` — sum of strength values of all individuals that dominate `i`, where `strength(j) = count(j dominates all others)`.
- **Density** `D(i)` — estimated via k-nearest-neighbour distance in objective space: `D(i) = 1 / (sigma_k + 2)`, where `k = floor(sqrt(N))` and `sigma_k` is the distance to the k-th nearest neighbour.

**Final fitness** `F(i) = R(i) + D(i)` — lower is better.

Per generation, SPEA2:
1. Compute fitness on the combined population + archive set.
2. **Environmental selection:** copy all non-dominated solutions (fitness < 1.0) to the new archive. If under capacity, fill with best-dominated by fitness. If over capacity, truncate via iterative nearest-neighbour Euclidean removal.
3. **Binary tournament** from the archive — create new offspring population via crossover + mutation.
4. Replace the population with the offspring. The archive persists across generations.

## When to Use

- **Problem type:** Multi-objective (2+ objectives)
- **Number of objectives:** 2+
- **Variable type:** Continuous, binary, permutation, or `List<T>`
- **Key strength:** The external archive preserves non-dominated solutions even if the population loses them. The k-NN density provides fine-grained diversity preservation.
- **Key weakness:** The fitness computation is O(N^2) per generation (pairwise domination checks). Archive truncation via iterative nearest-neighbour removal is also O(N^2). Slower than NSGA-II for large populations.

## Quick Reference

### Mandatory Parameters

| Parameter | Type | Default | Description |
|-----------|------|---------|-------------|
| `num_objectives` | `usize` | `2` | Number of objectives. |
| `population_size` | `usize` | `100` | Main population size (>= 2). |
| `archive_size` | `usize` | `100` | External archive size (<= pop_size). |
| `max_generations` | `usize` | `250` | Maximum generations. |
| `init_fn` | `Fn` | — | Chromosome initialization function. |
| `U` | `VectorFitness` | — | A chromosome that computes the objectives. |

### Optional Parameters

| Parameter | Type | Default | Description |
|-----------|------|---------|-------------|
| `objective_directions` | `Vec<ObjectiveDirection>` | All `Minimize` | Per-objective Min/Max. |
| `ga_config` | `GaConfiguration` | `Default` | Crossover, mutation, chromosome length and seed. |
| `with_observer` | `Arc<dyn Spea2Observer<U>>` | none | Lifecycle observer. |

## Example

```rust
use genetic_algorithms::spea2::configuration::Spea2Configuration;

let spea2_config = Spea2Configuration::new()
    .with_num_objectives(2)
    .with_population_size(100)
    .with_archive_size(100)
    .with_max_generations(250);
```

Pass it to `Spea2Ga::new(spea2_config, ga_config)`, then call `with_initialization_fn`, `build` and `run`. The objectives come from the chromosome: [A complete run](multi_objective.md#a-complete-run) shows the whole program, and [spea2_zdt1.rs](../examples/spea2_zdt1.rs) one with this engine.

## Configuration Tips

- `archive_size` must be <= `population_size`. The canonical SPEA2 uses `archive_size = population_size`. Smaller archives converge faster but may lose diversity.
- SPEA2 works well with moderate population sizes (50-200). The O(N^2) fitness computation becomes noticeable beyond typical sizes.
- The archive truncation uses lexicographic nearest-neighbour removal, which preserves boundary points (they have the largest distances).
- For many-objective problems (3+ objectives), consider NSGA-III or MOEA/D instead, as SPEA2's density estimation degrades with higher-dimensional objective spaces.

## When to Choose This vs NSGA-II

| Factor | SPEA2 | NSGA-II |
|--------|-------|---------|
| Archive | External fixed-size archive | None (elitism from sorting) |
| Diversity | k-NN density estimation | Crowding distance |
| Fitness cost | O(N^2) domination + O(N^2) NN | O(M*N^2) sort + O(N log N) crowding |
| Archive quality | Preserves non-dominated across generations | Best front from combined set |
| Parameter | `archive_size` added | Simpler configuration |
| Front quality | Better for irregular fronts | Better for regular fronts |

## References

- Zitzler, E., Laumanns, M., & Thiele, L. (2001). SPEA2: Improving the strength Pareto evolutionary algorithm. _TIK-Report 103_, ETH Zurich.

## See Also

- [NSGA-II](engines.md#nsga2gau--nsga-ii) — Fast Pareto ranking alternative
- [Multi-Objective Concepts](multi_objective.md) — Shared MO primitives and quality indicators
- [Engines Overview](engines.md) — Full engine decision matrix
- [docs.rs/genetic_algorithms::spea2](https://docs.rs/genetic_algorithms/latest/genetic_algorithms/spea2/index.html) — Module API reference
