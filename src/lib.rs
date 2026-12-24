//! # genetic_algorithms
//!
//! A modular, performant Rust library for evolutionary computation and metaheuristic optimization.
//! Provides 13 optimization engines, 50+ composable operators, a full lifecycle observer system,
//! and framework extensions — all generic over chromosome and gene types via traits.
//!
//! Published on [crates.io](https://crates.io/crates/genetic_algorithms) as `genetic_algorithms`.
//! API reference on [docs.rs](https://docs.rs/genetic_algorithms/latest/genetic_algorithms).
//!
//! ## Quick Start
//!
//! Minimize the Rastrigin function using 5-dimensional [`Range<f64>`](crate::genotypes::Range)
//! chromosomes with the standard [`Ga`](crate::ga::Ga) engine:
//!
//! ```rust,no_run
//! // no_run: full GA loop with 500 generations — too slow for doctest
//! use genetic_algorithms::chromosomes::Range as RangeChromosome;
//! use genetic_algorithms::configuration::ProblemSolving;
//! use genetic_algorithms::ga::Ga;
//! use genetic_algorithms::genotypes::Range as RangeGenotype;
//! use genetic_algorithms::initializers::range_random_initialization;
//! use genetic_algorithms::operations::{Crossover, GaussianParams, Mutation, Selection, Survivor};
//! use genetic_algorithms::traits::{ConfigurationT, CrossoverConfig, MutationConfig, SelectionConfig, StoppingConfig};
//! use genetic_algorithms::{ChromosomeLength, CompositeObserver, NoopObserver};
//! use std::sync::Arc;
//!
//! let fitness_fn = |dna: &[RangeGenotype<f64>]| -> f64 {
//!     let a = 10.0;
//!     let n = dna.len() as f64;
//!     a * n + dna.iter()
//!         .map(|g| g.value.powi(2) - a * (2.0 * std::f64::consts::PI * g.value).cos())
//!         .sum::<f64>()
//! };
//!
//! let alleles = vec![RangeGenotype::new(0, vec![(-5.12, 5.12)], 0.0_f64)];
//! let alleles_clone = alleles.clone();
//!
//! let mut ga: Ga<RangeChromosome<f64>> = Ga::new()
//!     .with_chromosome_length(ChromosomeLength::Fixed(5))
//!     .with_population_size(100)
//!     .with_initialization_fn(move |n, _| {
//!         range_random_initialization(n, Some(&alleles_clone))
//!     })
//!     .with_fitness_fn(fitness_fn)
//!     .with_selection_method(Selection::Tournament)
//!     .with_crossover_method(Crossover::Uniform)
//!     .with_mutation_method(Mutation::Gaussian(GaussianParams { sigma: None }))
//!     .with_survivor_method(Survivor::Fitness)
//!     .with_problem_solving(ProblemSolving::Minimization)
//!     .with_max_generations(500)
//!     .with_observer(Arc::new(CompositeObserver::new().register(Arc::new(NoopObserver))))
//!     .build()
//!     .expect("Invalid configuration");
//!
//! let population = ga.run().expect("GA run failed");
//! println!("Best fitness: {:.4}", population.best_chromosome.fitness);
//! ```
//!
//! ## Engines (13 total)
//!
//! This crate offers 13 optimization engines, each designed for specific problem types:
//!
//! | Engine | Module | Objectives | Problem Type | Key Strength |
//! |--------|--------|------------|--------------|--------------|
//! | [`Ga<U>`](crate::ga::Ga) | `ga` | Single | Continuous / Combinatorial | General-purpose evolutionary optimization |
//! | [`DeEngine<U>`](crate::de::DeEngine) | `de` | Single | Continuous | Fast convergence on real-valued problems via differential mutation |
//! | [`ScatterEngine<U>`](crate::scatter::ScatterEngine) | `scatter` | Single | Continuous / Combinatorial | Reference-set based diversification |
//! | [`CellularEngine<U>`](crate::cellular::CellularEngine) | `cellular` | Single | Continuous / Combinatorial | Spatial diversity via toroidal grid neighborhoods |
//! | [`AlpsEngine<U>`](crate::alps::AlpsEngine) | `alps` | Single | Continuous / Combinatorial | Age-layered population structure for sustained diversity |
//! | [`IslandGa<U>`](crate::island::IslandGa) | `island` | Single | Any | Parallel sub-populations with configurable migration topologies |
//! | [`GpGa<N>`](crate::gp::GpGa) | `gp` | Single | Symbolic / Tree-structured | Genetic Programming with tree chromosomes, bloat control, and standard GP operators |
//! | [`EdaEngine<U>`](crate::eda::EdaEngine) / [`EdaRealEngine<U>`](crate::eda::EdaRealEngine) | `eda` | Single | Binary / Continuous | UMDA probabilistic model — no crossover/mutation, learns distribution from selected parents |
//! | [`Nsga2Ga<U>`](crate::nsga2::Nsga2Ga) | `nsga2` | 2 | Continuous / Combinatorial | Fast Pareto ranking with crowding distance |
//! | [`Nsga3Ga<U>`](crate::nsga3::Nsga3Ga) | `nsga3` | 3+ | Continuous | Reference-point based niching for many-objective problems |
//! | [`MoeaDGa<U>`](crate::moead::MoeaDGa) | `moead` | 2+ | Continuous | Decomposition-based scalarization (Tchebycheff, PBI, weighted sum) |
//! | [`Spea2Ga<U>`](crate::spea2::Spea2Ga) | `spea2` | 2+ | Continuous / Combinatorial | Strength-Pareto archive with k-nearest density estimation |
//! | [`SmsEmoaGa<U>`](crate::sms_emoa::SmsEmoaGa) / [`IbeaGa<U>`](crate::ibea::IbeaGa) | `sms_emoa` / `ibea` | 2+ | Continuous | Hypervolume contribution / indicator-based selection |
//!
//! ### Single-Objective Engines
//!
//! - [`Ga<U>`](crate::ga::Ga) — Standard single-population GA. The general-purpose engine with full
//!   operator support (all selection, crossover, mutation, survivor strategies), adaptive GA mode,
//!   elitism, extension strategies, niching/fitness sharing, and checkpointing.
//! - [`DeEngine<U>`](crate::de::DeEngine) — Differential Evolution engine with 5 mutation strategies
//!   (rand/1, best/1, current-to-best/1, best/2, rand/2) and two adaptive variants (JADE, L-SHADE)
//!   with binomial and exponential crossover. Best for continuous, real-valued optimization.
//! - [`ScatterEngine<U>`](crate::scatter::ScatterEngine) — Scatter Search metaheuristic that maintains
//!   a diverse reference set, combines solutions via linear combination, and applies improvement
//!   methods. Strong on combinatorial optimization with rugged landscapes.
//! - [`CellularEngine<U>`](crate::cellular::CellularEngine) — Cellular GA that arranges the population
//!   on a 2D toroidal grid. Supports 4 neighborhood topologies (Von Neumann, Moore, Compact R2,
//!   Linear) and synchronous or asynchronous update. Preserves spatial diversity.
//! - [`AlpsEngine<U>`](crate::alps::AlpsEngine) — Age-Layered Population Structure that organizes
//!   individuals into age layers with 3 age schemes (Linear, Fibonacci, Polynomial). Enables
//!   cross-layer mating and periodic injection for sustained exploration.
//! - [`IslandGa<U>`](crate::island::IslandGa) — Island model GA that evolves multiple sub-populations
//!   in parallel with configurable migration topology (ring, fully connected, random), frequency,
//!   and migrant selection. Works with any chromosome type and can wrap [`Nsga2Ga`](crate::nsga2::Nsga2Ga).
//! - [`GpGa<N>`](crate::gp::GpGa) — Genetic Programming engine parameterized on a user-defined
//!   [`GpNode`](crate::gp::GpNode) primitive set. Evolves [`GpChromosome<N>`](crate::gp::GpChromosome)
//!   tree-structured individuals with subtree crossover, subtree/point/hoist mutation, and
//!   ramped-half-and-half initialization. Includes bloat control via hard depth and node-count
//!   limits. Built-in primitive sets: [`MathNode`](crate::gp::MathNode) (symbolic regression),
//!   [`BoolNode`](crate::gp::BoolNode) (classification trees).
//!
//! ### Multi-Objective Engines
//!
//! - [`Nsga2Ga<U>`](crate::nsga2::Nsga2Ga) — NSGA-II: fast non-dominated sorting with crowding
//!   distance for diversity. Efficient O(MN²) ranking. Standard choice for 2-objective problems.
//! - [`Nsga3Ga<U>`](crate::nsga3::Nsga3Ga) — NSGA-III: reference-point based selection using
//!   Das-Dennis weights and ASF-based normalization. Scales to 3+ objectives where crowding
//!   distance loses effectiveness. Supports 2 to 15+ objectives.
//! - [`MoeaDGa<U>`](crate::moead::MoeaDGa) — MOEA/D: decomposes multi-objective problems into
//!   scalar sub-problems using Tchebycheff, PBI, or weighted sum aggregation. Neighbor-based
//!   mating preserves convergence along the Pareto front.
//! - [`Spea2Ga<U>`](crate::spea2::Spea2Ga) — SPEA2: strength-Pareto approach with an external
//!   archive, k-nearest neighbor density estimation, and truncation mechanism. Effective on
//!   problems with irregular Pareto fronts.
//! - [`SmsEmoaGa<U>`](crate::sms_emoa::SmsEmoaGa) — SMS-EMOA: steady-state (mu+1) MOEA that
//!   selects the individual with the smallest hypervolume contribution for removal. Precise
//!   hypervolume-based convergence.
//! - [`IbeaGa<U>`](crate::ibea::IbeaGa) — IBEA: indicator-based MOEA using the I_epsilon+
//!   binary indicator with exponential fitness scaling. No diversity preservation mechanism
//!   required — the indicator implicitly balances convergence and diversity.
//!
//! ## Feature Flags
//!
//! | Flag | Description | Default |
//! |------|-------------|---------|
//! | `logging` | Enables `log` crate emission of events via `LogObserver`. Disable via `default-features = false` to shed `log` for minimal binary size (embedded / ultra-lean WASM). | **On** |
//! | `parallel` | Parallel fitness evaluation via rayon (default-on; disable via `default-features = false` to shed rayon + crossbeam dependencies for embedded / wasm-only builds). | **On** |
//! | `serde` | Serialization/deserialization for checkpoint save/load via `serde_json` | Off |
//! | `benchmarks` | Standard benchmark functions (Sphere, Rastrigin, Rosenbrock, ZDT, DTLZ) and multi-objective quality indicators | Off |
//! | `visualization` | PNG/SVG fitness plots, diversity charts, and histogram generation via `plotters` | Off |
//! | `observer-tracing` | Structured `tracing`-crate spans and events in the observer system | Off |
//! | `observer-metrics` | Per-generation metrics (gauges, counters, histograms) via the `metrics` facade | Off |
//!
//! ## Key Concepts
//!
//! ### Genotypes & Chromosomes
//!
//! The library separates the concept of a **gene** (a single atomic unit of information) from a
//! **chromosome** (a sequence of genes that represents a candidate solution). Genes implement
//! [`GeneT`](crate::traits::GeneT) and chromosomes implement
//! [`ChromosomeT`](crate::traits::ChromosomeT).
//!
//! Built-in gene types: [`Binary`](crate::genotypes::Binary) (boolean), [`Range<T>`](crate::genotypes::Range)
//! (bounded real/integer values), [`List<T>`](crate::genotypes::List) (finite symbolic alphabets).
//!
//! Built-in chromosome types: [`chromosomes::Binary`],
//! [`chromosomes::Range<T>`], [`chromosomes::ListChromosome<T>`],
//! [`gp::GpChromosome<N>`](crate::gp::GpChromosome) (tree chromosome for Genetic Programming).
//!
//! Chromosome length policy: [`chromosomes::ChromosomeLength`] — `Fixed(usize)` or
//! `Variable { min, max }` — controls whether `Mutation::Insertion` / `Mutation::Deletion`
//! are allowed and enforces length bounds.
//!
//! Custom chromosomes can be created by implementing [`ChromosomeT`](crate::traits::ChromosomeT).
//! For tree chromosomes, implement [`GpNode`](crate::gp::GpNode) instead.
//!
//! ### Configuration
//!
//! All engines use a fluent builder pattern via the
//! [`ConfigurationT`](crate::traits::ConfigurationT) trait. Each engine has its own configuration
//! struct ([`GaConfiguration`](crate::configuration::GaConfiguration),
//! [`DeConfiguration`](crate::de::DeConfiguration), etc.) with builder methods for limits, operators,
//! stopping criteria, and engine-specific parameters.
//!
//! See the [`configuration`] module for all shared configuration types.
//!
//! ### Operators
//!
//! Five operator categories are available, dispatched via enums with factory functions:
//!
//! - **Selection** ([`Selection`](crate::operations::Selection)): Random, RouletteWheel, SUS, Tournament,
//!   Rank, Boltzmann, Truncation, Clearing
//! - **Crossover** ([`Crossover`](crate::operations::Crossover)): Cycle, MultiPoint, Uniform, SinglePoint,
//!   Order (OX), PMX, SBX, BlendAlpha (BLX-alpha), Arithmetic, Edge Recombination, Clone, Rejuvenate,
//!   VariableLength([`AlignmentStrategy`](crate::operations::AlignmentStrategy))
//! - **Mutation** ([`Mutation`](crate::operations::Mutation)): Swap, Inversion, Scramble, Value, BitFlip,
//!   Creep, Gaussian, Polynomial, NonUniform, PermutationInsert, Insertion (variable-length grow),
//!   Deletion (variable-length shrink), Cauchy, LevyFlight, Uniform, ListValue, Differential
//! - **Survivor** ([`Survivor`](crate::operations::Survivor)): Fitness, Age, MuPlusLambda, MuCommaLambda,
//!   DeterministicCrowding
//! - **Extension** ([`Extension`](crate::operations::Extension)): Noop, MassExtinction, MassGenesis,
//!   MassDegeneration, MassDeduplication
//!
//! See the [`operations`] module for full documentation of each operator.
//!
//! ### Observer System
//!
//! The [`GaObserver<U>`] trait provides 11 lifecycle hooks that fire during engine
//! execution (selection, crossover, mutation, fitness evaluation, survivor selection, new best,
//! stagnation, extension trigger, generation end, run start/end). Built-in observers include
//! [`LogObserver`], [`CompositeObserver<U>`],
//! `MetricsObserver` (feature `observer-metrics`),
//! `TracingObserver` (feature `observer-tracing`),
//! and [`NoopObserver`]. Engine-specific sub-traits exist for
//! [`IslandGaObserver`], [`Nsga2Observer`],
//! [`Nsga3Observer`], [`Spea2Observer`],
//! [`MoeaDObserver`], [`SmsEmoaObserver`],
//! [`IbeaObserver`], [`CmaObserver`], [`PsoObserver`], and [`EdaObserver`].
//!
//! Zero overhead when no observer is attached (stored as `Option<Arc<dyn GaObserver<U>>>`).
//!
//! ### Constraints
//!
//! The [`ConstraintHandling`] system provides constraint enforcement
//! through penalty strategies ([`PenaltyStrategy`] — Static, Dynamic,
//! Adaptive, Death) and feasibility rules. See the [`constraints`] module.
//!
//! ### Hall of Fame
//!
//! The [`HallOfFame<U>`] archive stores elite solutions across generations,
//! with configurable capacity and optional diversity enforcement via
//! [`DistanceMetric`]. See the [`hall_of_fame`] module.
//!
//! ### Adaptive Operator Selection (AOS)
//!
//! The [`AosStrategy`] and [`AosState`] types implement
//! credit-assignment based operator selection. See the [`aos`] module.
//!
//! ### Initializers
//!
//! Population initialization functions in the [`initializers`] module:
//! `binary_random_initialization`, `range_random_initialization`,
//! `list_random_initialization`, `list_random_initialization_without_repetitions`,
//! `generic_random_initialization`, `generic_random_initialization_without_repetitions`.
//!
//! ## When to Use Which Engine
//!
//! | If your problem is... | Use this engine... | Because... |
//! |-----------------------|--------------------|------------|
//! | General single-objective, any variable type | [`Ga<U>`](crate::ga::Ga) | Full operator support, adaptive mode, niching, extensions |
//! | Continuous, real-valued, single-objective | [`DeEngine<U>`](crate::de::DeEngine) | 5 strategies + JADE/L-SHADE, fast convergence |
//! | Combinatorial with rugged landscape | [`ScatterEngine<U>`](crate::scatter::ScatterEngine) | Reference set diversification avoids local optima |
//! | Single-objective, needs spatial diversity | [`CellularEngine<U>`](crate::cellular::CellularEngine) | Grid-based neighborhoods preserve niche exploration |
//! | Single-objective, sustained exploration needed | [`AlpsEngine<U>`](crate::alps::AlpsEngine) | Age layers prevent premature convergence |
//! | Parallel / distributed single-objective | [`IslandGa<U>`](crate::island::IslandGa) | Independent sub-populations with periodic migration |
//! | Symbolic regression / program synthesis | [`GpGa<N>`](crate::gp::GpGa) | Tree chromosomes, standard GP operators, built-in bloat control |
//! | Binary / discrete, distribution estimation | [`EdaEngine<U>`](crate::eda::EdaEngine) | UMDA Bernoulli model; no crossover/mutation; effective on deceptive problems |
//! | Continuous, distribution estimation | [`EdaRealEngine<U>`](crate::eda::EdaRealEngine) | UMDA Gaussian model; estimates mean/std per gene; good for unimodal landscapes |
//! | Exactly 2 objectives | [`Nsga2Ga<U>`](crate::nsga2::Nsga2Ga) | Fast O(MN²) ranking, well-established baseline |
//! | 3+ objectives (many-objective) | [`Nsga3Ga<U>`](crate::nsga3::Nsga3Ga) | Reference points scale beyond crowding distance |
//! | 2+ objectives, continuous | [`MoeaDGa<U>`](crate::moead::MoeaDGa) | Decomposition is efficient and interpretable |
//! | 2+ objectives, irregular front | [`Spea2Ga<U>`](crate::spea2::Spea2Ga) | Archive + density estimation handles complex fronts |
//! | 2+ objectives, precise convergence | [`SmsEmoaGa<U>`](crate::sms_emoa::SmsEmoaGa) | Hypervolume contribution directly measures quality |
//! | 2+ objectives, flexible indicator | [`IbeaGa<U>`](crate::ibea::IbeaGa) | Indicator-based selection needs no extra diversity mechanism |
//!
//! ## Examples
//!
//! The `examples/` directory contains 19 runnable examples covering all engines and features.
//! Run any example with `cargo run --example <name> --features <features>`.
//!
//! See the [README](https://github.com/leimbernon/rust_genetic_algorithms#readme) for a full
//! examples catalog and the [docs/ directory](https://github.com/leimbernon/rust_genetic_algorithms/tree/main/docs)
//! for per-engine guides with complete usage examples.
//!
//! ## Further Reading
//!
//! - [README](https://github.com/leimbernon/rust_genetic_algorithms#readme) — Installation, full examples catalog, engines overview
//! - [docs/ directory](https://github.com/leimbernon/rust_genetic_algorithms/tree/main/docs) — Per-engine algorithm guides and framework extension docs
//! - [docs.rs/genetic_algorithms](https://docs.rs/genetic_algorithms/latest/genetic_algorithms) — Full API reference with module-level documentation
//! - [crates.io](https://crates.io/crates/genetic_algorithms) — Package registry and version history

// Internal logging macro family. With the `logging` feature each macro delegates to `::log::*`.
// Without it, all four become `log_disabled!`, which type-checks its arguments and counts them
// as used but never evaluates them: every arm is one `if false` block. This avoids 100+ per-call-site
// #[cfg(feature = "logging")] annotations and keeps the build without `logging` free of
// unused-variable warnings. The macros are crate-private and never exported.
#[cfg(feature = "logging")]
macro_rules! log_info {
    ($($arg:tt)*) => { ::log::info!($($arg)*) };
}

#[cfg(feature = "logging")]
macro_rules! log_debug {
    ($($arg:tt)*) => { ::log::debug!($($arg)*) };
}

#[cfg(feature = "logging")]
macro_rules! log_trace {
    ($($arg:tt)*) => { ::log::trace!($($arg)*) };
}

#[cfg(feature = "logging")]
macro_rules! log_warn {
    ($($arg:tt)*) => { ::log::warn!($($arg)*) };
}

// Accepts the four call forms of the crate:
//   log_x!("fmt", args)
//   log_x!(target: "t", "fmt", args)
//   log_x!(target = "t", method = "m"; "fmt", args)
//   log_x!(target: "t", method = "m"; "fmt", args)
// The first two arms peel off the target and the key-value list by recursion.
#[cfg(not(feature = "logging"))]
macro_rules! log_disabled {
    (target: $target:expr, $($rest:tt)+) => {
        if false {
            let _ = &$target;
            $crate::log_disabled!($($rest)+);
        }
    };
    ($($key:ident = $value:expr),+ ; $($rest:tt)+) => {
        if false {
            $( let _ = &$value; )+
            $crate::log_disabled!($($rest)+);
        }
    };
    ($($arg:tt)+) => {
        if false {
            let _ = ::core::format_args!($($arg)+);
        }
    };
}

// Make macros accessible from all submodules via `crate::log_*!`
#[cfg(feature = "logging")]
pub(crate) use log_debug;
#[cfg(feature = "logging")]
pub(crate) use log_info;
#[cfg(feature = "logging")]
pub(crate) use log_trace;
#[cfg(feature = "logging")]
pub(crate) use log_warn;

#[cfg(not(feature = "logging"))]
pub(crate) use log_disabled;
#[cfg(not(feature = "logging"))]
pub(crate) use log_disabled as log_debug;
#[cfg(not(feature = "logging"))]
pub(crate) use log_disabled as log_info;
#[cfg(not(feature = "logging"))]
pub(crate) use log_disabled as log_trace;
#[cfg(not(feature = "logging"))]
pub(crate) use log_disabled as log_warn;

extern crate core;

pub mod aos;
#[cfg(feature = "benchmarks")]
pub mod benchmarks;
#[cfg(feature = "serde")]
#[path = "observe/checkpoint.rs"]
pub mod checkpoint;
#[path = "types/chromosomes/mod.rs"]
pub mod chromosomes;
pub mod configuration;
pub mod constraints;
pub mod error;
pub mod extension;
pub mod fitness;
#[path = "engines/ga/mod.rs"]
pub mod ga;
#[path = "types/genotypes/mod.rs"]
pub mod genotypes;
pub mod hall_of_fame;
pub mod initializers;
#[path = "observe/observer/mod.rs"]
pub mod observer;
pub mod operations;
pub mod population;
pub mod prelude;
pub mod rng;
pub mod stats;
pub mod traits;
pub mod validators;
#[cfg(feature = "visualization")]
#[path = "observe/visualization/mod.rs"]
pub mod visualization;

#[path = "engines/alps/mod.rs"]
pub mod alps;
#[path = "engines/cellular/mod.rs"]
pub mod cellular;
#[path = "engines/de/mod.rs"]
pub mod de;
#[path = "engines/hill_climb/mod.rs"]
pub mod hill_climb;
#[path = "engines/island/mod.rs"]
pub mod island;
#[path = "engines/multi_objective/mod.rs"]
pub mod multi_objective;
pub mod niching;
#[path = "engines/nsga2/mod.rs"]
pub mod nsga2;
#[path = "engines/nsga3/mod.rs"]
pub mod nsga3;
#[path = "engines/permutate/mod.rs"]
pub mod permutate;
#[path = "engines/run_control.rs"]
pub(crate) mod run_control;
#[path = "engines/scatter/mod.rs"]
pub mod scatter;

#[path = "engines/moead/mod.rs"]
pub mod moead;

#[path = "engines/spea2/mod.rs"]
pub mod spea2;

#[path = "engines/sms_emoa/mod.rs"]
pub mod sms_emoa;

#[path = "engines/ibea/mod.rs"]
pub mod ibea;

#[path = "engines/gp/mod.rs"]
pub mod gp;

#[path = "engines/cma/mod.rs"]
pub mod cma;

#[path = "engines/pso/mod.rs"]
pub mod pso;

#[path = "engines/eda/mod.rs"]
pub mod eda;

pub use aos::{AosState, AosStrategy};
pub use chromosomes::{
    ChromosomeLength, MultiRangeChromosome, MultiUniqueChromosome, UniqueChromosome,
};
pub use cma::{RestartEvent, RestartKind, RestartStrategy};
pub use constraints::ConstraintHandling;
pub use constraints::PenaltyStrategy;
pub use eda::{EdaConfiguration, EdaEngine, EdaModel, EdaRealEngine, EdaResult};
pub use fitness::BatchFitnessEvaluator;
pub use fitness::SurrogateModel;
pub use ga::TerminationCause;
pub use genotypes::{MultiRangeGenotype, UniqueGenotype};
pub use hall_of_fame::{DistanceMetric, HallOfFame, HallOfFameConfig};
pub use hill_climb::{HillClimbConfiguration, HillClimbEngine, HillClimbMode};
pub use initializers::{multi_range_random_initialization, unique_random_initialization};
pub use observer::AllObserver;
pub use observer::CmaObserver;
pub use observer::CompositeObserver;
pub use observer::EdaObserver;
pub use observer::ExtensionEvent;
pub use observer::GaObserver;
pub use observer::IbeaObserver;
pub use observer::IslandGaObserver;
#[cfg(feature = "logging")]
pub use observer::LogObserver;
#[cfg(feature = "observer-metrics")]
pub use observer::MetricsObserver;
pub use observer::MoeaDObserver;
pub use observer::NoopObserver;
pub use observer::Nsga2Observer;
pub use observer::Nsga3Observer;
pub use observer::PsoObserver;
pub use observer::SmsEmoaObserver;
pub use observer::Spea2Observer;
#[cfg(feature = "observer-tracing")]
pub use observer::TracingObserver;
pub use permutate::{PermutateConfiguration, PermutateEngine};
pub use pso::{PsoConfiguration, PsoEngine, PsoInertia, PsoResult, PsoTopology};
pub use traits::{
    LinearChromosome, OperatorCompat, RealGene, RealValuedMutation, Strategy, VectorFitness,
};

/// Compiles and runs the examples of the guides with `cargo test --doc`.
#[cfg(all(doctest, feature = "logging"))]
mod guides {
    #[doc = include_str!("../README.md")]
    struct Readme;
    #[doc = include_str!("../docs/TESTING.md")]
    struct Testing;
    #[doc = include_str!("../docs/aos.md")]
    struct Aos;
    #[doc = include_str!("../docs/api-reference.md")]
    struct ApiReference;
    #[cfg(feature = "benchmarks")]
    #[doc = include_str!("../docs/benchmarks.md")]
    struct Benchmarks;
    #[doc = include_str!("../docs/chromosomes.md")]
    struct Chromosomes;
    #[doc = include_str!("../docs/cma.md")]
    struct Cma;
    #[doc = include_str!("../docs/configuration.md")]
    struct Configuration;
    #[doc = include_str!("../docs/constraints.md")]
    struct Constraints;
    #[doc = include_str!("../docs/eda.md")]
    struct Eda;
    #[doc = include_str!("../docs/engines.md")]
    struct Engines;
    #[doc = include_str!("../docs/error.md")]
    struct Error;
    #[doc = include_str!("../docs/fitness.md")]
    struct Fitness;
    #[doc = include_str!("../docs/genotypes.md")]
    struct Genotypes;
    #[doc = include_str!("../docs/getting-started.md")]
    struct GettingStarted;
    #[doc = include_str!("../docs/gp.md")]
    struct Gp;
    #[doc = include_str!("../docs/hall_of_fame.md")]
    struct HallOfFame;
    #[doc = include_str!("../docs/ibea.md")]
    struct Ibea;
    #[doc = include_str!("../docs/initializers.md")]
    struct Initializers;
    #[doc = include_str!("../docs/memetic.md")]
    struct Memetic;
    #[doc = include_str!("../docs/moead.md")]
    struct Moead;
    #[doc = include_str!("../docs/multi_objective.md")]
    struct MultiObjective;
    #[doc = include_str!("../docs/niching.md")]
    struct Niching;
    #[doc = include_str!("../docs/nsga3.md")]
    struct Nsga3;
    #[doc = include_str!("../docs/observer.md")]
    struct Observer;
    #[doc = include_str!("../docs/operations.md")]
    struct Operations;
    #[doc = include_str!("../docs/population.md")]
    struct Population;
    #[doc = include_str!("../docs/pso.md")]
    struct Pso;
    #[doc = include_str!("../docs/sms_emoa.md")]
    struct SmsEmoa;
    #[doc = include_str!("../docs/spea2.md")]
    struct Spea2;
    // With `serde`, `Ga` asks for more of the chromosome than the example implements.
    #[cfg(not(feature = "serde"))]
    #[doc = include_str!("../docs/traits.md")]
    struct Traits;
    #[doc = include_str!("../docs/validators.md")]
    struct Validators;
    #[doc = include_str!("../docs/operators/crossover.md")]
    struct OperatorsCrossover;
    #[doc = include_str!("../docs/operators/extension.md")]
    struct OperatorsExtension;
    #[doc = include_str!("../docs/operators/mutation.md")]
    struct OperatorsMutation;
    #[doc = include_str!("../docs/operators/selection.md")]
    struct OperatorsSelection;
    #[doc = include_str!("../docs/operators/survivor.md")]
    struct OperatorsSurvivor;
}

#[cfg(all(test, not(feature = "logging")))]
mod disabled_log_macro_tests {
    use std::cell::Cell;

    /// Without `logging` the macros must accept every call form of the crate and must not
    /// evaluate any argument, whether it is the target, a method or a format argument.
    #[test]
    fn arguments_are_accepted_in_every_form_and_never_evaluated() {
        let calls = Cell::new(0u32);
        let arg = || {
            calls.set(calls.get() + 1);
            String::from("x")
        };

        // Message only, with and without format arguments.
        crate::log_info!("only a message");
        crate::log_info!("message {}", arg());
        // `target:` form.
        crate::log_debug!(target: "t", "no arguments");
        crate::log_debug!(target: arg(), "message {}", arg());
        // `target = ..., method = ...;` form.
        crate::log_trace!(target = arg(), method = arg(); "message {}", arg());
        // `target:` then `method = ...;` form.
        crate::log_warn!(target: arg(), method = arg(); "message {}", arg());
        // Expression position: the whole body of a closure.
        let in_closure = || crate::log_warn!(target: arg(), "message {}", arg());
        in_closure();

        assert_eq!(calls.get(), 0, "a disabled log macro evaluated an argument");
    }
}
