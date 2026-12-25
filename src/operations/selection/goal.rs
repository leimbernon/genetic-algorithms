//! Parent selection in the direction of the problem.
//!
//! The selection operators prefer the higher fitness. The engines know the goal of the run,
//! so they hand the operators a score where higher is always better.

use super::Selection;
use crate::configuration::{Goal, ProblemSolving, SelectionConfiguration};
use crate::error::GaError;
use crate::traits::{ChromosomeT, GeneT, VectorFitness};

#[derive(Clone, Default)]
struct NoGene;

impl GeneT for NoGene {
    fn set_id(&mut self, _: i32) -> &mut Self {
        self
    }
}

/// Stands for one individual of the population, with its scores instead of its fitness.
#[derive(Clone, Default)]
struct Scored {
    score: f64,
    cases: Vec<f64>,
}

impl ChromosomeT for Scored {
    type Gene = NoGene;
    fn calculate_fitness(&mut self) {}
    fn fitness(&self) -> f64 {
        self.score
    }
    fn set_fitness(&mut self, fitness: f64) -> &mut Self {
        self.score = fitness;
        self
    }
    fn set_age(&mut self, _: usize) -> &mut Self {
        self
    }
    fn age(&self) -> usize {
        0
    }
}

impl VectorFitness for Scored {
    fn fitness_values(&self) -> &[f64] {
        &self.cases
    }
    fn set_fitness_values(&mut self, values: Vec<f64>) {
        self.cases = values;
    }
}

/// [`factory`](super::factory) for a run with a goal. `Maximization` gives the same groups.
pub(crate) fn factory_for<U: ChromosomeT>(
    chromosomes: &[U],
    configuration: SelectionConfiguration,
    number_of_threads: usize,
    num_parents: usize,
    goal: Goal,
) -> Result<Vec<Vec<usize>>, GaError> {
    let mut scores: Vec<f64> = chromosomes
        .iter()
        .map(|c| goal.score(c.fitness()))
        .collect();
    // These two need positive weights, and the scores of the other goals are negative.
    if goal.problem_solving != ProblemSolving::Maximization
        && matches!(
            configuration.method,
            Selection::RouletteWheel | Selection::StochasticUniversalSampling
        )
    {
        scores_to_weights(&mut scores);
    }
    let scored: Vec<Scored> = scores
        .into_iter()
        .map(|score| Scored {
            score,
            cases: Vec::new(),
        })
        .collect();
    super::factory(&scored, configuration, number_of_threads, num_parents)
}

/// [`factory_lexicase`](super::factory_lexicase) for a run with a goal, applied to every case.
pub(crate) fn factory_lexicase_for<U: VectorFitness>(
    chromosomes: &mut [U],
    configuration: SelectionConfiguration,
    number_of_threads: usize,
    goal: Goal,
) -> Result<Vec<Vec<usize>>, GaError> {
    let mut scored: Vec<Scored> = chromosomes
        .iter()
        .map(|c| Scored {
            score: 0.0,
            cases: c.fitness_values().iter().map(|&f| goal.score(f)).collect(),
        })
        .collect();
    let groups = super::factory_lexicase(&mut scored, configuration, number_of_threads)?;
    super::sync_to_case_mean(chromosomes);
    Ok(groups)
}

/// Replaces each score by its distance to the worst finite one, as a fraction of the widest
/// distance. The worst individual weighs 0. When all are equal, they all weigh the same.
/// NaN is left alone, for the factory to report.
///
/// The proportionate operators use it too, when a fitness is negative or the total is not
/// positive.
pub(super) fn scores_to_weights(scores: &mut [f64]) {
    let finite = || scores.iter().copied().filter(|s| s.is_finite());
    let worst = finite().fold(f64::INFINITY, f64::min);
    let span = finite().fold(f64::NEG_INFINITY, f64::max) - worst;
    let uniform = !(span > 0.0 && span.is_finite());
    for s in scores.iter_mut().filter(|s| !s.is_nan()) {
        *s = if uniform {
            1.0
        } else {
            ((*s - worst) / span).clamp(0.0, 1.0)
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chromosomes::Binary;

    fn population(fitness: &[f64]) -> Vec<Binary> {
        fitness
            .iter()
            .map(|&f| {
                let mut c = Binary::new();
                c.set_fitness(f);
                c.set_fitness_values(vec![f, f]);
                c
            })
            .collect()
    }

    const GOALS: [(ProblemSolving, usize); 3] = [
        (ProblemSolving::Minimization, 0),
        (ProblemSolving::Maximization, 9),
        (ProblemSolving::FixedFitness, 4),
    ];

    /// How often each individual of 1.0, 2.0, ... 10.0 is chosen.
    fn picks(method: Selection, problem_solving: ProblemSolving) -> Vec<usize> {
        let goal = Goal {
            problem_solving,
            target: Some(5.0),
        };
        let mut chromosomes = population(&[1., 2., 3., 4., 5., 6., 7., 8., 9., 10.]);
        let configuration = SelectionConfiguration {
            method,
            number_of_couples: 5,
            ..Default::default()
        };
        let mut picks = vec![0; chromosomes.len()];
        for _ in 0..400 {
            let groups = if matches!(method, Selection::Lexicase | Selection::EpsilonLexicase) {
                factory_lexicase_for(&mut chromosomes, configuration, 1, goal)
            } else {
                factory_for(&chromosomes, configuration, 1, 2, goal)
            };
            for i in groups.expect("selection should succeed").concat() {
                picks[i] += 1;
            }
        }
        picks
    }

    #[test]
    fn every_operator_prefers_the_best_of_the_goal() {
        for method in [
            Selection::Tournament,
            Selection::RouletteWheel,
            Selection::StochasticUniversalSampling,
            Selection::Rank,
            Selection::Boltzmann,
            Selection::Truncation,
            Selection::Lexicase,
            Selection::EpsilonLexicase,
        ] {
            for (problem_solving, best) in GOALS {
                let picks = picks(method, problem_solving);
                let worst = if best == 9 { 0 } else { 9 };
                assert!(
                    picks[best] > 2 * picks[worst],
                    "{method:?} {problem_solving:?}: {picks:?}"
                );
            }
        }
    }

    #[test]
    fn roulette_copes_with_equal_infinite_and_huge_fitness() {
        for goal in [
            Goal::from(ProblemSolving::Minimization),
            Goal {
                problem_solving: ProblemSolving::FixedFitness,
                target: Some(0.0),
            },
        ] {
            roulette_copes_for(goal);
        }
    }

    fn roulette_copes_for(goal: Goal) {
        for method in [
            Selection::RouletteWheel,
            Selection::StochasticUniversalSampling,
        ] {
            let configuration = SelectionConfiguration {
                method,
                number_of_couples: 4,
                ..Default::default()
            };
            for (fitness, never) in [
                (vec![0.0, 0.0, 0.0], None),
                (vec![-3.0, -1.0, f64::INFINITY], Some(2)),
                (vec![1.0, 2.0, f64::MAX, f64::MAX], Some(3)),
                (vec![f64::MIN, f64::MAX], None),
                (vec![f64::INFINITY, f64::INFINITY], None),
            ] {
                let groups = factory_for(&population(&fitness), configuration, 1, 2, goal)
                    .expect("selection should succeed");
                assert_eq!(groups.len(), 4, "{method:?} {fitness:?}");
                assert!(
                    groups.concat().iter().all(|&i| Some(i) != never),
                    "{method:?} {fitness:?}: {groups:?}"
                );
            }
            assert!(factory_for(&population(&[1.0, f64::NAN]), configuration, 1, 2, goal).is_err());
        }
    }
}
