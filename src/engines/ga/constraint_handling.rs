//! Constraint handling shared by both run loops of `Ga` (phase 91): penalties, Deb's feasibility rules and the best-so-far update.

use super::*;

/// Step of the Adaptive penalty (Bean & Hadj-Alouane): the coefficient is multiplied or divided by this at a window boundary.
const ADAPTIVE_FACTOR: f64 = 1.1;
/// Lowest coefficient that lowering goes to, so a feasible run cannot shrink the penalty to nothing.
const ADAPTIVE_FLOOR: f64 = 0.001;
/// Highest coefficient that raising goes to: 1.1 per window would reach infinity on a long infeasible run and turn fitness into NaN.
const ADAPTIVE_CEILING: f64 = 1e12;
/// Largest offset the feasibility rules take from a violation: its square is finite, so the generation statistics are too.
const LARGEST_OFFSET: f64 = 1e150;
/// Fitness values beyond this leave no finite room on the worse side for the infeasible individuals.
const FEASIBLE_EDGE: f64 = 1.7e308;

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
    /// An infeasible individual gets the worst feasible fitness moved away from
    /// the best by its violation, so it ranks strictly below every feasible one.
    /// Infeasible individuals are strictly ordered by violation: when the
    /// violation is lost in the rounding of a huge feasible fitness, each
    /// distinct violation still moves on by one float step. An infinite (or NaN)
    /// violation counts as 1.0 more than the largest finite one, so every value
    /// written is finite.
    ///
    /// Feasible fitness is not written, except one so far out on the worse side
    /// (beyond 1.7e308, or infinite) that nothing finite would rank below it: it
    /// is moved to 1.7e308. Applying the rules twice gives the same result.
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

        // The infeasible individuals, lowest violation first.
        let mut order: Vec<usize> = (0..violations.len())
            .filter(|&i| violations[i] > 0.0)
            .collect();
        if order.is_empty() {
            return;
        }
        order.sort_unstable_by(|&a, &b| violations[a].total_cmp(&violations[b]));

        // Worst feasible fitness in the problem's direction (D-06); NaN is ignored.
        let mut worst: Option<f64> = None;
        let mut longest = 0usize;
        for (c, &v) in self
            .population
            .chromosomes
            .iter_mut()
            .zip(violations.iter())
        {
            longest = longest.max(c.dna().len());
            let mut f = c.fitness();
            if v > 0.0 || f.is_nan() {
                continue;
            }
            let (edge, beyond) = match problem_solving {
                ProblemSolving::Maximization => (-FEASIBLE_EDGE, f < -FEASIBLE_EDGE),
                ProblemSolving::Minimization => (FEASIBLE_EDGE, f > FEASIBLE_EDGE),
                ProblemSolving::FixedFitness => (
                    FEASIBLE_EDGE,
                    (f - target).abs() > FEASIBLE_EDGE - target.abs(),
                ),
            };
            if beyond {
                f = edge;
                c.set_fitness(f);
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
        let largest = order
            .iter()
            .map(|&i| violations[i])
            .filter(|v| v.is_finite())
            .fold(0.0, f64::max);
        let unmeasurable = largest.min(LARGEST_OFFSET) + 1.0;
        let (mut violation, mut value) = (0.0, base);
        for i in order {
            // Equal violations share a value; a higher one always gets a worse value.
            if violations[i] > violation {
                violation = violations[i];
                let offset = violation.min(unmeasurable);
                value = if maximising {
                    (base - offset).min(value.next_down())
                } else {
                    (base + offset).max(value.next_up())
                };
            }
            self.population.chromosomes[i].set_fitness(value);
        }
    }

    /// Fitness of `c` after the Adaptive coefficient moved by `shift` (a Static strategy holding new minus old).
    ///
    /// Everyone shares one coefficient, so adding `shift * violation` in the
    /// penalty direction re-prices an individual without its raw fitness and
    /// without calling the fitness function. The fitness stays as it is when
    /// the violation is infinite or the result is NaN.
    fn shifted_fitness(&self, c: &U, shift: &PenaltyStrategy) -> f64 {
        let violation = self.violation(c);
        if !violation.is_finite() {
            return c.fitness();
        }
        let problem_solving = self.configuration.limit_configuration.problem_solving;
        let shifted =
            crate::constraints::penalize(c.fitness(), violation, shift, 0, 0.0, problem_solving);
        if shifted.is_nan() {
            c.fitness()
        } else {
            shifted
        }
    }

    /// True when Baldwinian local search runs with an Adaptive penalty whose
    /// coefficient can move: constraint functions are set and the feasibility
    /// rules are off (with them on, nobody is ever re-priced).
    pub(crate) fn learns_raw_objective(&self) -> bool {
        self.constraint_fns.is_some()
            && !self.rules_active()
            && matches!(self.penalty_strategy, PenaltyStrategy::Adaptive { .. })
            && self
                .configuration
                .local_search_configuration
                .as_ref()
                .is_some_and(|ls| ls.mode == LocalSearchMode::Baldwinian)
    }

    /// Baldwinian write-back under an Adaptive penalty (D-12): `own` gets the raw
    /// objective of `refined` plus the penalty of its own DNA, so that a later
    /// re-pricing by its own violation is consistent.
    ///
    /// The raw objective is the refined fitness without the penalty of the
    /// refined DNA, so the fitness function is not called. `own` keeps its fitness
    /// when the result is not finite.
    pub(crate) fn learn_from(&self, own: &mut U, refined: &U) {
        let (own_violation, refined_violation) = (self.violation(own), self.violation(refined));
        let mut learned = refined.fitness();
        if own_violation != refined_violation {
            let problem_solving = self.configuration.limit_configuration.problem_solving;
            for (violation, coefficient) in [
                (refined_violation, -self.penalty_coefficient),
                (own_violation, self.penalty_coefficient),
            ] {
                let strategy = PenaltyStrategy::Static { coefficient };
                learned = crate::constraints::penalize(
                    learned,
                    violation,
                    &strategy,
                    0,
                    0.0,
                    problem_solving,
                );
            }
        }
        if learned.is_finite() {
            own.set_fitness(learned);
        }
    }

    /// Bound on the rounding error in `fitness`, the price of `c` under the Adaptive penalty.
    ///
    /// Each re-pricing adds the rounding of one sum and one product, so the
    /// bound grows with their number and with the coefficients used. Recovering
    /// the raw objective of a Baldwinian individual rounds too; that is allowed
    /// about 1e-12 of the price. Otherwise the bound is 0.0 before the first
    /// re-pricing, and always for a feasible individual.
    fn price_error(&self, c: &U, fitness: f64) -> f64 {
        let (count, coefficients) = self.repricings;
        let recovered = if self.learns_raw_objective() {
            4096.0
        } else {
            0.0
        };
        if count + recovered == 0.0 {
            return 0.0;
        }
        let violation = self.violation(c).max(0.0);
        if !violation.is_finite() || !fitness.is_finite() {
            return 0.0; // never re-priced
        }
        let count = if violation > 0.0 { count + 1.0 } else { 0.0 };
        let price = fitness.abs() + self.penalty_coefficient * violation;
        f64::EPSILON * ((count + recovered) * price + coefficients * violation)
    }

    /// Moves the Adaptive penalty coefficient at the end of a `window_size` window (D-01 to D-04).
    ///
    /// Every generation records whether the generation's best individual is
    /// feasible. At a window boundary the coefficient is raised by 10 % when the
    /// best was infeasible for the whole window and lowered by 10 % when it was
    /// feasible for the whole window; a mixed window changes nothing. A change
    /// re-prices every individual and the stored best by the coefficient
    /// difference, so nobody keeps an old penalty and the fitness function is
    /// not called. Does nothing unless the strategy is Adaptive, constraint
    /// functions are set and the feasibility rules are off (they take precedence).
    pub(crate) fn adapt_penalty(&mut self, age: usize) {
        let PenaltyStrategy::Adaptive { window_size, .. } = self.penalty_strategy else {
            return;
        };
        // `run()` can be called without `build()`, so a window of 0 means "never".
        if window_size == 0 || self.constraint_fns.is_none() || self.rules_active() {
            return;
        }
        let problem_solving = self.configuration.limit_configuration.problem_solving;
        let target = self
            .configuration
            .limit_configuration
            .fitness_target
            .unwrap_or(0.0);

        // The generation's best in the problem's direction (D-03); NaN is ignored.
        let beats = |a: f64, b: f64| match problem_solving {
            ProblemSolving::Maximization => a > b,
            ProblemSolving::Minimization => a < b,
            ProblemSolving::FixedFitness => (a - target).abs() < (b - target).abs(),
        };
        let mut best: Option<f64> = None;
        for f in self.population.chromosomes.iter().map(|c| c.fitness()) {
            if !f.is_nan() && best.is_none_or(|b| beats(f, b)) {
                best = Some(f);
            }
        }
        let Some(best) = best else {
            return;
        };
        // A tie between a feasible and an infeasible individual counts as feasible.
        let feasible = self
            .population
            .chromosomes
            .iter()
            .any(|c| c.fitness() == best && self.violation(c) <= 0.0);
        self.adaptive_penalty_counter += if feasible { 1 } else { -1 };

        if !age.is_multiple_of(window_size) {
            return;
        }
        let seen = std::mem::take(&mut self.adaptive_penalty_counter);
        if seen.unsigned_abs() != window_size {
            return; // a mixed window leaves the coefficient alone (D-02)
        }
        let old = self.penalty_coefficient;
        let new = if seen < 0 {
            (old * ADAPTIVE_FACTOR)
                .clamp(ADAPTIVE_FLOOR, ADAPTIVE_CEILING)
                .max(old)
        } else {
            (old / ADAPTIVE_FACTOR).max(ADAPTIVE_FLOOR).min(old)
        };
        if new == old {
            return;
        }
        self.penalty_coefficient = new;
        self.repricings = (self.repricings.0 + 1.0, self.repricings.1 + old + new);

        let shift = PenaltyStrategy::Static {
            coefficient: new - old,
        };
        let fitness: Vec<f64> = self
            .population
            .chromosomes
            .iter()
            .map(|c| self.shifted_fitness(c, &shift))
            .collect();
        for (c, f) in self.population.chromosomes.iter_mut().zip(fitness) {
            c.set_fitness(f);
        }
        if self.population.best_chromosome_is_set {
            let f = self.shifted_fitness(&self.population.best_chromosome, &shift);
            self.population.best_chromosome.set_fitness(f);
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
    /// when both are feasible and its fitness is strictly better (D-07); a NaN
    /// fitness loses to any other, whatever the violations are.
    /// Without the rules every violation is `0.0`, so only fitness decides, and
    /// under an Adaptive penalty a gain within the rounding error of re-pricing
    /// does not replace the stored best.
    pub(crate) fn update_best(&mut self, values: &[f64]) -> bool {
        if values.is_empty() {
            return false;
        }
        let problem_solving = self.configuration.limit_configuration.problem_solving;
        let rules = self.rules_active();
        let violations: Vec<f64> = if rules {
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
            if rules && a_fitness.is_nan() != b_fitness.is_nan() {
                b_fitness.is_nan()
            } else if a_violation != b_violation {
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
            let (stored, candidate) = (
                &self.population.best_chromosome,
                &self.population.chromosomes[best_idx],
            );
            let (old, new) = (stored.fitness(), values[best_idx]);
            let margin = self.price_error(stored, old) + self.price_error(candidate, new);
            beats(
                violation_of(best_idx),
                new,
                self.rule_violation(stored),
                old,
            ) && (margin == 0.0 || (new - old).abs() > margin)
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
        self.adaptive_penalty_counter = 0;
        self.repricings = (0.0, 0.0);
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

        // The Adaptive coefficient is 0.0 until the first run. A resume starts it again,
        // also on an engine that has moved it; a plain second run goes on from it.
        if let PenaltyStrategy::Adaptive {
            initial_coefficient,
            ..
        } = self.penalty_strategy
        {
            if resumed || self.penalty_coefficient == 0.0 {
                self.penalty_coefficient = initial_coefficient;
            }
        }

        // `age` restarts at 0 in every run, so a loaded population competes with
        // offspring priced at generation 1 and is priced at generation 1 too.
        let generation = usize::from(prior);
        let mut chromosomes = std::mem::take(&mut self.population.chromosomes);
        self.penalise(&mut chromosomes, generation);
        self.population.chromosomes = chromosomes;
        self.apply_feasibility_rules();
        self.population.best_chromosome_is_set = had_best;
        if had_best {
            // The stored best was appended before the evaluation and scored with the
            // others, so that an infeasible one never reports its raw objective.
            let best = self.population.chromosomes.pop();
            self.population.best_chromosome = best.expect("the stored best was appended");
        }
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
    /// Chromosomes skip their fitness function when serialised, so the engine's
    /// own function (or the batch evaluator) is used when there is one. Without
    /// either, `calculate_fitness` runs as it is, exactly as it does for
    /// offspring: chromosomes that compute their own fitness go back to their raw
    /// value. A built-in chromosome loaded from a checkpoint has no function of
    /// its own then and gets 0.0, like its offspring.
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
        } else {
            for c in self.population.chromosomes.iter_mut() {
                if let Some(ff) = self.fitness_fn.as_ref().map(Arc::clone) {
                    c.set_fitness_fn(move |genes| ff(genes));
                }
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

    /// Violations 1.5, 6, 24, infinite and NaN next to one feasible individual.
    fn rules_on_five_violations(problem_solving: ProblemSolving, feasible: f64) -> Vec<f64> {
        fn nan_below_minus_nine(dna: &[RangeGene<f64>]) -> f64 {
            if dna[0].value < -9.0 {
                f64::NAN
            } else {
                excess(dna)
            }
        }
        let mut ga = ga_with(problem_solving, true).with_constraint_fns(vec![nan_below_minus_nine]);
        ga.population = Population::new(vec![
            chrom(25.0, 0.0),
            chrom(0.5, feasible),
            chrom(-9.5, 0.0),
            chrom(2.5, 0.0),
            chrom(f64::INFINITY, 0.0),
            chrom(7.0, 0.0),
        ]);
        ga.apply_feasibility_rules();
        let f = fitnesses(&ga);
        ga.apply_feasibility_rules();
        assert_eq!(f, fitnesses(&ga), "applying the rules twice moved a value");
        // feasible, then by violation; the infinite and the NaN one tie
        vec![f[1], f[3], f[5], f[0], f[4], f[2]]
    }

    #[test]
    fn rules_order_stays_strict_and_finite_at_any_feasible_fitness() {
        for magnitude in [0.0, 1.0, 1e17, 1e30, 1e300, f64::MAX, f64::INFINITY] {
            for ps in [
                ProblemSolving::Minimization,
                ProblemSolving::Maximization,
                ProblemSolving::FixedFitness,
            ] {
                // On the worse side of the direction, where the infeasible ones must fit.
                let feasible = if ps == ProblemSolving::Maximization {
                    -magnitude
                } else {
                    magnitude
                };
                let f = rules_on_five_violations(ps, feasible);
                let context = format!("{ps:?}, feasible {feasible}: {f:?}");
                assert!(f.iter().all(|v| v.is_finite()), "{context}");
                for pair in f[..5].windows(2) {
                    let ordered = match ps {
                        ProblemSolving::Maximization => pair[0] > pair[1],
                        _ => pair[0] < pair[1],
                    };
                    assert!(ordered, "{context}");
                }
                assert_eq!(f[4], f[5], "{context}");
                if magnitude <= 1e300 {
                    assert_eq!(f[0], feasible, "a feasible fitness is kept: {context}");
                }
            }
        }
    }

    #[test]
    fn rules_place_an_unmeasurable_violation_just_beyond_the_finite_ones() {
        let f = rules_on_five_violations(ProblemSolving::Minimization, 3.0);
        assert_eq!(f, vec![3.0, 4.5, 9.0, 27.0, 28.0, 28.0]);
        let f = rules_on_five_violations(ProblemSolving::Maximization, 3.0);
        assert_eq!(f, vec![3.0, 1.5, -3.0, -21.0, -22.0, -22.0]);
    }

    #[test]
    fn rules_keep_the_statistics_finite_for_huge_violations() {
        for ps in [ProblemSolving::Minimization, ProblemSolving::Maximization] {
            let mut ga = ga_with(ps, true);
            let violations = [1e200, f64::MAX, f64::INFINITY];
            let mut individuals = vec![feasible(3.0)];
            individuals.extend(violations.map(|v| chrom(v, 0.0)));
            ga.population = Population::new(individuals);
            ga.apply_feasibility_rules();
            let mut f = fitnesses(&ga);
            let stats = GenerationStats::from_fitness_values(0, &f, false);
            assert!(stats.diversity.is_finite(), "{ps:?}: {f:?}");
            if ps == ProblemSolving::Maximization {
                f.reverse();
            }
            assert!(f.windows(2).all(|pair| pair[0] < pair[1]), "{ps:?}: {f:?}");
        }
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
    fn update_best_under_the_rules_never_prefers_nan() {
        for ps in [ProblemSolving::Minimization, ProblemSolving::Maximization] {
            // NaN is feasible here and stands first, in the middle and in the stored best.
            for order in [[0, 1, 2], [1, 0, 2], [2, 1, 0]] {
                let kinds = [chrom(3.0, 2.0), chrom(0.5, f64::NAN), chrom(0.5, 7.0)];
                let mut ga = ga_with(ps, true);
                ga.population = Population::new(order.map(|i| kinds[i].clone()).to_vec());
                assert!(ga.update_best(&fitnesses(&ga)));
                assert_eq!(ga.population.best_chromosome.fitness(), 7.0, "{ps:?}");

                ga.population.best_chromosome = kinds[1].clone();
                ga.population.chromosomes = vec![kinds[0].clone()];
                assert!(
                    ga.update_best(&[2.0]),
                    "{ps:?}: a stored NaN stays the best"
                );
                ga.population.chromosomes = vec![kinds[1].clone()];
                assert!(!ga.update_best(&[f64::NAN]), "{ps:?}: NaN became the best");
                assert_eq!(ga.population.best_chromosome.fitness(), 2.0);
            }
        }
    }

    #[test]
    fn update_best_without_rules_compares_fitness_only() {
        let mut ga = ga_with(ProblemSolving::Maximization, false);
        ga.population = Population::new(vec![chrom(2.0, 5.0), chrom(0.5, 3.0)]);
        assert!(ga.update_best(&[5.0, 3.0]));
        assert_eq!(ga.population.best_chromosome.fitness(), 5.0);
        assert!(!ga.update_best(&[5.0, 3.0]));
    }

    fn adaptive_ga(problem_solving: ProblemSolving, initial: f64, window: usize) -> Ga<Chrom> {
        let mut ga =
            ga_with(problem_solving, false).with_penalty_strategy(PenaltyStrategy::Adaptive {
                initial_coefficient: initial,
                window_size: window,
            });
        ga.penalty_coefficient = initial;
        ga
    }

    /// Runs `adapt_penalty` for the ages `from..=to` on the current population.
    fn adapt(ga: &mut Ga<Chrom>, from: usize, to: usize) {
        for age in from..=to {
            ga.adapt_penalty(age);
        }
    }

    /// A feasible individual (first gene 0.5) and an infeasible one (violation 1.0).
    fn feasible(fitness: f64) -> Chrom {
        chrom(0.5, fitness)
    }
    fn infeasible(fitness: f64) -> Chrom {
        chrom(2.0, fitness)
    }

    fn assert_close(got: f64, want: f64) {
        assert!((got - want).abs() <= want.abs() * 1e-12, "{got} != {want}");
    }

    #[test]
    fn adaptive_window_raises_lowers_or_keeps() {
        let mut ga = adaptive_ga(ProblemSolving::Minimization, 4.0, 3);
        ga.population = Population::new(vec![infeasible(1.0), feasible(9.0)]);
        adapt(&mut ga, 1, 2);
        assert_eq!(ga.penalty_coefficient, 4.0, "no change inside a window");
        adapt(&mut ga, 3, 3);
        assert_close(ga.penalty_coefficient, 4.4);

        // feasible for the whole window lowers
        ga.population = Population::new(vec![feasible(1.0), infeasible(9.0)]);
        adapt(&mut ga, 4, 6);
        assert_close(ga.penalty_coefficient, 4.0);

        // a mixed window leaves it, and the next window starts from zero
        ga.population = Population::new(vec![infeasible(1.0), feasible(9.0)]);
        adapt(&mut ga, 7, 8);
        ga.population = Population::new(vec![feasible(1.0), infeasible(9.0)]);
        adapt(&mut ga, 9, 9);
        assert_close(ga.penalty_coefficient, 4.0);
        assert_eq!(ga.adaptive_penalty_counter, 0);
        ga.population = Population::new(vec![infeasible(1.0), feasible(9.0)]);
        adapt(&mut ga, 10, 12);
        assert_close(ga.penalty_coefficient, 4.4);
    }

    #[test]
    fn adaptive_best_follows_the_direction() {
        // Minimising: the lowest fitness is the best, and here it is infeasible.
        let mut ga = adaptive_ga(ProblemSolving::Minimization, 2.0, 1);
        ga.population = Population::new(vec![feasible(100.0), infeasible(1.0)]);
        ga.adapt_penalty(1);
        assert_close(ga.penalty_coefficient, 2.2);

        // Maximising: the highest fitness is the best, and here it is feasible.
        let mut ga = adaptive_ga(ProblemSolving::Maximization, 2.0, 1);
        ga.population = Population::new(vec![feasible(100.0), infeasible(1.0)]);
        ga.adapt_penalty(1);
        assert_close(ga.penalty_coefficient, 2.0 / 1.1);

        // ... and infeasible when the two swap.
        let mut ga = adaptive_ga(ProblemSolving::Maximization, 2.0, 1);
        ga.population = Population::new(vec![feasible(1.0), infeasible(100.0)]);
        ga.adapt_penalty(1);
        assert_close(ga.penalty_coefficient, 2.2);
    }

    #[test]
    fn adaptive_tie_counts_as_feasible_in_either_order() {
        for population in [
            vec![feasible(5.0), infeasible(5.0)],
            vec![infeasible(5.0), feasible(5.0)],
        ] {
            for ps in [ProblemSolving::Minimization, ProblemSolving::Maximization] {
                let mut ga = adaptive_ga(ps, 2.0, 1);
                ga.population = Population::new(population.clone());
                ga.adapt_penalty(1);
                assert_close(ga.penalty_coefficient, 2.0 / 1.1);
            }
        }
    }

    #[test]
    fn adaptive_window_of_one_adjusts_every_generation() {
        let mut ga = adaptive_ga(ProblemSolving::Minimization, 1.0, 1);
        ga.population = Population::new(vec![infeasible(1.0)]);
        for n in 1..=3 {
            ga.adapt_penalty(n);
            assert_close(ga.penalty_coefficient, 1.1_f64.powi(n as i32));
        }
    }

    #[test]
    fn adaptive_window_of_zero_never_adjusts() {
        let mut ga = adaptive_ga(ProblemSolving::Minimization, 1.0, 0);
        ga.population = Population::new(vec![infeasible(1.0)]);
        adapt(&mut ga, 1, 5);
        assert_eq!(ga.penalty_coefficient, 1.0);
    }

    #[test]
    fn adaptive_zero_coefficient_edges() {
        let mut ga = adaptive_ga(ProblemSolving::Minimization, 0.0, 1);
        ga.population = Population::new(vec![infeasible(1.0)]);
        ga.adapt_penalty(1);
        assert_eq!(ga.penalty_coefficient, 0.001);

        let mut ga = adaptive_ga(ProblemSolving::Minimization, 0.0, 1);
        ga.population = Population::new(vec![feasible(1.0)]);
        ga.adapt_penalty(1);
        assert_eq!(ga.penalty_coefficient, 0.0);

        // Lowering never raises a coefficient that is already under the floor.
        let mut ga = adaptive_ga(ProblemSolving::Minimization, 0.0005, 1);
        ga.population = Population::new(vec![feasible(1.0)]);
        ga.adapt_penalty(1);
        assert_eq!(ga.penalty_coefficient, 0.0005);
    }

    #[test]
    fn adaptive_coefficient_stops_at_the_ceiling() {
        let mut ga = adaptive_ga(ProblemSolving::Minimization, 1e12, 1);
        ga.population = Population::new(vec![infeasible(1.0)]);
        adapt(&mut ga, 1, 5);
        assert_eq!(ga.penalty_coefficient, 1e12);

        // A coefficient that starts above the ceiling is not pulled down by raising.
        let mut ga = adaptive_ga(ProblemSolving::Minimization, 1e15, 1);
        ga.population = Population::new(vec![infeasible(1.0)]);
        ga.adapt_penalty(1);
        assert_eq!(ga.penalty_coefficient, 1e15);

        // A long infeasible run stays finite.
        let mut ga = adaptive_ga(ProblemSolving::Maximization, 1.0, 1);
        ga.population = Population::new(vec![infeasible(1.0)]);
        adapt(&mut ga, 1, 1000);
        assert!(ga.penalty_coefficient.is_finite());
    }

    #[test]
    fn adaptive_change_reprices_everyone_without_a_fitness_call() {
        for (ps, sign) in [
            (ProblemSolving::Minimization, 1.0),
            (ProblemSolving::Maximization, -1.0),
        ] {
            let mut ga = adaptive_ga(ps, 4.0, 1);
            // The best is the feasible one for Min (1.0) and Max (9.0).
            let (best, other) = if sign > 0.0 { (1.0, 9.0) } else { (9.0, 1.0) };
            ga.population = Population::new(vec![feasible(best), infeasible(other)]);
            ga.population.best_chromosome = infeasible(other);
            ga.population.best_chromosome_is_set = true;
            ga.adapt_penalty(1);
            // feasible best: 4.0 -> 4.0 / 1.1, the violation of both infeasible ones is 1.0
            let new = 4.0 / 1.1;
            let f = fitnesses(&ga);
            assert_eq!(f[0], best, "feasible fitness never moves");
            assert_close(f[1], other + sign * (new - 4.0));
            assert_close(
                ga.population.best_chromosome.fitness(),
                other + sign * (new - 4.0),
            );
        }
    }

    /// Thirty raises: the drift is within the margin, a real gain is not.
    #[test]
    fn adaptive_margin_ignores_drift_and_keeps_real_progress() {
        for (ps, sign) in [
            (ProblemSolving::Minimization, 1.0),
            (ProblemSolving::Maximization, -1.0),
        ] {
            let mut ga = adaptive_ga(ps, 0.3, 1);
            let raw = 1.0 / 3.0;
            let price = |raw: f64, coefficient: f64| raw + sign * coefficient * 1.0;
            ga.population = Population::new(vec![infeasible(price(raw, 0.3))]);
            assert!(ga.update_best(&fitnesses(&ga)));
            // Without a re-pricing every strict gain counts, however small.
            let gain = [price(raw, 0.3) - sign * f64::EPSILON];
            assert!(ga.update_best(&gain));

            adapt(&mut ga, 1, 30);
            let best = ga.population.best_chromosome.fitness();
            let fresh = price(raw, ga.penalty_coefficient);
            assert_close(best, fresh);
            for drifted in [fresh, best - sign * 2.0 * f64::EPSILON] {
                assert!(!ga.update_best(&[drifted]), "{ps:?}: {drifted} vs {best}");
            }
            assert!(ga.update_best(&[best - sign * 1e-9]), "{ps:?}: a real gain");

            // Feasible fitness is never re-priced, so it is compared exactly.
            ga.population = Population::new(vec![feasible(raw)]);
            ga.population.best_chromosome = feasible(raw + sign * f64::EPSILON);
            ga.population.best_chromosome_is_set = true;
            assert!(ga.update_best(&[raw]));
        }
    }

    /// Taking the penalty of the refined DNA off again rounds too: individuals that
    /// learn the same objective from different solutions are not progress.
    #[test]
    fn baldwinian_rounding_is_not_progress() {
        for (ps, sign) in [
            (ProblemSolving::Minimization, 1.0),
            (ProblemSolving::Maximization, -1.0),
        ] {
            let mut ga = adaptive_ga(ps, 0.37, 5).with_local_search_configuration(
                crate::configuration::LocalSearchConfiguration {
                    mode: LocalSearchMode::Baldwinian,
                    ..Default::default()
                },
            );
            let mut learned = Vec::new();
            for step in 1..=100 {
                let refined = 1.0 + 0.07 * step as f64;
                let refined = chrom(refined, 0.3 + sign * 0.37 * (refined - 1.0));
                let mut own = feasible(100.0 * sign);
                ga.learn_from(&mut own, &refined);
                assert_close(own.fitness(), 0.3);
                learned.push(own.fitness());
                ga.population.chromosomes = vec![own];
                let replaced = ga.update_best(&learned[step - 1..]);
                assert_eq!(replaced, step == 1, "{ps:?}, step {step}");
            }
            assert!(learned.iter().any(|f| *f != 0.3), "the test needs rounding");
        }
    }

    #[test]
    fn adaptive_infinite_violation_never_gives_nan() {
        fn infinite(dna: &[RangeGene<f64>]) -> f64 {
            if dna[0].value > 5.0 {
                f64::INFINITY
            } else {
                0.0
            }
        }
        let mut ga: Ga<Chrom> = Ga::new()
            .with_problem_solving(ProblemSolving::Minimization)
            .with_constraint_fns(vec![infinite])
            .with_penalty_strategy(PenaltyStrategy::Adaptive {
                initial_coefficient: 2.0,
                window_size: 1,
            });
        ga.penalty_coefficient = 2.0;
        ga.population = Population::new(vec![chrom(0.5, 1.0), chrom(6.0, f64::INFINITY)]);
        ga.adapt_penalty(1);
        assert!(ga.penalty_coefficient < 2.0, "the feasible best lowers it");
        assert_eq!(fitnesses(&ga), vec![1.0, f64::INFINITY]);
    }

    #[test]
    fn adaptive_yields_to_the_feasibility_rules() {
        let mut ga = adaptive_ga(ProblemSolving::Minimization, 2.0, 1)
            .with_constraint_handling(ConstraintHandling::FeasibilityRules);
        ga.population = Population::new(vec![infeasible(1.0), infeasible(2.0)]);
        adapt(&mut ga, 1, 3);
        assert_eq!(ga.penalty_coefficient, 2.0);
        assert_eq!(fitnesses(&ga), vec![1.0, 2.0]);
    }
}
