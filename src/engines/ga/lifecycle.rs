//! Extracted from src/engines/ga.rs in phase 69-04 — init_population, initialize_random, initialize_with_seeds.

use super::*;
use crate::niching::genotype::differing_genes;

impl<U> Ga<U>
where
    U: LinearChromosome
        + Send
        + Sync
        + 'static
        + Clone
        + Debug
        + mutation::ValueMutable
        + MaybeSerialize
        + MaybeDeserialize
        + OperatorCompat,
    U::Gene: 'static + Debug,
{
    /// Randomly initializes the population using the provided initialization function.
    ///
    /// Behavior:
    /// - Validates configuration and alleles before starting.
    /// - Creates and evaluates chromosomes in parallel using rayon.
    /// - Sets the internal `population` with the collected chromosomes.
    pub fn initialization(&mut self) -> Result<&mut Self, GaError>
    where
        U: LinearChromosome + Send + Sync + 'static + Clone,
    {
        // Before starting initialization, verify that initializer is set
        if self.initialization_fn.is_none() {
            return Err(GaError::InitializationError(
                "No initialization function set".to_string(),
            ));
        }

        // Validate configuration
        ValidatorFactory::validate::<U>(Some(&self.configuration), None, Some(&self.alleles))?;

        // Every draw of the initial population and its repair comes from the stream of
        // generation 0, stage Init. The method is public, so a caller who runs it outside
        // `run()` gets the same seeded streams.
        {
            let _g = self.rng_streams().stage(0, Stage::Init);

            // Delegate to seed-aware or standard init
            if self.seeds.is_some() {
                self.initialize_with_seeds()?;
            } else {
                self.initialize_random()?;
            }

            // Apply repair operator to initial population if configured
            if let Some(ref repair_op) = self.repair_operator {
                for c in self.population.chromosomes.iter_mut() {
                    repair_op(c)?;
                    c.calculate_fitness();
                }
            }
        }

        Ok(self)
    }

    /// Creates a random initial population (no seeds).
    fn initialize_random(&mut self) -> Result<(), GaError>
    where
        U: LinearChromosome + Send + Sync + 'static + Clone,
    {
        let population_size = self.configuration.limit_configuration.population_size;
        let chromosome_length = self.configuration.limit_configuration.chromosome_length;
        let init_fn = self.initialization_fn.as_ref().unwrap();
        // In batch mode `fitness_fn` is None; pass None to initialize_chromosomes_par
        // so chromosomes start with default 0.0 fitness — batch_evaluate runs afterward
        // to assign correct values.
        let fitness_fn = self.fitness_fn.as_ref();

        let chromosomes = match chromosome_length {
            crate::chromosomes::ChromosomeLength::Fixed(length) => {
                crate::traits::common::initialize_chromosomes_par_with_template::<U>(
                    population_size,
                    length,
                    if self.alleles.is_empty() {
                        None
                    } else {
                        Some(&self.alleles)
                    },
                    init_fn,
                    fitness_fn,
                    0,
                    self.chromosome_template.as_ref(),
                )
            }
            crate::chromosomes::ChromosomeLength::Variable { min, max } => {
                // For variable-length chromosomes, each individual gets a random
                // length sampled uniformly from [min, max].
                // Decision: pass sampled length as genes_per_chromosome to init_fn
                // (per Phase 52 discussion log — zero changes to init_fn signature).
                let alleles_ref: Option<&[U::Gene]> = if self.alleles.is_empty() {
                    None
                } else {
                    Some(self.alleles.as_slice())
                };
                // In batch mode fitness_fn is None; ff_opt carries the optional reference
                let ff = fitness_fn.cloned();
                // Every individual starts as a blank clone of the template, when there is one.
                let template = self.chromosome_template.as_ref();

                // One stream per individual, keyed by its index (the length draw, `init_fn` and
                // the fitness all draw from it). Outside a seeded run the fork is a no-op.
                let (items, _fork) = crate::rng::fork();

                #[cfg(all(not(target_arch = "wasm32"), feature = "parallel"))]
                let result: Vec<U> = (0..population_size)
                    .into_par_iter()
                    .map(|index| {
                        let _item = items.enter(index);
                        let len = {
                            let mut rng = crate::rng::make_rng();
                            rng.random_range(min..=max)
                        };
                        let genes = init_fn(len, alleles_ref);
                        let mut c = crate::traits::common::blank_chromosome(template);
                        c.set_dna(std::borrow::Cow::Owned(genes));
                        if let Some(ref ff_arc) = ff {
                            let ff_clone = std::sync::Arc::clone(ff_arc);
                            c.set_fitness_fn(move |dna| ff_clone(dna));
                        }
                        c.calculate_fitness();
                        c.set_age(0);
                        c
                    })
                    .collect();
                #[cfg(any(target_arch = "wasm32", not(feature = "parallel")))]
                let result: Vec<U> = (0..population_size)
                    .map(|index| {
                        let _item = items.enter(index);
                        let len = {
                            let mut rng = crate::rng::make_rng();
                            rng.random_range(min..=max)
                        };
                        let genes = init_fn(len, alleles_ref);
                        let mut c = crate::traits::common::blank_chromosome(template);
                        c.set_dna(std::borrow::Cow::Owned(genes));
                        if let Some(ref ff_arc) = ff {
                            let ff_clone = std::sync::Arc::clone(ff_arc);
                            c.set_fitness_fn(move |dna| ff_clone(dna));
                        }
                        c.calculate_fitness();
                        c.set_age(0);
                        c
                    })
                    .collect();
                result
            }
        };

        // Set population directly (with_population is consuming, so we assign inline)
        let new_population = Population::new(chromosomes);
        if self.configuration.selection_configuration.number_of_couples == 0 {
            self.configuration.selection_configuration.number_of_couples =
                new_population.size() / 2;
        }
        self.population = new_population;

        Ok(())
    }

    /// Initializes the population with pre-evaluated seeds placed at the front.
    ///
    /// Seeds are moved into the population in order, then remaining slots are
    /// filled with randomly generated chromosomes. Fill chromosomes are
    /// genotypically deduplicated against all existing seeds (and prior fills),
    /// using the same DNA comparison pattern as HallOfFame.
    ///
    /// When a HallOfFame is configured, seeds and fill chromosomes are both
    /// evaluated for archive entry during initialization (generation 0).
    ///
    /// WASM compatible: seed placement and dedup are pure data operations.
    fn initialize_with_seeds(&mut self) -> Result<(), GaError>
    where
        U: LinearChromosome + Send + Sync + 'static + Clone,
    {
        if self.initialization_fn.is_none() {
            return Err(GaError::InitializationError(
                "No initialization function set".to_string(),
            ));
        }

        let seeds = self.seeds.take().unwrap();
        let population_size = self.configuration.limit_configuration.population_size;
        let fill_count = population_size - seeds.len();
        let length = match self.configuration.limit_configuration.chromosome_length {
            crate::chromosomes::ChromosomeLength::Fixed(n) => n,
            crate::chromosomes::ChromosomeLength::Variable { .. } => {
                return Err(GaError::ConfigurationError(
                    "ChromosomeLength::Variable is not yet supported (Phase 52). Use ChromosomeLength::Fixed.".into(),
                ));
            }
        };
        let init_fn = self.initialization_fn.as_ref().unwrap();
        // In batch mode `fitness_fn` is None — chromosomes start with default fitness;
        // batch_evaluate runs afterward to assign correct values.
        let fitness_fn = self.fitness_fn.as_ref();

        // Step 1: Collect seed DNA for dedup comparison
        let seed_dnas: Vec<&[U::Gene]> = seeds.iter().map(|s| s.dna()).collect();

        // Step 2: Generate random fill with genotypic dedup against seeds
        let mut fill_chromosomes: Vec<U> = Vec::with_capacity(fill_count);
        // Use sequential generation for dedup (parallel would make retry logic complex)
        // Use a max retry bound to prevent infinite loop in degenerate cases
        let max_attempts = fill_count * 10;
        let mut attempts = 0;

        while fill_chromosomes.len() < fill_count && attempts < max_attempts {
            attempts += 1;

            // Generate one random chromosome using the initialization function
            let genes = init_fn(
                length,
                if self.alleles.is_empty() {
                    None
                } else {
                    Some(&self.alleles)
                },
            );
            let mut new_chromosome =
                crate::traits::common::blank_chromosome(self.chromosome_template.as_ref());
            new_chromosome.set_dna(std::borrow::Cow::Owned(genes));

            // Check genotypic uniqueness against seed DNAs.
            // A custom gene type is compared by id, which means nothing when the alleles share
            // ids. Then the check is skipped: the random initializer produces statistically
            // unique chromosomes in practice.
            let new_dna = new_chromosome.dna();

            let ids_are_unique = {
                let mut seen = std::collections::HashSet::new();
                self.alleles.iter().all(|g| seen.insert(g.id()))
            };

            if ids_are_unique {
                let is_new = |existing: &[U::Gene]| differing_genes(new_dna, existing) > 0;
                if !seed_dnas.iter().all(|dna| is_new(dna))
                    || !fill_chromosomes.iter().all(|c| is_new(c.dna()))
                {
                    continue; // Discard and retry
                }
            }

            // Set fitness function and evaluate (skipped in batch mode — fitness_fn is None)
            if let Some(ff) = fitness_fn {
                let ff_clone = Arc::clone(ff);
                new_chromosome.set_fitness_fn(move |genes| ff_clone(genes));
            }
            new_chromosome.calculate_fitness();
            new_chromosome.set_age(0);

            fill_chromosomes.push(new_chromosome);
        }

        if fill_chromosomes.len() < fill_count {
            return Err(GaError::InitializationError(format!(
                "Failed to generate {} unique random chromosomes (max attempts {} reached). \
                 Try reducing the number of seeds or increasing population_size.",
                fill_count, max_attempts,
            )));
        }

        // Step 3: Build population: seeds placed first, then fill
        let mut all_chromosomes: Vec<U> = Vec::with_capacity(population_size);
        all_chromosomes.extend(seeds); // Seeds first (trusted fitness)
        all_chromosomes.extend(fill_chromosomes); // Fill (evaluated)

        let new_population = Population::new(all_chromosomes);
        if self.configuration.selection_configuration.number_of_couples == 0 {
            self.configuration.selection_configuration.number_of_couples =
                new_population.size() / 2;
        }
        self.population = new_population;

        // Step 4: Admit seeds to Hall of Fame if configured (per D-08)
        if let Some(ref mut hof) = self.hall_of_fame {
            hof.goal = self.configuration.limit_configuration.goal();
            for c in self.population.chromosomes.iter() {
                hof.try_insert(c, 0); // Generation 0: initialization
            }
        }

        Ok(())
    }
}
