//! Constraint handling shared by both run loops of `Ga` (phase 91): penalties, Deb's feasibility rules and the best-so-far update.

use super::*;

impl<U> Ga<U>
where
    U: LinearChromosome,
    U::Gene: Debug,
{
    /// Sum of the constraint functions over the DNA; `0.0` without constraint functions.
    pub(crate) fn violation(&self, chromosome: &U) -> f64 {
        match self.constraint_fns {
            Some(ref fns) => {
                let dna = chromosome.dna();
                fns.iter().map(|f| f(dna)).sum()
            }
            None => 0.0,
        }
    }

    /// True when constraint functions and `ConstraintHandling::FeasibilityRules` are both set.
    fn rules_active(&self) -> bool {
        self.constraint_fns.is_some()
            && self.constraint_handling == Some(ConstraintHandling::FeasibilityRules)
    }

    /// True when the fitness of the stored best can stop being comparable from
    /// one generation to the next: constraint functions are set and either the
    /// feasibility rules are on or the penalty strategy is Adaptive.
    pub(crate) fn best_is_repriced(&self) -> bool {
        self.constraint_fns.is_some()
            && (self.rules_active()
                || matches!(self.penalty_strategy, PenaltyStrategy::Adaptive { .. }))
    }

    /// Violation the feasibility rules see: `0.0` unless the rules are active.
    ///
    /// With the rules active it is the total violation clamped at `0.0` from
    /// below. A NaN total counts as infeasible and maps to infinity, so an
    /// unmeasurable constraint can never make an individual feasible.
    pub(crate) fn rule_violation(&self, chromosome: &U) -> f64 {
        if !self.rules_active() {
            return 0.0;
        }
        let violation = self.violation(chromosome);
        if violation.is_nan() {
            f64::INFINITY
        } else {
            violation.max(0.0)
        }
    }

    /// Sets each fitness through `constraints::penalize`, the function local search uses too.
    ///
    /// No-op without constraint functions. It does not look at the feasibility
    /// rules, because local search compares against penalised values.
    pub(crate) fn penalise(&self, chromosomes: &mut [U], generation: usize) {
        if self.constraint_fns.is_none() {
            return;
        }
        let problem_solving = self.configuration.limit_configuration.problem_solving;
        for c in chromosomes.iter_mut() {
            let penalized = crate::constraints::penalize(
                c.fitness(),
                self.violation(c),
                &self.penalty_strategy,
                generation,
                self.penalty_coefficient,
                problem_solving,
            );
            c.set_fitness(penalized);
        }
    }

    /// Deb's feasibility rules over the whole population (D-05).
    ///
    /// Feasible fitness is never written. An infeasible individual gets the
    /// worst feasible fitness moved away from the best by its violation, so it
    /// ranks strictly below every feasible one and infeasible individuals are
    /// ordered by violation. Applying the rules twice gives the same result.
    pub(crate) fn apply_feasibility_rules(&mut self) {
        if !self.rules_active() {
            return;
        }
        let problem_solving = self.configuration.limit_configuration.problem_solving;
        let target = self
            .configuration
            .limit_configuration
            .fitness_target
            .unwrap_or(0.0);
        let violations: Vec<f64> = self
            .population
            .chromosomes
            .iter()
            .map(|c| self.rule_violation(c))
            .collect();

        // Worst feasible fitness in the problem's direction (D-06); NaN is ignored.
        let mut worst: Option<f64> = None;
        let mut longest = 0usize;
        for (c, &v) in self.population.chromosomes.iter().zip(violations.iter()) {
            longest = longest.max(c.dna().len());
            let f = c.fitness();
            if v > 0.0 || f.is_nan() {
                continue;
            }
            worst = Some(match (worst, problem_solving) {
                (None, _) => f,
                (Some(w), ProblemSolving::Maximization) => w.min(f),
                (Some(w), ProblemSolving::Minimization) => w.max(f),
                (Some(w), ProblemSolving::FixedFitness) => {
                    if (f - target).abs() > (w - target).abs() {
                        f
                    } else {
                        w
                    }
                }
            });
        }
        let has_feasible = worst.is_some();
        let mut base = match (worst, problem_solving) {
            // Farthest from the target, on the high side (worse for elitism and survivors).
            (Some(w), ProblemSolving::FixedFitness) => target + (w - target).abs(),
            (Some(w), _) => w,
            (None, ProblemSolving::FixedFitness) => target,
            (None, _) => 0.0,
        };
        // Parsimony pressure shifts fitness by up to this much during survivor selection.
        if has_feasible {
            if let Some(length_penalty) = self.configuration.length_penalty {
                let shift = length_penalty.abs() * longest as f64;
                if problem_solving == ProblemSolving::Maximization {
                    base -= shift;
                } else {
                    base += shift;
                }
            }
        }

        let maximising = problem_solving == ProblemSolving::Maximization;
        for (c, &v) in self
            .population
            .chromosomes
            .iter_mut()
            .zip(violations.iter())
        {
            if v > 0.0 {
                // A tiny violation must not round to a tie with the feasible group.
                let value = if maximising {
                    (base - v).min(base.next_down())
                } else {
                    (base + v).max(base.next_up())
                };
                c.set_fitness(value);
            }
        }
    }

    /// Adds the offspring to the population, then applies the feasibility rules.
    pub(crate) fn merge_offspring(&mut self, offspring: &mut Vec<U>) {
        self.population.add_chromosomes(offspring);
        self.apply_feasibility_rules();
    }

    /// The best-so-far update of both run loops; returns whether the stored best changed.
    ///
    /// `values[i]` is the fitness on which chromosome `i` is judged. With the
    /// rules active a candidate beats another when its violation is lower, or
    /// when both are feasible and its fitness is strictly better (D-07).
    /// Without the rules every violation is `0.0`, so only fitness decides.
    pub(crate) fn update_best(&mut self, values: &[f64]) -> bool {
        if values.is_empty() {
            return false;
        }
        let problem_solving = self.configuration.limit_configuration.problem_solving;
        let violations: Vec<f64> = if self.rules_active() {
            self.population
                .chromosomes
                .iter()
                .map(|c| self.rule_violation(c))
                .collect()
        } else {
            Vec::new()
        };
        let violation_of = |i: usize| violations.get(i).copied().unwrap_or(0.0);
        let beats = |a_violation: f64, a_fitness: f64, b_violation: f64, b_fitness: f64| {
            if a_violation != b_violation {
                a_violation < b_violation
            } else if a_violation > 0.0 {
                false
            } else {
                match problem_solving {
                    ProblemSolving::Maximization | ProblemSolving::FixedFitness => {
                        a_fitness > b_fitness
                    }
                    ProblemSolving::Minimization => a_fitness < b_fitness,
                }
            }
        };

        let mut best_idx = 0usize;
        for k in 1..values.len() {
            if beats(
                violation_of(k),
                values[k],
                violation_of(best_idx),
                values[best_idx],
            ) {
                best_idx = k;
            }
        }

        let replace = if !self.population.best_chromosome_is_set {
            true
        } else {
            beats(
                violation_of(best_idx),
                values[best_idx],
                self.rule_violation(&self.population.best_chromosome),
                self.population.best_chromosome.fitness(),
            )
        };
        if replace {
            let mut best = self.population.chromosomes[best_idx].clone();
            best.set_fitness(values[best_idx]);
            self.population.best_chromosome = best;
            self.population.best_chromosome_is_set = true;
        }
        replace
    }

    /// Calculates the fitness of the starting population and picks its best.
    ///
    /// With constraint functions the population is then scored once: penalty
    /// first, then the feasibility rules, and the best is picked again on the
    /// scored values (`Population::fitness_calculation` picks it on raw fitness).
    ///
    /// A population that has been through a run before (`resumed`, or its
    /// `best_chromosome_is_set` is already true: a second `run()`, a population
    /// assigned from another run) holds fitness whose pricing is unknown: a
    /// checkpoint does not say how it was penalised, or whether niching shared
    /// it. With constraint functions it is therefore evaluated again, the stored
    /// best included, and scored once. Without constraint functions nothing is
    /// evaluated again.
    pub(crate) fn score_initial_population(&mut self, resumed: bool) -> Result<(), GaError> {
        let problem_solving = self.configuration.limit_configuration.problem_solving;
        let threads = self.configuration.number_of_threads;
        let has_constraints = self.constraint_fns.is_some();
        let prior = has_constraints && (resumed || self.population.best_chromosome_is_set);
        let had_best = prior && self.population.best_chromosome_is_set;

        if prior {
            self.reevaluate_loaded_population(had_best, threads, problem_solving)?;
        } else {
            self.population
                .fitness_calculation(threads, problem_solving);
        }
        if !has_constraints {
            return Ok(());
        }

        // Bootstrap the Adaptive coefficient: it stays 0.0 until the first run.
        if let PenaltyStrategy::Adaptive {
            initial_coefficient,
            ..
        } = self.penalty_strategy
        {
            if self.penalty_coefficient == 0.0 {
                self.penalty_coefficient = initial_coefficient;
            }
        }

        // `age` restarts at 0 in every run, so a loaded population competes with
        // offspring priced at generation 1 and is priced at generation 1 too.
        let generation = usize::from(prior);
        let mut chromosomes = std::mem::take(&mut self.population.chromosomes);
        if had_best {
            // The stored best was appended before the evaluation; it is last.
            let mut best = chromosomes.pop().expect("the stored best was appended");
            self.penalise(std::slice::from_mut(&mut best), generation);
            self.population.best_chromosome = best;
            self.population.best_chromosome_is_set = true;
        } else {
            self.population.best_chromosome_is_set = false;
        }
        self.penalise(&mut chromosomes, generation);
        self.population.chromosomes = chromosomes;
        self.apply_feasibility_rules();
        let values: Vec<f64> = self
            .population
            .chromosomes
            .iter()
            .map(|c| c.fitness())
            .collect();
        self.update_best(&values);
        Ok(())
    }

    /// Evaluates a loaded or reused population again, with the stored best appended last.
    ///
    /// Chromosomes skip their fitness function when serialised, so the
    /// engine's own function (or the batch evaluator) is installed, never the
    /// default one, which returns 0.0. Does nothing to the fitness when neither
    /// exists: the population then keeps whatever it holds.
    fn reevaluate_loaded_population(
        &mut self,
        had_best: bool,
        threads: usize,
        problem_solving: ProblemSolving,
    ) -> Result<(), GaError> {
        if had_best {
            let best = self.population.best_chromosome.clone();
            self.population.chromosomes.push(best);
        }
        if let Some(evaluator) = self.batch_evaluator.as_ref().map(Arc::clone) {
            let cache = self.fitness_cache.as_ref().map(Arc::clone);
            if let Err(e) =
                batch::batch_evaluate(evaluator, cache, &mut self.population.chromosomes)
            {
                if had_best {
                    self.population.chromosomes.pop();
                }
                return Err(e);
            }
        } else if let Some(fitness_fn) = self.fitness_fn.as_ref().map(Arc::clone) {
            for c in self.population.chromosomes.iter_mut() {
                let ff = Arc::clone(&fitness_fn);
                c.set_fitness_fn(move |genes| ff(genes));
                c.set_fitness(f64::NAN);
            }
            // Evaluates exactly the NaN fitness set above.
            self.population
                .fitness_calculation(threads, problem_solving);
        }
        Ok(())
    }

    /// Scores the individuals an extension strategy changed (D-05).
    ///
    /// Every individual whose fitness is NaN is recalculated, as before. With
    /// constraint functions, each recalculated individual and each one at index
    /// `kept` or later (regrown after the strategy ran) is penalised exactly
    /// once with `generation`; the others keep the fitness they had. The
    /// feasibility rules then run over the whole population.
    pub(crate) fn rescore_after_extension(&mut self, kept: usize, generation: usize) {
        let constrained = self.constraint_fns.is_some();
        let mut chromosomes = std::mem::take(&mut self.population.chromosomes);
        for (index, c) in chromosomes.iter_mut().enumerate() {
            let recalculated = c.fitness().is_nan();
            if recalculated {
                c.calculate_fitness();
            }
            if constrained && (recalculated || index >= kept) {
                self.penalise(std::slice::from_mut(c), generation);
            }
        }
        self.population.chromosomes = chromosomes;
        self.apply_feasibility_rules();
    }
}

/// Writes the un-shared fitness kept before niching back, in order, and empties `unshared`.
///
/// An empty vector means there is nothing to do, which is always the case
/// without constraint functions. A free function because the extension
/// configuration is borrowed from the engine when it is called.
pub(crate) fn restore_unshared<U>(chromosomes: &mut [U], unshared: &mut Vec<f64>)
where
    U: LinearChromosome,
{
    for (c, fitness) in chromosomes.iter_mut().zip(unshared.drain(..)) {
        c.set_fitness(fitness);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chromosomes::Range as RangeChromosome;
    use crate::genotypes::Range as RangeGene;
    use crate::traits::ChromosomeT;

    type Chrom = RangeChromosome<f64>;

    /// Violation is the magnitude of the first gene above 1.0.
    fn excess(dna: &[RangeGene<f64>]) -> f64 {
        (dna[0].value.abs() - 1.0).max(0.0)
    }

    fn ga_with(problem_solving: ProblemSolving, rules: bool) -> Ga<Chrom> {
        let ga: Ga<Chrom> = Ga::new()
            .with_problem_solving(problem_solving)
            .with_constraint_fns(vec![excess]);
        if rules {
            ga.with_constraint_handling(ConstraintHandling::FeasibilityRules)
        } else {
            ga
        }
    }

    /// A chromosome whose first gene is `value` and whose fitness is set by hand.
    fn chrom(value: f64, fitness: f64) -> Chrom {
        let mut c = Chrom::new();
        c.set_dna(std::borrow::Cow::Owned(vec![RangeGene::new(
            0,
            vec![(-10.0, 10.0)],
            value,
        )]));
        c.set_fitness(fitness);
        c
    }

    fn fitnesses(ga: &Ga<Chrom>) -> Vec<f64> {
        ga.population
            .chromosomes
            .iter()
            .map(|c| c.fitness())
            .collect()
    }

    #[test]
    fn rules_in_max_put_infeasible_below_the_minimum_feasible() {
        let mut ga = ga_with(ProblemSolving::Maximization, true);
        ga.population = Population::new(vec![
            chrom(0.5, 3.0),
            chrom(0.5, 7.0),
            chrom(2.0, 100.0),
            chrom(5.0, 100.0),
        ]);
        ga.apply_feasibility_rules();
        let f = fitnesses(&ga);
        assert_eq!((f[0], f[1]), (3.0, 7.0));
        assert!(f[2] < 3.0 && f[3] < 3.0);
        // ordered by violation: 1.0 beats 4.0
        assert!(f[2] > f[3]);
    }

    #[test]
    fn rules_in_min_put_infeasible_above_the_maximum_feasible() {
        let mut ga = ga_with(ProblemSolving::Minimization, true);
        ga.population = Population::new(vec![
            chrom(0.5, 3.0),
            chrom(0.5, 7.0),
            chrom(2.0, -100.0),
            chrom(5.0, -100.0),
        ]);
        ga.apply_feasibility_rules();
        let f = fitnesses(&ga);
        assert!(f[2] > 7.0 && f[3] > 7.0);
        assert!(f[2] < f[3]);
    }

    #[test]
    fn rules_in_fixed_fitness_place_infeasible_farther_than_any_feasible() {
        let mut ga: Ga<Chrom> = Ga::new()
            .with_problem_solving(ProblemSolving::FixedFitness)
            .with_fitness_target(10.0)
            .with_constraint_fns(vec![excess])
            .with_constraint_handling(ConstraintHandling::FeasibilityRules);
        ga.population = Population::new(vec![
            chrom(0.5, 9.0),
            chrom(0.5, 14.0),
            chrom(2.0, 10.0),
            chrom(5.0, 10.0),
        ]);
        ga.apply_feasibility_rules();
        let f = fitnesses(&ga);
        let farthest_feasible = 4.0;
        assert!((f[2] - 10.0).abs() > farthest_feasible);
        assert!((f[3] - 10.0).abs() > farthest_feasible);
        assert!((f[2] - 10.0).abs() < (f[3] - 10.0).abs());
    }

    #[test]
    fn all_feasible_changes_no_bit() {
        for ps in [ProblemSolving::Maximization, ProblemSolving::Minimization] {
            let mut ga = ga_with(ps, true);
            ga.population =
                Population::new(vec![chrom(0.5, 3.0), chrom(0.5, -0.0), chrom(1.0, 7.5)]);
            let before: Vec<u64> = fitnesses(&ga).iter().map(|f| f.to_bits()).collect();
            ga.apply_feasibility_rules();
            let after: Vec<u64> = fitnesses(&ga).iter().map(|f| f.to_bits()).collect();
            assert_eq!(before, after);
        }
    }

    #[test]
    fn all_infeasible_orders_by_violation() {
        let mut ga = ga_with(ProblemSolving::Maximization, true);
        ga.population = Population::new(vec![chrom(5.0, 50.0), chrom(2.0, -50.0), chrom(3.0, 0.0)]);
        ga.apply_feasibility_rules();
        let f = fitnesses(&ga);
        assert!(f[1] > f[2] && f[2] > f[0]);
        assert_eq!(f[1], -1.0);

        let mut ga = ga_with(ProblemSolving::Minimization, true);
        ga.population = Population::new(vec![chrom(5.0, 50.0), chrom(2.0, -50.0), chrom(3.0, 0.0)]);
        ga.apply_feasibility_rules();
        let f = fitnesses(&ga);
        assert!(f[1] < f[2] && f[2] < f[0]);
    }

    #[test]
    fn tiny_violation_ranks_strictly_below_equal_fitness_feasible() {
        fn tiny(dna: &[RangeGene<f64>]) -> f64 {
            if dna[0].value > 5.0 {
                1e-300
            } else {
                0.0
            }
        }
        for ps in [ProblemSolving::Maximization, ProblemSolving::Minimization] {
            let mut ga: Ga<Chrom> = Ga::new()
                .with_problem_solving(ps)
                .with_constraint_fns(vec![tiny])
                .with_constraint_handling(ConstraintHandling::FeasibilityRules);
            ga.population =
                Population::new(vec![chrom(0.5, 100.0), chrom(0.5, 100.0), chrom(6.0, 0.0)]);
            ga.apply_feasibility_rules();
            let f = fitnesses(&ga);
            assert_eq!(f[0], f[1], "equal feasible fitness stays equal");
            match ps {
                ProblemSolving::Maximization => assert!(f[2] < 100.0),
                _ => assert!(f[2] > 100.0),
            }
        }
    }

    #[test]
    fn nan_violation_counts_as_infeasible_and_ranks_last() {
        fn nan_for_ten(dna: &[RangeGene<f64>]) -> f64 {
            if dna[0].value == 10.0 {
                f64::NAN
            } else {
                excess(dna)
            }
        }
        let mut ga: Ga<Chrom> = Ga::new()
            .with_problem_solving(ProblemSolving::Maximization)
            .with_constraint_fns(vec![nan_for_ten])
            .with_constraint_handling(ConstraintHandling::FeasibilityRules);
        ga.population = Population::new(vec![chrom(0.5, 1.0), chrom(2.0, 5.0), chrom(10.0, 99.0)]);
        assert_eq!(
            ga.rule_violation(&ga.population.chromosomes[2]),
            f64::INFINITY
        );
        ga.apply_feasibility_rules();
        let f = fitnesses(&ga);
        assert_eq!(f[0], 1.0);
        assert!(f[1] < 1.0);
        assert!(f[2] < f[1]);
    }

    #[test]
    fn applying_the_rules_twice_gives_the_same_bits() {
        for ps in [ProblemSolving::Maximization, ProblemSolving::Minimization] {
            let mut ga = ga_with(ps, true);
            ga.population = Population::new(vec![
                chrom(0.5, 3.0),
                chrom(0.9, 7.0),
                chrom(2.0, 100.0),
                chrom(5.0, -100.0),
            ]);
            ga.apply_feasibility_rules();
            let once: Vec<u64> = fitnesses(&ga).iter().map(|f| f.to_bits()).collect();
            ga.apply_feasibility_rules();
            let twice: Vec<u64> = fitnesses(&ga).iter().map(|f| f.to_bits()).collect();
            assert_eq!(once, twice);
        }
    }

    #[test]
    fn update_best_lets_a_feasible_candidate_replace_an_infeasible_best() {
        let mut ga = ga_with(ProblemSolving::Minimization, true);
        ga.population = Population::new(vec![chrom(0.5, 100.0)]);
        ga.population.best_chromosome = chrom(3.0, 0.3);
        ga.population.best_chromosome_is_set = true;
        assert!(ga.update_best(&[100.0]));
        assert_eq!(ga.population.best_chromosome.fitness(), 100.0);
        assert_eq!(ga.rule_violation(&ga.population.best_chromosome), 0.0);

        // ... and never the other way round.
        ga.population.chromosomes = vec![chrom(3.0, 0.3)];
        assert!(!ga.update_best(&[0.3]));
        assert_eq!(ga.population.best_chromosome.fitness(), 100.0);
    }

    #[test]
    fn update_best_compares_violation_between_infeasible_candidates() {
        let mut ga = ga_with(ProblemSolving::Maximization, true);
        ga.population = Population::new(vec![chrom(2.0, -1.0), chrom(5.0, 1000.0)]);
        assert!(ga.update_best(&[-1.0, 1000.0]));
        assert_eq!(ga.population.best_chromosome.fitness(), -1.0);
    }

    #[test]
    fn update_best_without_rules_compares_fitness_only() {
        let mut ga = ga_with(ProblemSolving::Maximization, false);
        ga.population = Population::new(vec![chrom(2.0, 5.0), chrom(0.5, 3.0)]);
        assert!(ga.update_best(&[5.0, 3.0]));
        assert_eq!(ga.population.best_chromosome.fitness(), 5.0);
        assert!(!ga.update_best(&[5.0, 3.0]));
    }
}
