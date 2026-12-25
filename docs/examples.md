# Examples

> Programs in `examples/` that you can run.

```sh
cargo run --release --example rastrigin
```

Each file starts with a description of the problem and the operators it uses.

## Single-objective GA

| Example | Shows |
|---------|-------|
| [`onemax_binary`](../examples/onemax_binary.rs) | Maximise the number of `true` bits: the simplest program |
| [`knapsack_binary`](../examples/knapsack_binary.rs) | Binary chromosome with a weight limit |
| [`feature_selection`](../examples/feature_selection.rs) | Binary chromosome with the adaptive GA |
| [`nqueens_range`](../examples/nqueens_range.rs) | N-Queens with `Range<i32>` genes |
| [`job_scheduling`](../examples/job_scheduling.rs) | A permutation problem |
| [`rastrigin`](../examples/rastrigin.rs) | Continuous minimisation with many local minima; `--plot` draws the fitness |
| [`niching`](../examples/niching.rs) | Fitness sharing on a multimodal function |
| [`onemax_extension`](../examples/onemax_extension.rs) | An extension strategy when the diversity drops |
| [`constrained_g1`](../examples/constrained_g1.rs) | Constraints with a penalty |
| [`hall_of_fame_demo`](../examples/hall_of_fame_demo.rs) | The archive of the best solutions |
| [`aos_demo`](../examples/aos_demo.rs) | Choose the crossover while the run goes on |
| [`surrogate_rastrigin`](../examples/surrogate_rastrigin.rs) | Discard candidates with a cheap model |

## Local search

| Example | Shows |
|---------|-------|
| [`memetic_rastrigin`](../examples/memetic_rastrigin.rs) | Built-in hill climbing |
| [`memetic_nqueens`](../examples/memetic_nqueens.rs) | An operator of your own |
| [`tsp_local_search`](../examples/tsp_local_search.rs) | Permutation operators and the 2-opt delta hook |

## Other engines

| Example | Shows |
|---------|-------|
| [`island_model`](../examples/island_model.rs) | `IslandGa` with migration |
| [`de_rastrigin`](../examples/de_rastrigin.rs) | Differential Evolution (L-SHADE) |
| [`cma_es_rastrigin`](../examples/cma_es_rastrigin.rs) | CMA-ES |
| [`ipop_rastrigin`](../examples/ipop_rastrigin.rs) | CMA-ES with restarts |
| [`pso_rastrigin`](../examples/pso_rastrigin.rs) | Particle swarm |
| [`eda_trap`](../examples/eda_trap.rs) | UMDA on a deceptive function |
| [`scatter_search`](../examples/scatter_search.rs) | Scatter search with local search |
| [`cellular_ga`](../examples/cellular_ga.rs) | Cellular GA |
| [`alps`](../examples/alps.rs) | Age layers |
| [`gp_symbolic_regression`](../examples/gp_symbolic_regression.rs) | Genetic programming with `MathNode` |
| [`gp_symbolic_regression_f32`](../examples/gp_symbolic_regression_f32.rs) | Genetic programming with `MathNode32` |

## Multi-objective

| Example | Shows |
|---------|-------|
| [`nsga2_zdt1`](../examples/nsga2_zdt1.rs) | NSGA-II, 2 objectives |
| [`nsga3_dtlz2`](../examples/nsga3_dtlz2.rs) | NSGA-III, 3 objectives |
| [`moead_dtlz2`](../examples/moead_dtlz2.rs) | MOEA/D, 3 objectives |
| [`spea2_zdt1`](../examples/spea2_zdt1.rs) | SPEA2, 2 objectives |
| [`sms_emoa_zdt1`](../examples/sms_emoa_zdt1.rs) | SMS-EMOA, 2 objectives; needs `--features benchmarks` |
| [`ibea_zdt1`](../examples/ibea_zdt1.rs) | IBEA, 2 objectives; needs `--features benchmarks` |

## Options

- `--plot` saves a chart in `rastrigin` and in the multi-objective examples. It needs the `visualization` feature:

  ```sh
  cargo run --example nsga2_zdt1 --features visualization -- --plot
  ```

- Most examples write log messages. Set `RUST_LOG=info` or `RUST_LOG=debug` to see them.

## Not covered by an example

- Variable-length chromosomes: see [Chromosomes](chromosomes.md) and [`tests/test_variable_length.rs`](../tests/test_variable_length.rs).
- Genetic programming with nodes of your own: see [Genetic Programming](gp.md) and [`tests/gp.rs`](../tests/gp.rs).

## Related

- [Getting Started](getting-started.md)
- [Engines](engines.md)
- [Configuration](configuration.md)
