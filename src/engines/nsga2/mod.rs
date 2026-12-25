//! NSGA-II — Non-dominated Sorting Genetic Algorithm II.
//!
//! ## Description
//!
//! NSGA-II (Deb et al. 2002) is one of the most widely-used multi-objective
//! evolutionary algorithms. It combines **fast non-dominated sorting** with
//! **crowding distance** to maintain convergence and diversity simultaneously.
//!
//! At each generation, NSGA-II:
//! 1. **Non-dominated sort** — the population is partitioned into Pareto fronts
//!    (`F₁, F₂, ...`, where `F₁` contains the best non-dominated solutions).
//! 2. **Crowding distance** — within each front, each solution receives a
//!    crowding distance measuring its isolation from neighbours (larger = more
//!    isolated = better for diversity).
//! 3. **Binary tournament** — selection compares two random individuals: lower
//!    rank wins; same rank → larger crowding distance wins.
//! 4. **Crossover + mutation** — creates an offspring population of size N.
//! 5. **Environmental selection** — parent + offspring are merged (size 2N),
//!    sorted by (rank asc, crowding distance desc), and truncated to N.
//! 6. Elitism is intrinsic: the best individuals (rank 0) are never lost.
//!
//! NSGA-II also supports **constrained optimisation** via the constrained
//! tournament: feasible always beats infeasible; two infeasible compare by
//! violation magnitude; two feasible use rank + crowding distance.
//!
//! ## When to Use
//!
//! - **Problem type:** Multi-objective (2–3 objectives ideal)
//! - **Variable type:** Continuous, binary, permutation, or `List<T>`
//! - **Population structure:** Single population (no island/grid)
//! - **Key strength:** Proven, well-understood baseline for 2-objective
//!   problems. Fast non-dominated sort is O(M·N²) where M = objectives,
//!   N = population size.
//! - **Key weakness:** Crowding distance degrades at 4+ objectives (curse of
//!   dimensionality in objective space). For 3+ objectives prefer
//!   [`NSGA-III`](crate::nsga3::Nsga3Ga).
//!
//! ## Quick Reference
//!
//! ### Mandatory Parameters
//!
//! | Parameter | Type | Default | Description |
//! |-----------|------|---------|-------------|
//! | `num_objectives` | `usize` | `2` | Number of objectives. |
//! | `population_size` | `usize` | `100` | Population size (≥ 2). |
//! | `max_generations` | `usize` | `200` | Maximum number of generations. |
//! | `init_fn` | `Fn` | — | Chromosome initialization function. |
//!
//! ### Optional Parameters
//!
//! | Parameter | Type | Default | Description |
//! |-----------|------|---------|-------------|
//! | `objective_directions` | `Vec<ObjectiveDirection>` | All `Minimize` | Per-objective Min/Max. |
//! | `constraint_fns` | `Vec<ObjectiveFn>` | `[]` | Constraint violation functions. |
//! | `ga_config` | `GaConfiguration` | `Default` | GA operators, limits, RNG seed. |
//! | `observer` | `Nsga2Observer<U>` | `None` | Lifecycle observer. |
//!
//! ## Complete Example
//!
//! ```rust,no_run
//! // no_run: NSGA2 engine example — illustrative API usage, not a runnable benchmark
//! use genetic_algorithms::nsga2::Nsga2Ga;
//! use genetic_algorithms::nsga2::configuration::Nsga2Configuration;
//! use genetic_algorithms::configuration::GaConfiguration;
//!
//! let nsga2_config = Nsga2Configuration::new()
//!     .with_num_objectives(2)
//!     .with_population_size(100)
//!     .with_max_generations(250);
//!
//! let ga_config = GaConfiguration::default();
//! // let mut nsga2 = Nsga2Ga::<MyChromosome>::new(nsga2_config, ga_config)
//! //     .with_initialization_fn(|n, alleles| { /* ... */ })
//! //     .build()?;
//! //
//! // let pareto_front = nsga2.run()?;
//! // println!("Front size: {}", pareto_front.len());
//! ```
//!
//! ## Configuration Tips
//!
//! - Use a moderate population size (50–200). Too small → premature
//!   convergence; too large → slow non-dominated sort.
//! - For 2-objective problems, crowding distance works well with
//!   population_size ≈ 100. For 3 objectives, increase to 150–300.
//! - Constraint functions must return 0.0 (or negative) when satisfied and
//!   positive values for violations. The total violation is the sum of all
//!   per-function violations (clamped to ≥ 0).
//! - Set `objective_directions` when objectives mix minimisation and
//!   maximisation — the default assumes all objectives are minimised.
//!
//! ## When to Choose This vs NSGA-III
//!
//! | Criterion | NSGA-II | NSGA-III |
//! |-----------|---------|----------|
//! | Objectives | 2–3 optimal | 3+ (many-objective) |
//! | Diversity | Crowding distance | Reference-point association |
//! | Performance | O(M·N²) sorting | Additional normalise/associate |
//! | Constraints | Built-in constrained sort | Not built-in (use direction flips) |
//!
//! ## References
//!
//! - Deb, K., Pratap, A., Agarwal, S., & Meyarivan, T. (2002). A fast and
//!   elitist multiobjective genetic algorithm: NSGA-II. _IEEE Trans. on
//!   Evolutionary Computation_, 6(2), 182–197.

pub mod configuration;
pub mod crowding_distance;
pub use crate::multi_objective::non_dominated_sort;
pub mod pareto;

use crate::configuration::GaConfiguration;
use crate::error::GaError;
use crate::ga::TerminationCause;
use crate::multi_objective::non_dominated_sort::{
    assign_ranks, non_dominated_sort_constrained, non_dominated_sort_with_directions,
};
use crate::multi_objective::pareto::{ParetoFront, ParetoIndividual};
use crate::multi_objective::RunOutcome;
use crate::nsga2::configuration::{Nsga2Configuration, ObjectiveDirection};
use crate::nsga2::crowding_distance::assign_crowding_distance;
use crate::observer::Nsga2Observer;
use crate::operations::mutation;
use crate::rng::{EngineTag, RunStreams, Stage};
use crate::run_control::{CallbackCadence, RunClock};
use crate::traits::{InitializationFn, LinearChromosome, VectorFitness};
use rand::Rng;
#[cfg(all(not(target_arch = "wasm32"), feature = "parallel"))]
use rayon::prelude::*;
use std::ops::ControlFlow;
use std::sync::Arc;
use std::time::Instant;

/// Type alias for a single objective function (re-exported from the shared module).
pub use crate::multi_objective::ObjectiveFn;

/// NSGA-II multi-objective genetic algorithm orchestrator.
///
/// # Type Parameters
///
/// * `U` - Chromosome type implementing `ChromosomeT`.
///
/// # Examples
///
/// ```rust,no_run
/// use genetic_algorithms::nsga2::Nsga2Ga;
/// use genetic_algorithms::nsga2::configuration::Nsga2Configuration;
/// use genetic_algorithms::configuration::GaConfiguration;
/// use genetic_algorithms::chromosomes::Range as RangeChromosome;
///
/// let nsga2_config = Nsga2Configuration::new().with_num_objectives(2);
/// let ga_config = GaConfiguration::default();
///
/// let engine = Nsga2Ga::<RangeChromosome<f64>>::new(nsga2_config, ga_config);
/// ```
pub struct Nsga2Ga<U>
where
    U: LinearChromosome + VectorFitness,
{
    /// NSGA-II specific configuration.
    pub nsga2_config: Nsga2Configuration,
    /// Base GA configuration (operators, limits).
    pub ga_config: GaConfiguration,
    /// Alleles template for initialization.
    pub alleles: Vec<U::Gene>,
    /// Initialization function.
    pub initialization_fn: Option<Arc<InitializationFn<U::Gene>>>,
    /// Optional constraint functions. Each returns a violation amount (> 0 means violated).
    /// The total constraint violation is the sum of all individual violations.
    pub constraint_fns: Vec<Arc<ObjectiveFn<U::Gene>>>,
    /// Optional structured lifecycle observer for NSGA-II-specific events.
    pub observer: Option<Arc<dyn Nsga2Observer<U> + Send + Sync>>,
}

impl<U> Nsga2Ga<U>
where
    U: LinearChromosome + VectorFitness,
{
    /// Creates a new `Nsga2Ga` with the given configurations.
    pub fn new(nsga2_config: Nsga2Configuration, ga_config: GaConfiguration) -> Self {
        Nsga2Ga {
            nsga2_config,
            ga_config,
            alleles: Vec::new(),
            initialization_fn: None,
            constraint_fns: Vec::new(),
            observer: None,
        }
    }

    /// Attaches a structured lifecycle observer that receives NSGA-II-specific hooks.
    ///
    /// The observer is stored as an `Arc` for thread-safe sharing. All hooks receive
    /// `&self`, so observers needing interior mutability should use `Mutex` or atomics.
    ///
    /// See [`Nsga2Observer`] for the hook contract.
    pub fn with_observer(mut self, obs: Arc<dyn Nsga2Observer<U> + Send + Sync>) -> Self {
        self.observer = Some(obs);
        self
    }

    /// Sets a wall-clock limit for [`run`](Self::run) and
    /// [`run_with_callback`](Self::run_with_callback), in seconds.
    ///
    /// This is the same field and the same semantics as `Ga`'s builder. The clock starts
    /// once the initial population has been evaluated, as in `Ga`, so initialisation time
    /// is not counted against the limit. The elapsed time is checked at the end of every
    /// generation (after that generation's callback), so the generations stop at most one
    /// generation after the limit, and the run then ends with
    /// `TerminationCause::TimeLimitReached`. The call as a whole takes the initialisation,
    /// the limit, up to one generation and the extraction of the returned front. It is
    /// ignored on wasm32, which has no clock. Setting `max_duration_secs` on the
    /// `GaConfiguration` passed to [`new`](Self::new) is equivalent. A NaN limit never
    /// fires; zero or a negative value stops the run after the first generation.
    pub fn with_max_duration_secs(mut self, secs: f64) -> Self {
        self.ga_config.max_duration_secs = Some(secs);
        self
    }

    /// The per-run random streams of this engine (none without a seed).
    fn rng_streams(&self) -> RunStreams {
        RunStreams::new(self.ga_config.rng_seed, EngineTag::Nsga2Ga)
    }

    /// Dispatches an observer hook if an observer is attached. No-op when `self.observer` is `None`.
    #[inline]
    fn notify<F: FnOnce(&dyn Nsga2Observer<U>)>(&self, f: F) {
        if let Some(ref obs) = self.observer {
            f(obs.as_ref());
        }
    }

    /// Sets the alleles template.
    pub fn with_alleles(mut self, alleles: Vec<U::Gene>) -> Self {
        self.alleles = alleles;
        self
    }

    /// Sets the initialization function.
    pub fn with_initialization_fn<F>(mut self, f: F) -> Self
    where
        F: Fn(usize, Option<&[U::Gene]>) -> Vec<U::Gene> + Send + Sync + 'static,
    {
        self.initialization_fn = Some(Arc::new(f));
        self
    }

    /// Sets the constraint functions.
    ///
    /// Each function returns a violation amount for the given chromosome's DNA.
    /// A return value of `0.0` (or negative) means the constraint is satisfied.
    /// A positive value indicates the magnitude of the violation.
    /// The total constraint violation for an individual is the sum of all functions' outputs
    /// (clamped to >= 0).
    pub fn with_constraint_fns(mut self, fns: Vec<Box<ObjectiveFn<U::Gene>>>) -> Self {
        self.constraint_fns = fns.into_iter().map(Arc::from).collect();
        self
    }

    /// Validates configuration and returns a ready-to-run instance.
    ///
    /// Call this after setting all builder options and before calling `run()`.
    ///
    /// # Errors
    ///
    /// Returns `GaError` if validation fails (see [`validate`](Self::validate)).
    /// This includes `GaError::ConfigurationError` when the crossover or the mutation
    /// is not valid for the chromosome type.
    pub fn build(self) -> Result<Self, GaError> {
        self.validate()?;
        Ok(self)
    }

    /// Validates the NSGA-II configuration.
    ///
    /// # Errors
    ///
    /// Returns `GaError::InvalidNsga2Configuration` if parameters are invalid.
    ///
    /// Returns `GaError::ConfigurationError` if the crossover or the mutation is not
    /// valid for the chromosome type, as decided by
    /// [`LinearChromosome::check_operators`].
    /// This check runs last, so the older errors keep their precedence.
    pub fn validate(&self) -> Result<(), GaError> {
        if self.nsga2_config.num_objectives == 0 {
            return Err(GaError::InvalidNsga2Configuration(
                "num_objectives must be > 0".to_string(),
            ));
        }
        if self.nsga2_config.population_size < 2 {
            return Err(GaError::InvalidNsga2Configuration(
                "population_size must be >= 2".to_string(),
            ));
        }
        if self.initialization_fn.is_none() {
            return Err(GaError::InvalidNsga2Configuration(
                "initialization_fn is required".to_string(),
            ));
        }
        if !self.nsga2_config.objective_directions.is_empty()
            && self.nsga2_config.objective_directions.len() != self.nsga2_config.num_objectives
        {
            return Err(GaError::InvalidNsga2Configuration(format!(
                "objective_directions length ({}) must match num_objectives ({})",
                self.nsga2_config.objective_directions.len(),
                self.nsga2_config.num_objectives
            )));
        }
        // Last, so the older errors keep their precedence.
        U::check_operators(&self.ga_config)
    }
}

impl<U> Nsga2Ga<U>
where
    U: LinearChromosome
        + VectorFitness
        + mutation::ValueMutable
        + crate::traits::RealValuedMutation,
{
    /// Runs the NSGA-II algorithm and returns the first Pareto front.
    ///
    /// Equal to [`run_with_callback`](Self::run_with_callback) with no callback, keeping
    /// only the front. It honours `max_duration_secs` (see
    /// [`with_max_duration_secs`](Self::with_max_duration_secs)).
    ///
    /// # Returns
    ///
    /// `Ok(ParetoFront<U>)` containing the non-dominated solutions.
    ///
    /// # Errors
    ///
    /// Returns `GaError` on validation or operator failure. Validation includes
    /// `GaError::ConfigurationError` when the crossover or the mutation is not valid
    /// for the chromosome type.
    pub fn run(&mut self) -> Result<ParetoFront<U>, GaError> {
        self.run_with_callback(
            None::<fn(&usize, &[ParetoIndividual<U>]) -> ControlFlow<()>>,
            0,
        )
        .map(RunOutcome::into_front)
    }

    /// Runs the NSGA-II algorithm like [`run`](Self::run), calls `callback` every
    /// `generations_to_callback` generations and reports how the run ended.
    ///
    /// The callback receives the 0-based index of the generation just completed and the
    /// current first Pareto front, borrowed from the population without a copy. That slice
    /// is the front this run returns if it stops at that generation. The callback is
    /// called every `generations_to_callback` generations and never when that is 0.
    ///
    /// `ControlFlow::Break(())` ends the run before the next generation, with
    /// `TerminationCause::CallbackRequested`. When the callback and the time limit fall on
    /// the same generation the callback is asked first, as in `Ga`. Unlike `Ga`, the
    /// callback is not called again when the time limit or the generation limit ends the
    /// run (it receives no cause); read the cause from the returned
    /// [`RunOutcome`]. A callback that always continues gives the same result as
    /// [`run`](Self::run), which equals `run_with_callback(None, 0)`.
    ///
    /// # Returns
    ///
    /// `Ok(RunOutcome)` with the front, the number of generations fully executed and the
    /// cause: `GenerationLimitReached`, `TimeLimitReached` or `CallbackRequested`. With
    /// `max_generations` 0 the outcome is `GenerationLimitReached` with 0 generations.
    ///
    /// # Errors
    ///
    /// Returns `GaError` on validation or operator failure. The observer's
    /// `on_nsga2_run_terminated` hook is not called then. Validation includes
    /// `GaError::ConfigurationError` when the crossover or the mutation is not valid
    /// for the chromosome type.
    pub fn run_with_callback<F>(
        &mut self,
        callback: Option<F>,
        generations_to_callback: usize,
    ) -> Result<RunOutcome<ParetoFront<U>>, GaError>
    where
        F: Fn(&usize, &[ParetoIndividual<U>]) -> ControlFlow<()>,
    {
        self.validate()?;

        // Apply RNG seed if configured
        crate::rng::set_seed(self.ga_config.rng_seed);
        // Run barrier: callbacks and observers draw from the legacy global seed.
        let _run = crate::rng::suspend();

        let pop_size = self.nsga2_config.population_size;
        let max_gens = self.nsga2_config.max_generations;
        let directions = self.nsga2_config.effective_directions();
        let has_constraints = !self.constraint_fns.is_empty();

        // Initialize population
        let mut population = {
            let _stage = self.rng_streams().stage(0, Stage::Init);
            self.initialize_population()?
        };

        // Runtime check: verify chromosome's fitness_values() matches num_objectives.
        if let Some(first) = population.first() {
            let got = first.chromosome.fitness_values().len();
            if got != self.nsga2_config.num_objectives {
                return Err(GaError::InvalidNsga2Configuration(format!(
                    "Expected {} objectives from fitness_values(), got {}",
                    self.nsga2_config.num_objectives, got
                )));
            }
        }

        let clock = RunClock::start(self.ga_config.max_duration_secs());
        let mut cadence = CallbackCadence::new(generations_to_callback);
        let mut generations = 0usize;
        let mut cause = TerminationCause::NotTerminated;

        for gen in 0..max_gens {
            // Non-dominated sorting (direction-aware, optionally constrained)
            let t_sort: Option<Instant> = if self.observer.is_some() {
                #[cfg(not(target_arch = "wasm32"))]
                {
                    Some(Instant::now())
                }
                #[cfg(target_arch = "wasm32")]
                {
                    None
                }
            } else {
                None
            };
            let fronts = self.perform_sorting(&population, &directions, has_constraints);
            if let Some(start) = t_sort {
                self.notify(|obs| {
                    obs.on_non_dominated_sort_complete(gen, start.elapsed().as_secs_f64() * 1000.0)
                });
            }

            // Assign ranks
            let mut ranks = vec![0usize; population.len()];
            assign_ranks(&mut ranks, &fronts);
            for (i, &r) in ranks.iter().enumerate() {
                population[i].rank = r;
            }

            // Assign crowding distance per front
            let t_crowd: Option<Instant> = if self.observer.is_some() {
                #[cfg(not(target_arch = "wasm32"))]
                {
                    Some(Instant::now())
                }
                #[cfg(target_arch = "wasm32")]
                {
                    None
                }
            } else {
                None
            };
            for front in &fronts {
                let front_objectives: Vec<&[f64]> = front
                    .iter()
                    .map(|&idx| population[idx].objectives.as_slice())
                    .collect();
                let mut front_crowding = vec![0.0; front.len()];
                assign_crowding_distance(&front_objectives, &mut front_crowding);
                for (local_idx, &global_idx) in front.iter().enumerate() {
                    population[global_idx].crowding_distance = front_crowding[local_idx];
                }
            }
            if let Some(start) = t_crowd {
                self.notify(|obs| {
                    obs.on_crowding_distance_calculated(gen, start.elapsed().as_secs_f64() * 1000.0)
                });
            }
            self.notify(|obs| obs.on_pareto_front_assigned(gen, fronts.len(), population.len()));

            // Binary tournament selection + crossover + mutation to create offspring
            let offspring = {
                let _stage = self.rng_streams().stage(gen, Stage::Offspring);
                self.create_offspring(&population, gen)?
            };

            // Combine parent + offspring
            population.extend(offspring);

            // Environmental selection: sort by (rank asc, crowding_distance desc), truncate
            // Re-evaluate ranks and crowding for combined population
            let combined_fronts = self.perform_sorting(&population, &directions, has_constraints);

            let mut combined_ranks = vec![0usize; population.len()];
            assign_ranks(&mut combined_ranks, &combined_fronts);
            for (i, &r) in combined_ranks.iter().enumerate() {
                population[i].rank = r;
            }

            for front in &combined_fronts {
                let front_objectives: Vec<&[f64]> = front
                    .iter()
                    .map(|&idx| population[idx].objectives.as_slice())
                    .collect();
                let mut front_crowding = vec![0.0; front.len()];
                assign_crowding_distance(&front_objectives, &mut front_crowding);
                for (local_idx, &global_idx) in front.iter().enumerate() {
                    population[global_idx].crowding_distance = front_crowding[local_idx];
                }
            }

            // Sort: prefer lower rank, then higher crowding distance
            population.sort_by(|a, b| {
                a.rank
                    .cmp(&b.rank)
                    .then_with(|| b.crowding_distance.total_cmp(&a.crowding_distance))
            });

            population.truncate(pop_size);
            generations = gen + 1;

            // Periodic callback: the first front is the rank-0 prefix of the sorted population
            if let Some(func) = &callback {
                if cadence.due() {
                    let front_len = population.partition_point(|ind| ind.rank == 0);
                    if func(&gen, &population[..front_len]).is_break() {
                        cause = TerminationCause::CallbackRequested;
                        break;
                    }
                }
            }

            // Time limit (a no-op on wasm32)
            if clock.expired() {
                cause = TerminationCause::TimeLimitReached;
                break;
            }
        }

        if cause == TerminationCause::NotTerminated {
            cause = TerminationCause::GenerationLimitReached;
        }
        self.notify(|obs| obs.on_nsga2_run_terminated(cause, generations));

        // Extract the first Pareto front from the final population.
        // The population is already sorted by rank from environmental selection,
        // so individuals with rank 0 are the first Pareto front.
        let front_individuals: Vec<ParetoIndividual<U>> =
            population.into_iter().filter(|ind| ind.rank == 0).collect();

        Ok(RunOutcome::new(
            ParetoFront::new(front_individuals),
            generations,
            cause,
        ))
    }

    /// Performs non-dominated sorting using the appropriate strategy.
    fn perform_sorting(
        &self,
        population: &[ParetoIndividual<U>],
        directions: &[ObjectiveDirection],
        has_constraints: bool,
    ) -> Vec<Vec<usize>> {
        let all_objectives: Vec<&[f64]> = population
            .iter()
            .map(|ind| ind.objectives.as_slice())
            .collect();

        if has_constraints {
            let violations: Vec<f64> = population
                .iter()
                .map(|ind| ind.constraint_violation)
                .collect();
            non_dominated_sort_constrained(&all_objectives, &violations, directions)
        } else {
            non_dominated_sort_with_directions(&all_objectives, directions)
        }
    }

    /// Initializes the population with random chromosomes and evaluates objectives.
    fn initialize_population(&self) -> Result<Vec<ParetoIndividual<U>>, GaError> {
        let init_fn = self.initialization_fn.as_ref().ok_or_else(|| {
            GaError::InitializationError("No initialization function set".to_string())
        })?;

        let pop_size = self.nsga2_config.population_size;
        let genes_per_chrom = match self.ga_config.limit_configuration.chromosome_length {
            crate::chromosomes::ChromosomeLength::Fixed(n) => n,
            crate::chromosomes::ChromosomeLength::Variable { .. } => {
                return Err(GaError::InvalidNsga2Configuration(
                    "ChromosomeLength::Variable is not yet supported (Phase 52). Use ChromosomeLength::Fixed.".into(),
                ));
            }
        };

        let alleles = if self.alleles.is_empty() {
            None
        } else {
            Some(self.alleles.as_slice())
        };

        // Create chromosomes without a single fitness fn (NSGA-II uses multiple objectives)
        let chromosomes: Vec<U> = crate::traits::initialize_chromosomes(
            pop_size,
            genes_per_chrom,
            alleles,
            init_fn,
            None,
            0,
        );

        // Wrap each chromosome in a ParetoIndividual with evaluated objectives
        let constraint_fns = &self.constraint_fns;
        // One stream per individual, so the objectives do not depend on the thread.
        let (items, _fork) = crate::rng::fork();
        #[cfg(all(not(target_arch = "wasm32"), feature = "parallel"))]
        let population = chromosomes
            .into_par_iter()
            .enumerate()
            .map(|(i, mut chrom)| {
                let _item = items.enter(i);
                chrom.calculate_fitness();
                let objectives = chrom.fitness_values().to_vec();
                let constraint_violation = evaluate_constraints(chrom.dna(), constraint_fns);
                let mut ind = ParetoIndividual::new(chrom, objectives);
                ind.constraint_violation = constraint_violation;
                ind
            })
            .collect();
        #[cfg(any(target_arch = "wasm32", not(feature = "parallel")))]
        let population = chromosomes
            .into_iter()
            .enumerate()
            .map(|(i, mut chrom)| {
                let _item = items.enter(i);
                chrom.calculate_fitness();
                let objectives = chrom.fitness_values().to_vec();
                let constraint_violation = evaluate_constraints(chrom.dna(), constraint_fns);
                let mut ind = ParetoIndividual::new(chrom, objectives);
                ind.constraint_violation = constraint_violation;
                ind
            })
            .collect();

        Ok(population)
    }

    /// Creates offspring via binary tournament selection, crossover, and mutation.
    fn create_offspring(
        &self,
        population: &[ParetoIndividual<U>],
        gen: usize,
    ) -> Result<Vec<ParetoIndividual<U>>, GaError> {
        use crate::operations::crossover;

        let pop_size = self.nsga2_config.population_size;
        let crossover_config = self.ga_config.crossover_configuration;
        let mutation_config = self.ga_config.mutation_configuration;
        let crossover_prob = crossover_config.probability_max.unwrap_or(1.0);
        let mut_prob = mutation_config.probability_max.unwrap_or(0.1);

        let mut rng = crate::rng::make_rng();
        let mut raw_offspring: Vec<U> = Vec::with_capacity(pop_size);

        while raw_offspring.len() < pop_size {
            // Binary tournament selection
            let parent_a = self.binary_tournament(population, &mut rng);
            let parent_b = self.binary_tournament(population, &mut rng);

            let p: f64 = rng.random();
            let mut children = if p <= crossover_prob {
                crossover::factory(
                    &population[parent_a].chromosome,
                    &population[parent_b].chromosome,
                    crossover_config,
                )?
            } else {
                vec![
                    population[parent_a].chromosome.clone(),
                    population[parent_b].chromosome.clone(),
                ]
            };

            // Mutation
            for (child, parent) in children
                .iter_mut()
                .zip([parent_a, parent_b].into_iter().cycle())
            {
                let mp: f64 = rng.random();
                if mp <= mut_prob {
                    crate::operations::mutation::context::mutate_in_context(
                        &mutation_config.method,
                        child,
                        &crate::operations::mutation::context::MutationContext {
                            population_size: population.len(),
                            individual_at: &|i| &population[i].chromosome,
                            parent,
                            generation: gen,
                            max_generations: self.nsga2_config.max_generations,
                            chromosome_length: self.ga_config.limit_configuration.chromosome_length,
                        },
                    )?;
                }
            }

            for child in children {
                raw_offspring.push(child);
                if raw_offspring.len() >= pop_size {
                    break;
                }
            }
        }

        // Evaluate objectives in parallel
        let constraint_fns = &self.constraint_fns;
        let (items, _fork) = crate::rng::fork();
        #[cfg(all(not(target_arch = "wasm32"), feature = "parallel"))]
        let offspring = raw_offspring
            .into_par_iter()
            .enumerate()
            .map(|(i, mut chrom)| {
                let _item = items.enter(i);
                chrom.calculate_fitness();
                let objectives = chrom.fitness_values().to_vec();
                let constraint_violation = evaluate_constraints(chrom.dna(), constraint_fns);
                let mut ind = ParetoIndividual::new(chrom, objectives);
                ind.constraint_violation = constraint_violation;
                ind
            })
            .collect();
        #[cfg(any(target_arch = "wasm32", not(feature = "parallel")))]
        let offspring = raw_offspring
            .into_iter()
            .enumerate()
            .map(|(i, mut chrom)| {
                let _item = items.enter(i);
                chrom.calculate_fitness();
                let objectives = chrom.fitness_values().to_vec();
                let constraint_violation = evaluate_constraints(chrom.dna(), constraint_fns);
                let mut ind = ParetoIndividual::new(chrom, objectives);
                ind.constraint_violation = constraint_violation;
                ind
            })
            .collect();

        Ok(offspring)
    }

    /// Binary tournament selection: picks two random individuals and returns the
    /// index of the better one.
    ///
    /// When constraint violations are present, uses constrained tournament rules:
    /// 1. A feasible individual beats an infeasible one.
    /// 2. Among two infeasible individuals, the one with lower violation wins.
    /// 3. Among two feasible individuals (or when no constraints), lower rank wins,
    ///    then higher crowding distance breaks ties.
    fn binary_tournament(&self, population: &[ParetoIndividual<U>], rng: &mut impl Rng) -> usize {
        let n = population.len();
        let i = rng.random_range(0..n);
        let j = rng.random_range(0..n);

        let a = &population[i];
        let b = &population[j];

        // Constrained tournament: feasible beats infeasible
        let a_feasible = a.is_feasible();
        let b_feasible = b.is_feasible();

        match (a_feasible, b_feasible) {
            (true, false) => return i,
            (false, true) => return j,
            (false, false) => {
                // Both infeasible: prefer smaller constraint violation
                return if a.constraint_violation < b.constraint_violation {
                    i
                } else {
                    j
                };
            }
            (true, true) => {} // fall through to rank/crowding comparison
        }

        // Both feasible (or no constraints): standard rank + crowding distance
        if a.rank < b.rank {
            i
        } else if b.rank < a.rank {
            j
        } else if a.crowding_distance > b.crowding_distance {
            i
        } else {
            j
        }
    }
}

/// Evaluates all constraint functions for a given DNA and returns the total constraint violation.
///
/// Each constraint function returns a violation amount. Positive values are clamped to >= 0
/// and summed. If there are no constraint functions, returns 0.0.
fn evaluate_constraints<G>(dna: &[G], constraint_fns: &[Arc<ObjectiveFn<G>>]) -> f64
where
    G: Send + Sync,
{
    if constraint_fns.is_empty() {
        return 0.0;
    }
    constraint_fns.iter().map(|f| f(dna).max(0.0)).sum()
}
