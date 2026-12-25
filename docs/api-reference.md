# API Reference

> Map of the public modules and types of `genetic_algorithms`, with links to the guide of each one.

Signatures, trait bounds and per-method documentation live in the rustdoc, which is generated from
the code: [docs.rs/genetic_algorithms](https://docs.rs/genetic_algorithms), or
`cargo doc --no-deps --open` in a checkout. This page says what exists and where to read about it.

## Prelude

`use genetic_algorithms::prelude::*;` brings in every engine, the configuration struct of the
single-objective engines, the core and configuration traits (`ConfigurationT`, `SelectionConfig`,
`StoppingConfig`, …), the operator enums, `ChromosomeLength`, `ProblemSolving`, `GaError`,
`GaObserver` and `NoopObserver`. Chromosome, gene and initializer types are not in it, because their
names overlap (`chromosomes::Range`, `genotypes::Range`).

## Usage

### Minimise with integer ranges

```rust
use genetic_algorithms::chromosomes::Range as RangeChromosome;
use genetic_algorithms::genotypes::Range as RangeGene;
use genetic_algorithms::initializers::range_random_initialization;
use genetic_algorithms::prelude::*;

const N: usize = 8;

let alleles = vec![RangeGene::new(0, vec![(0, N as i32 - 1)], 0)];
let init_alleles = alleles.clone();

let mut ga: Ga<RangeChromosome<i32>> = Ga::new()
    .with_chromosome_length(ChromosomeLength::Fixed(N))
    .with_population_size(100)
    .with_alleles(alleles)
    .with_initialization_fn(move |genes, _| range_random_initialization(genes, Some(&init_alleles)))
    .with_fitness_fn(|dna: &[RangeGene<i32>]| dna.iter().map(|gene| gene.value() as f64).sum())
    .with_selection_method(Selection::Tournament)
    .with_crossover_method(Crossover::Uniform)
    .with_mutation_method(Mutation::Swap)
    .with_survivor_method(Survivor::Fitness)
    .with_problem_solving(ProblemSolving::Minimization)
    .with_max_generations(50)
    .build()
    .expect("valid configuration");

let population = ga.run().expect("run");
println!("best fitness: {}", population.best_chromosome.fitness());
```

### Maximise with binary genes

```rust
use genetic_algorithms::chromosomes::Binary;
use genetic_algorithms::genotypes::Binary as BinaryGene;
use genetic_algorithms::initializers::binary_random_initialization;
use genetic_algorithms::prelude::*;

let mut ga: Ga<Binary> = Ga::new()
    .with_chromosome_length(ChromosomeLength::Fixed(32))
    .with_population_size(100)
    .with_initialization_fn(binary_random_initialization)
    .with_fitness_fn(|dna: &[BinaryGene]| dna.iter().filter(|gene| gene.value()).count() as f64)
    .with_selection_method(Selection::RouletteWheel)
    .with_crossover_method(Crossover::MultiPoint)
    .with_crossover_number_of_points(2)
    .with_mutation_method(Mutation::BitFlip)
    .with_survivor_method(Survivor::Fitness)
    .with_problem_solving(ProblemSolving::Maximization)
    .with_max_generations(100)
    .with_fitness_target(32.0)
    .build()
    .expect("valid configuration");

ga.run().expect("run");
println!("stopped by {:?}", ga.termination_cause);
```

## Modules

| Module | Main items | Guide |
|--------|------------|-------|
| `traits` | `GeneT`, `ChromosomeT`, `LinearChromosome`, `ConfigurationT` and its sub-traits, `VectorFitness`, `RealGene`, `OperatorCompat`, `RealValuedMutation`, `SelfAdaptive`, `Strategy`, operator traits | [traits.md](traits.md) |
| `chromosomes` | `Binary`, `Range<T>`, `ListChromosome<T>`, `UniqueChromosome<T>`, `MultiUniqueChromosome<T>`, `MultiRangeChromosome<T>`, `ChromosomeLength` | [chromosomes.md](chromosomes.md) |
| `genotypes` | `Binary`, `Range<T>`, `List<T>`, `UniqueGenotype<T>`, `MultiRangeGenotype<T>` | [genotypes.md](genotypes.md) |
| `initializers` | `*_random_initialization` functions | [initializers.md](initializers.md) |
| `configuration` | `GaConfiguration`, `ProblemSolving`, `LocalSearchConfiguration` and the operator configuration structs | [configuration.md](configuration.md) |
| `operations` | `Selection`, `Crossover`, `Mutation`, `Survivor`, `Extension`, `LocalSearch`, `AlignmentStrategy` and the mutation parameter structs | [operations.md](operations.md) |
| `population` | `Population<U>` | [population.md](population.md) |
| `fitness` | `FitnessFnWrapper`, `BatchFitnessEvaluator`, `SurrogateModel`, the LRU `cache` | [fitness.md](fitness.md) |
| `stats` | `GenerationStats`, `LocalSearchStats` | [Statistics](#statistics) |
| `error` | `GaError` | [error.md](error.md) |
| `observer` | `GaObserver`, the engine observer traits, `CompositeObserver`, `LogObserver`, `TracingObserver`, `MetricsObserver` | [observer.md](observer.md) |
| `aos` | `AosStrategy`, `AosState` | [aos.md](aos.md) |
| `constraints` | `PenaltyStrategy`, `ConstraintHandling` | [constraints.md](constraints.md) |
| `extension` | `ExtensionConfiguration` | [operators/extension.md](operators/extension.md) |
| `niching` | `NichingConfiguration`, distances, fitness sharing | [niching.md](niching.md) |
| `hall_of_fame` | `HallOfFame`, `HallOfFameConfig`, `DistanceMetric` | [hall_of_fame.md](hall_of_fame.md) |
| `multi_objective` | `ObjectiveDirection`, `RunOutcome`, Pareto types, quality `indicators`, reference points | [multi_objective.md](multi_objective.md) |
| `validators` | Configuration checks | [validators.md](validators.md) |
| `rng` | `set_seed`, `make_rng`, `make_rng_stream` | [RNG Seed](configuration.md#rng-seed-reproducibility) |
| `checkpoint` | `Checkpoint`, `save_checkpoint`, `load_checkpoint` (feature `serde`) | [Checkpointing](configuration.md#checkpointing-saveprogressconfiguration) |
| `visualization` | `plot_*` functions (feature `visualization`) | rustdoc |
| `benchmarks` | Sphere, Rastrigin, Ackley, ZDT and DTLZ functions (feature `benchmarks`) | [benchmarks.md](benchmarks.md) |

## Engines

Every engine module is a direct child of the crate root, such as `genetic_algorithms::nsga2`.

| Module | Engine | `run()` returns | Guide |
|--------|--------|-----------------|-------|
| `ga` | `Ga<U>` | `Result<&Population<U>, GaError>` | [getting-started.md](getting-started.md) |
| `island` | `IslandGa<U>` | `Result<U, GaError>` | [engines.md](engines.md#islandgau--island-model) |
| `island::nsga2` | `IslandNsga2Ga<U>` | `Result<ParetoFront<U>, GaError>` | [engines.md](engines.md#nsga2gau--nsga-ii) |
| `nsga2` | `Nsga2Ga<U>` | `Result<ParetoFront<U>, GaError>` | [engines.md](engines.md#nsga2gau--nsga-ii) |
| `nsga3` | `Nsga3Ga<U>` | `Result<ParetoFront<U>, GaError>` | [nsga3.md](nsga3.md) |
| `moead` | `MoeaDGa<U>` | `Result<ParetoFront<U>, GaError>` | [moead.md](moead.md) |
| `spea2` | `Spea2Ga<U>` | `Result<ParetoFront<U>, GaError>` | [spea2.md](spea2.md) |
| `sms_emoa` | `SmsEmoaGa<U>` | `Result<ParetoFront<U>, GaError>` | [sms_emoa.md](sms_emoa.md) |
| `ibea` | `IbeaGa<U>` | `Result<ParetoFront<U>, GaError>` | [ibea.md](ibea.md) |
| `cma` | `CmaEngine<U>` | `Result<CmaResult<U>, GaError>` | [cma.md](cma.md) |
| `pso` | `PsoEngine<U>` | `Result<PsoResult<U>, GaError>` | [pso.md](pso.md) |
| `eda` | `EdaEngine<U>`, `EdaRealEngine<U>` | `Result<EdaResult<U>, GaError>` | [eda.md](eda.md) |
| `gp` | `GpGa<N>` | `Result<GpResult<N>, GaError>` | [gp.md](gp.md) |
| `de` | `DeEngine<U>` | `DeResult<U>` | [engines.md](engines.md#deengineu--differential-evolution) |
| `scatter` | `ScatterEngine<U>` | `ScatterResult<U>` | [engines.md](engines.md#scatterengineu--scatter-search) |
| `cellular` | `CellularEngine<U>` | `CellularResult<U>` | [engines.md](engines.md#cellularengineu--cellular-genetic-algorithm) |
| `alps` | `AlpsEngine<U>` | `AlpsResult<U>` | [engines.md](engines.md#alpsengineu--age-layered-population-structure) |
| `hill_climb` | `HillClimbEngine<U>` | `Result<(), GaError>`, then `best()` | rustdoc |
| `permutate` | `PermutateEngine<U>` | `Result<(), GaError>`, then `best()` | rustdoc |

`Ga`, `IslandGa`, `Nsga2Ga` and `IslandNsga2Ga` also have
`run_with_callback(callback, generations_to_callback)`, which can stop a run cooperatively. See
[engines.md](engines.md).

## Operators

### `Selection`

Enum for selection operators.

| Variant | Description |
|---------|-------------|
| `Random` | Equal probability for every individual |
| `RouletteWheel` | Fitness-proportionate selection |
| `StochasticUniversalSampling` | Roulette with evenly-spaced pointers |
| `Tournament` | Pairwise tournament competition |
| `Rank` | Probability proportional to rank |
| `Boltzmann` | Temperature-controlled selection pressure |
| `Truncation` | Only top portion eligible |
| `Clearing` | Niche winners — promotes diversity |
| `Lexicase` | Filters parents case by case; run it with `Ga::run_lexicase()` |
| `EpsilonLexicase` | Lexicase with a tolerance; run it with `Ga::run_lexicase()` |

### `AlignmentStrategy`

Alignment strategy used by `Crossover::VariableLength(strategy)` to reconcile parents with different DNA lengths.

| Variant | Description |
|---------|-------------|
| `Trim` | Truncate both parents to `min(len_a, len_b)` |
| `Pad` | Pad the shorter parent (from its own alleles) to `max(len_a, len_b)` |

### `Crossover`

Enum for crossover operators.

| Variant | Description |
|---------|-------------|
| `Uniform` | Each gene chosen from either parent |
| `SinglePoint` | One cut point, halves swapped |
| `MultiPoint` | N cut points, alternating segments swapped |
| `Order` | Permutation-preserving order crossover (OX) |
| `Pmx` | Partially Mapped Crossover for permutations |
| `Cycle` | Position-preserving cycle crossover |
| `Sbx` | Simulated Binary Crossover for `Range<T>` |
| `BlendAlpha` | BLX-α blending for `Range<T>` |
| `Arithmetic` | Weighted average for `Range<T>` |
| `EdgeRecombination` | Adjacency-preserving for TSP / permutations |
| `Clone` | Direct parent copy (mutation-only strategies) |
| `Rejuvenate` | Clone + age reset to zero |
| `VariableLength(AlignmentStrategy)` | Crossover for variable-length parents |
| `MultiGroupPmx` | PMX inside each group of a `MultiUniqueChromosome`; needs `Ga::with_chromosome_template`; the children equal the parents |
| `MultiGroupOx` | OX inside each group of a `MultiUniqueChromosome`; needs `Ga::with_chromosome_template` |
| `Undx { num_parents }` | Unimodal normal distribution crossover, 3+ parents (`Range<T>`) |
| `Spx { num_parents }` | Simplex crossover, 3+ parents (`Range<T>`) |
| `Pcx { num_parents }` | Parent-centric crossover, 3+ parents (`Range<T>`) |

### `Mutation`

Enum for mutation operators.

| Variant | Description |
|---------|-------------|
| `Swap` | Swap two random genes |
| `Scramble` | Shuffle a random subsequence |
| `Inversion` | Reverse a random subsequence |
| `Value` | Replace a gene with a random allele |
| `BitFlip` | Flip random bits (binary) |
| `Creep(CreepParams)` | Small uniform perturbation (`Range<T>`) |
| `Gaussian(GaussianParams)` | Normal-distribution perturbation (`Range<T>`) |
| `Polynomial(PolynomialParams)` | Polynomial mutation, NSGA-II style (`Range<T>`) |
| `NonUniform(NonUniformParams)` | Magnitude decreases over generations (`Range<T>`) |
| `PermutationInsert` | Move a gene to a different position (permutation) |
| `Insertion` | Grow chromosome by 1 gene (variable-length) |
| `Deletion` | Shrink chromosome by 1 gene (variable-length) |
| `Cauchy(CauchyParams)` | Heavy-tailed Cauchy perturbation (`Range<T>`) |
| `LevyFlight(LevyFlightParams)` | Lévy-stable distribution perturbation (`Range<T>`) |
| `Uniform` | Random gene reset to uniform value (`Range<T>`) |
| `ListValue` | Replace gene from finite allele set (`List<T>`) |
| `Differential(DifferentialParams)` | DE-style difference-vector mutation (`Range<T>`) |
| `SelfAdaptiveGaussian(SelfAdaptiveGaussianParams)` | Gaussian with a step size that evolves with each gene (`Range<T>`) |

Each parameter struct has `Option` fields and a `Default`, so `Mutation::Gaussian(Default::default())`
uses the built-in value.

### `Survivor`

Enum for survivor selection operators.

| Variant | Description |
|---------|-------------|
| `Fitness` | Keep top N by fitness |
| `Age` | Keep youngest N individuals |
| `MuPlusLambda` | (µ+λ): parents and offspring compete together |
| `MuCommaLambda` | (µ,λ): offspring replace the parents; the best parents fill any gap |
| `DeterministicCrowding` | Replace genetically similar individuals |

> Parsimony pressure is applied via `.with_length_penalty(coefficient)` and wraps any of the variants above.

### `Extension`

Enum for extension strategies (population diversity control).

| Variant              | Description                                                                    |
|----------------------|--------------------------------------------------------------------------------|
| `Noop`               | No extension — diversity drops are ignored (default).                         |
| `MassExtinction`     | Random cull to a survival rate, protecting elite individuals.                 |
| `MassGenesis`        | Trim to 2 best chromosomes, regrow population.                               |
| `MassDegeneration`   | Apply N mutation rounds to non-elite chromosomes.                             |
| `MassDeduplication`  | Remove duplicate chromosomes by gene id and value.                           |

## Statistics

`Ga::stats()` returns one `GenerationStats` per generation: `generation`, `best_fitness`,
`worst_fitness`, `avg_fitness`, `fitness_std_dev`, `population_size`, `diversity`,
`dynamic_mutation_probability`, `avg_node_count`, `cache_hits`, `cache_misses`,
`true_fitness_calls` and `local_search`. The optional ones are `None` when the feature behind them
is off.

## Related

- [index.md](index.md) — All guides
- [examples.md](examples.md) — End-to-end examples
- [Source: src/lib.rs](../src/lib.rs)
