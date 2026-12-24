//! IBEA — Indicator-Based Evolutionary Algorithm.
//!
//! ## Description
//!
//! IBEA (Zitzler & Kunzli 2004) is a multi-objective evolutionary algorithm that
//! uses a **pairwise indicator function** (the additive epsilon indicator I_eps+)
//! to assign fitness values, eliminating the need for Pareto dominance ranking
//! or diversity metrics like crowding distance.
//!
//! **Indicator fitness:**
//! - `I_eps+(a, b)` = minimum additive shift needed for `b` to dominate `a`.
//!   A positive value means `a` is better; 0.0 means `a` is dominated by or
//!   equal to `b`.
//! - Fitness `F(x) = sum_{y != x} -exp(-I_eps+(y, x) / c)` where `c` is the
//!   maximum absolute indicator value (adaptive scaling). **Higher fitness =
//!   better** — a positive I_eps+ (x is worse than y) reduces x's fitness.
//!
//! Per generation, IBEA:
//! 1. Compute the pairwise I_eps+ indicator matrix for the population.
//! 2. Compute indicator-based fitness for each individual.
//! 3. **Environmental selection:** iteratively remove the individual with the
//!    lowest indicator fitness, recalculating fitnesses after each removal,
//!    until the population reaches the target size.
//! 4. Create offspring via binary tournament + crossover + mutation.
//! 5. Merge offspring into the population.
//!
//! IBEA does **not** require a reference point (unlike SMS-EMOA) and works
//! with any binary quality indicator that can be paired with the exponential
//! scaling scheme.
//!
//! ## When to Use
//!
//! - **Problem type:** Multi-objective (2+ objectives)
//! - **Variable type:** Continuous, binary, permutation, or `List<T>`
//! - **Population structure:** Single population
//! - **Key strength:** No reference point needed. Flexible indicator framework
//!   — the I_eps+ indicator captures dominance relationships without expensive
//!   hypervolume computation.
//! - **Key weakness:** O(N²) pairwise indicator computation per generation.
//!   Environmental selection iteratively removes one at a time and recalculates,
//!   making it O(K·N²) where K is the number of removals per generation.
//!
//! ## Quick Reference
//!
//! ### Mandatory Parameters
//!
//! | Parameter | Type | Default | Description |
//! |-----------|------|---------|-------------|
//! | `num_objectives` | `usize` | `2` | Number of objectives (≥ 2). |
//! | `population_size` | `usize` | `100` | Population size (≥ 2). |
//! | `max_generations` | `usize` | `250` | Maximum generations. |
//! | `init_fn` | `Fn` | — | Chromosome initialisation. |
//!
//! ### Optional Parameters
//!
//! | Parameter | Type | Default | Description |
//! |-----------|------|---------|-------------|
//! | `objective_directions` | `Vec<ObjectiveDirection>` | All `Minimize` | Per-objective Min/Max. |
//! | `ga_config` | `GaConfiguration` | `Default` | GA operators, limits, RNG seed. |
//! | `observer` | `IbeaObserver<U>` | `None` | Lifecycle observer. |
//!
//! ## Complete Example
//!
//! ```rust,no_run
//! // no_run: IBEA engine example — illustrative API usage, not a runnable benchmark
//! use genetic_algorithms::ibea::IbeaGa;
//! use genetic_algorithms::ibea::configuration::IbeaConfiguration;
//! use genetic_algorithms::configuration::GaConfiguration;
//!
//! let ibea_config = IbeaConfiguration::new()
//!     .with_num_objectives(2)
//!     .with_population_size(100)
//!     .with_max_generations(250);
//!
//! let ga_config = GaConfiguration::default();
//! // let mut ibea = IbeaGa::<MyChromosome>::new(ibea_config, ga_config)
//! //     .with_initialization_fn(|n, alleles| { /* ... */ })
//! //     .build()?;
//! //
//! // let pareto_front = ibea.run()?;
//! // println!("Front size: {}", pareto_front.len());
//! ```
//!
//! ## Configuration Tips
//!
//! - IBEA's O(N²) fitness computation is the main bottleneck. For large
//!   populations (> 200), consider using SMS-EMOA or NSGA-II instead.
//! - The iterative environmental selection removes one individual at a time
//!   and recalculates all fitnesses — this is the dominant cost. The algorithm
//!   removes enough to accommodate the incoming offspring.
//!
//! ## When to Choose This vs SMS-EMOA
//!
//! | Criterion | IBEA | SMS-EMOA |
//! |-----------|------|----------|
//! | Indicator | I_eps+ (additive epsilon) | Hypervolume (S-metric) |
//! | Reference point | Not needed | Required |
//! | Objectives | 2+ | 2 |
//! | Cost per gen | O(K·N²) iterative removal | One HV contribution per individual |
//! | Steady-state | No (batch offspring) | Yes (μ+1 one offspring) |
//!
//! ## References
//!
//! - Zitzler, E., & Kunzli, S. (2004). Indicator-based selection in
//!   multiobjective search. _Parallel Problem Solving from Nature — PPSN VIII_,
//!   LNCS 3242, 832–842.

pub mod configuration;

use crate::configuration::GaConfiguration;
use crate::error::GaError;
use crate::ibea::configuration::IbeaConfiguration;
use crate::multi_objective::pareto::{ParetoFront, ParetoIndividual};
use crate::nsga2::configuration::ObjectiveDirection;
use crate::observer::IbeaObserver;
use crate::operations::{crossover, mutation};
use crate::traits::{InitializationFn, LinearChromosome, VectorFitness};
use rand::Rng;
#[cfg(all(not(target_arch = "wasm32"), feature = "parallel"))]
use rayon::prelude::*;
use std::sync::Arc;
use std::time::Instant;

/// IBEA indicator-based multi-objective genetic algorithm orchestrator.
///
/// # Type Parameters
///
/// * `U` - Chromosome type implementing `ChromosomeT`.
///
/// # Examples
///
/// ```rust,no_run
/// use genetic_algorithms::ibea::IbeaGa;
/// use genetic_algorithms::ibea::configuration::IbeaConfiguration;
/// use genetic_algorithms::configuration::GaConfiguration;
/// use genetic_algorithms::chromosomes::Range as RangeChromosome;
///
/// let ibea_config = IbeaConfiguration::default();
/// let ga_config = GaConfiguration::default();
/// let engine = IbeaGa::<RangeChromosome<f64>>::new(ibea_config, ga_config);
/// ```
pub struct IbeaGa<U>
where
    U: LinearChromosome,
{
    /// IBEA-specific configuration.
    pub ibea_config: IbeaConfiguration,
    /// Base GA configuration (operators, limits).
    pub ga_config: GaConfiguration,
    /// Alleles template for initialization.
    pub alleles: Vec<U::Gene>,
    /// Initialization function.
    pub initialization_fn: Option<Arc<InitializationFn<U::Gene>>>,
    /// Optional structured lifecycle observer for IBEA-specific events.
    pub observer: Option<Arc<dyn IbeaObserver<U> + Send + Sync>>,
}

/// The indicator fitness of a population and what it was computed from.
struct IndicatorFitness {
    fitness: Vec<f64>,
    /// `indicators[i][j]` is I_eps+(i, j).
    indicators: Vec<Vec<f64>>,
    /// Scaling factor.
    c: f64,
}

impl<U> IbeaGa<U>
where
    U: LinearChromosome,
{
    /// Creates a new `IbeaGa` with the given configurations.
    pub fn new(ibea_config: IbeaConfiguration, ga_config: GaConfiguration) -> Self {
        IbeaGa {
            ibea_config,
            ga_config,
            alleles: Vec::new(),
            initialization_fn: None,
            observer: None,
        }
    }

    /// Attaches a structured lifecycle observer that receives IBEA-specific hooks.
    pub fn with_observer(mut self, obs: Arc<dyn IbeaObserver<U> + Send + Sync>) -> Self {
        self.observer = Some(obs);
        self
    }

    /// Dispatches an observer hook if an observer is attached. No-op when `self.observer` is `None`.
    #[inline]
    pub(crate) fn notify<F: FnOnce(&dyn IbeaObserver<U>)>(&self, f: F) {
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

    /// Validates configuration and returns a ready-to-run instance.
    pub fn build(self) -> Result<Self, GaError> {
        self.validate()?;
        Ok(self)
    }

    /// Validates the IBEA configuration.
    pub fn validate(&self) -> Result<(), GaError> {
        if self.ibea_config.num_objectives < 2 {
            return Err(GaError::InvalidIbeaConfiguration(
                "num_objectives must be >= 2 for indicator-based comparison".to_string(),
            ));
        }
        if self.ibea_config.population_size < 2 {
            return Err(GaError::InvalidIbeaConfiguration(
                "population_size must be >= 2".to_string(),
            ));
        }
        if self.initialization_fn.is_none() {
            return Err(GaError::InvalidIbeaConfiguration(
                "initialization_fn is required".to_string(),
            ));
        }
        if !self.ibea_config.objective_directions.is_empty()
            && self.ibea_config.objective_directions.len() != self.ibea_config.num_objectives
        {
            return Err(GaError::InvalidIbeaConfiguration(format!(
                "objective_directions length ({}) must match num_objectives ({})",
                self.ibea_config.objective_directions.len(),
                self.ibea_config.num_objectives
            )));
        }
        Ok(())
    }

    /// Computes the additive epsilon indicator I_eps+(a, b).
    ///
    /// I_eps+(a, b) = max_i { a_i - b_i } for minimization objectives.
    /// For maximization objectives, the delta is negated (b_i - a_i) so that
    /// a positive value still means "b needs to improve by that much."
    /// Returns 0.0 if a dominates b or is equal on all objectives.
    fn i_eps_plus(a: &[f64], b: &[f64], directions: &[ObjectiveDirection]) -> f64 {
        let mut max_eps = f64::NEG_INFINITY;
        for (idx, (ai, bi)) in a.iter().zip(b.iter()).enumerate() {
            let dir = directions
                .get(idx)
                .copied()
                .unwrap_or(ObjectiveDirection::Minimize);
            let delta = match dir {
                ObjectiveDirection::Minimize => ai - bi,
                ObjectiveDirection::Maximize => bi - ai,
            };
            if delta > max_eps {
                max_eps = delta;
            }
        }
        max_eps.max(0.0)
    }

    /// Computes indicator-based fitness for the population.
    ///
    /// Fitness F(x) = sum_{y in pop\{x}} -exp(-I_eps+(y, x) / c)
    /// where c = max |I_eps+| (scaling factor). Higher fitness = better.
    fn compute_indicator_fitness(
        population: &[ParetoIndividual<U>],
        directions: &[ObjectiveDirection],
    ) -> IndicatorFitness {
        let n = population.len();

        // Compute pairwise I_eps+ matrix
        let mut indicators = vec![vec![0.0f64; n]; n];
        let mut max_abs = 0.0f64;
        for i in 0..n {
            for j in 0..n {
                if i == j {
                    continue;
                }
                let val = Self::i_eps_plus(
                    &population[i].objectives,
                    &population[j].objectives,
                    directions,
                );
                indicators[i][j] = val;
                if val.abs() > max_abs {
                    max_abs = val.abs();
                }
            }
        }

        // Scaling factor c = max |I_eps+| (avoid division by zero)
        let c = if max_abs > 1e-12 { max_abs } else { 1.0 };

        // F(x) = sum_{y != x} -exp(-I_eps+(y, x) / c)
        let mut fitness = vec![0.0f64; n];
        for (i, fi) in fitness.iter_mut().enumerate() {
            let mut sum = 0.0;
            for (j, row) in indicators.iter().enumerate() {
                if i == j {
                    continue;
                }
                sum += (-row[i] / c).exp();
            }
            *fi = -sum;
        }

        IndicatorFitness {
            fitness,
            indicators,
            c,
        }
    }

    /// Performs environmental selection for IBEA.
    ///
    /// Iteratively removes the individual with the lowest indicator fitness until the
    /// population reaches `target_size`. After each removal, the others lose the term that
    /// the removed individual contributed to their fitness. Returns the number removed.
    fn environmental_selection(
        population: &mut Vec<ParetoIndividual<U>>,
        target_size: usize,
        indicator_fitness: IndicatorFitness,
    ) -> usize {
        let IndicatorFitness {
            mut fitness,
            indicators,
            c,
        } = indicator_fitness;
        let mut kept: Vec<usize> = (0..population.len()).collect();
        while kept.len() > target_size {
            let mut worst = 0;
            for k in 1..kept.len() {
                if fitness[kept[k]] < fitness[kept[worst]] {
                    worst = k;
                }
            }
            let removed = kept.remove(worst);
            for &i in &kept {
                fitness[i] += (-indicators[removed][i] / c).exp();
            }
        }
        let total_removed = population.len() - kept.len();
        let mut keep = vec![false; population.len()];
        for i in kept {
            keep[i] = true;
        }
        let mut keep = keep.into_iter();
        population.retain(|_| keep.next().unwrap_or(false));
        total_removed
    }
}

impl<U> IbeaGa<U>
where
    U: LinearChromosome
        + mutation::ValueMutable
        + VectorFitness
        + crate::traits::RealValuedMutation,
{
    /// Initializes the population with random chromosomes and evaluates objectives in parallel.
    fn initialize_population(&self) -> Result<Vec<ParetoIndividual<U>>, GaError> {
        let init_fn = self.initialization_fn.as_ref().ok_or_else(|| {
            GaError::InitializationError("No initialization function set".to_string())
        })?;

        let pop_size = self.ibea_config.population_size;
        let genes_per_chrom = match self.ga_config.limit_configuration.chromosome_length {
            crate::chromosomes::ChromosomeLength::Fixed(n) => n,
            crate::chromosomes::ChromosomeLength::Variable { .. } => {
                return Err(GaError::InvalidIbeaConfiguration(
                    "ChromosomeLength::Variable is not yet supported (Phase 52). Use ChromosomeLength::Fixed.".into(),
                ));
            }
        };

        let alleles = if self.alleles.is_empty() {
            None
        } else {
            Some(self.alleles.as_slice())
        };

        let chromosomes: Vec<U> = crate::traits::initialize_chromosomes(
            pop_size,
            genes_per_chrom,
            alleles,
            init_fn,
            None,
            0,
        );

        #[cfg(all(not(target_arch = "wasm32"), feature = "parallel"))]
        let population: Vec<ParetoIndividual<U>> = chromosomes
            .into_par_iter()
            .map(|mut chrom| {
                chrom.calculate_fitness();
                let objectives = chrom.fitness_values().to_vec();
                ParetoIndividual::new(chrom, objectives)
            })
            .collect();
        #[cfg(any(target_arch = "wasm32", not(feature = "parallel")))]
        let population: Vec<ParetoIndividual<U>> = chromosomes
            .into_iter()
            .map(|mut chrom| {
                chrom.calculate_fitness();
                let objectives = chrom.fitness_values().to_vec();
                ParetoIndividual::new(chrom, objectives)
            })
            .collect();

        Ok(population)
    }

    /// Produces offspring chromosomes via binary tournament selection from population,
    /// followed by crossover + mutation on each selected pair.
    fn create_offspring(
        &self,
        population: &[ParetoIndividual<U>],
        gen: usize,
    ) -> Result<Vec<ParetoIndividual<U>>, GaError> {
        let pop_size = self.ibea_config.population_size;
        let mut rng = crate::rng::make_rng();
        let n = population.len();

        let crossover_config = self.ga_config.crossover_configuration;
        let mutation_config = self.ga_config.mutation_configuration;
        let crossover_prob = crossover_config.probability_max.unwrap_or(1.0);
        let mut_prob = mutation_config.probability_max.unwrap_or(0.1);

        let mut offspring: Vec<U> = Vec::with_capacity(pop_size);
        let pairs_needed = (pop_size + 1).div_ceil(2);

        for _ in 0..pairs_needed {
            let p1_idx = rng.random_range(0..n);
            let p2_idx = rng.random_range(0..n);
            let parent_a = &population[p1_idx].chromosome;
            let parent_b = &population[p2_idx].chromosome;

            let p: f64 = rng.random();
            let children = if p <= crossover_prob {
                crossover::factory(parent_a, parent_b, crossover_config)?
            } else {
                vec![parent_a.clone(), parent_b.clone()]
            };

            for (mut child, parent) in children
                .into_iter()
                .zip([p1_idx, p2_idx].into_iter().cycle())
            {
                let mp: f64 = rng.random();
                if mp <= mut_prob {
                    crate::operations::mutation::context::mutate_in_context(
                        &mutation_config.method,
                        &mut child,
                        &crate::operations::mutation::context::MutationContext {
                            population_size: population.len(),
                            individual_at: &|i| &population[i].chromosome,
                            parent,
                            generation: gen,
                            max_generations: self.ibea_config.max_generations,
                            chromosome_length: self.ga_config.limit_configuration.chromosome_length,
                        },
                    )?;
                }
                offspring.push(child);
                if offspring.len() >= pop_size {
                    break;
                }
            }
        }

        #[cfg(all(not(target_arch = "wasm32"), feature = "parallel"))]
        let evaluated: Vec<ParetoIndividual<U>> = offspring
            .into_par_iter()
            .map(|mut chrom| {
                chrom.calculate_fitness();
                let objectives = chrom.fitness_values().to_vec();
                ParetoIndividual::new(chrom, objectives)
            })
            .collect();
        #[cfg(any(target_arch = "wasm32", not(feature = "parallel")))]
        let evaluated: Vec<ParetoIndividual<U>> = offspring
            .into_iter()
            .map(|mut chrom| {
                chrom.calculate_fitness();
                let objectives = chrom.fitness_values().to_vec();
                ParetoIndividual::new(chrom, objectives)
            })
            .collect();

        Ok(evaluated)
    }
    /// Runs the IBEA algorithm and returns the Pareto front.
    ///
    /// 1. Validate configuration.
    /// 2. Initialize population, evaluate objectives.
    /// 3. For each generation:
    ///    a. Compute indicator fitness (pairwise I_eps+).
    ///    b. Notify `on_indicator_fitness_assigned`.
    ///    c. Environmental selection: iteratively remove lowest-fitness individuals.
    ///    d. Notify `on_environmental_selection`.
    ///    e. Create offspring via binary tournament + crossover + mutation.
    ///    f. Evaluate offspring, merge into population.
    /// 4. Post-hoc non-dominated sort; return rank-0 as ParetoFront.
    pub fn run(&mut self) -> Result<ParetoFront<U>, GaError> {
        self.validate()?;
        crate::rng::set_seed(self.ga_config.rng_seed);

        let pop_size = self.ibea_config.population_size;
        let max_gens = self.ibea_config.max_generations;
        let directions = self.ibea_config.effective_directions();

        let mut population = self.initialize_population()?;

        // Runtime objective-count guard
        if let Some(first) = population.first() {
            let got = first.chromosome.fitness_values().len();
            if got != self.ibea_config.num_objectives {
                return Err(GaError::InvalidIbeaConfiguration(format!(
                    "Expected {} objectives from fitness_values(), got {}",
                    self.ibea_config.num_objectives, got
                )));
            }
        }

        for gen in 0..max_gens {
            // (a) Create offspring via binary tournament + crossover + mutation, and let them
            // compete with their parents
            let mut offspring = self.create_offspring(&population, gen)?;
            population.append(&mut offspring);

            // Timing for observers
            let t_fitness: Option<Instant> = if self.observer.is_some() {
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

            // (b) Compute indicator fitness
            let fitness = Self::compute_indicator_fitness(&population, &directions);

            // (c) Notify observer -- on_indicator_fitness_assigned
            if let Some(start) = t_fitness {
                self.notify(|obs| {
                    obs.on_indicator_fitness_assigned(
                        gen,
                        start.elapsed().as_secs_f64() * 1000.0,
                        population.len(),
                    )
                });
            }

            // (d) Environmental selection: remove the worst individuals
            let removed = Self::environmental_selection(&mut population, pop_size, fitness);

            // (e) Notify observer -- on_environmental_selection
            self.notify(|obs| obs.on_environmental_selection(gen, population.len(), removed));
        }

        // Post-hoc non-dominated sort over final population -> ParetoFront
        let obj_slices: Vec<&[f64]> = population
            .iter()
            .map(|ind| ind.objectives.as_slice())
            .collect();
        let fronts = crate::multi_objective::non_dominated_sort::non_dominated_sort_with_directions(
            &obj_slices,
            &directions,
        );
        let mut ranks = vec![0usize; population.len()];
        crate::multi_objective::non_dominated_sort::assign_ranks(&mut ranks, &fronts);
        for (i, &r) in ranks.iter().enumerate() {
            population[i].rank = r;
        }
        let front_individuals: Vec<ParetoIndividual<U>> =
            population.into_iter().filter(|ind| ind.rank == 0).collect();
        Ok(ParetoFront::new(front_individuals))
    }
}
