# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [3.2.0] - 2026-12-24

### Changed — MSRV raised to 1.95 (GitHub #299, Phase 90)
- The minimum supported Rust version moves from 1.81.0 to 1.95 (`rust-version = "1.95"` in `Cargo.toml`). The crate edition stays 2021.
- Users on toolchains older than 1.95 should stay on the 3.1.x series, for example by pinning `genetic_algorithms = "~3.1"`.
- New CI workflow `.github/workflows/msrv.yml` builds and tests the crate on Rust 1.95 for every pull request to `main` and `milestone/**`, so an MSRV regression fails CI. It also checks tests, examples and benches.
- `serde_stacker` is no longer pulled in by the `serde` feature; it is now only a dev-dependency used by the test suite. The public API is unchanged. Users who serialize very deep GP trees add `serde_stacker` to their own dependencies.
- The CI clippy job now runs on `dtolnay/rust-toolchain@stable` and fails on any warning. The lint findings that stable clippy reports at the new MSRV are fixed, mainly `x % n == 0` becoming `x.is_multiple_of(n)`; no public API change.

### Fixed — Constraint handling after generation 0 (GitHub #297, Phase 91)
- `ConstraintHandling::FeasibilityRules` now ranks the whole population in every generation, in `run()` and `run_lexicase()`. Before, it ran only on the initial population, so from generation 1 on infeasible offspring were no longer ranked below feasible ones.
- The worst feasible fitness follows the problem direction, so an infeasible individual no longer outranks a feasible one when maximising.
- The rules always write finite, strictly ordered fitness: a constraint that returns NaN or infinity ranks last without breaking roulette selection, statistics or checkpoints, and a lower violation still wins when a feasible fitness is huge.
- With the rules on, a feasible individual always replaces an infeasible best, and only a feasible individual can end the run with `TerminationCause::FitnessTargetReached`.
- `PenaltyStrategy::Adaptive` now adjusts its coefficient during the run. Before, it stayed at its initial value. The best individual is observed every generation, and the coefficient changes only after a window of `window_size` generations that was entirely feasible or entirely infeasible.
- Behaviour change: the Adaptive direction follows Bean & Hadj-Alouane (1997). An infeasible best raises the coefficient and a feasible best lowers it, the reverse of what the documentation said.
- When the coefficient changes, all individuals and the best so far are priced again without extra fitness calls, so the reported best fitness may move at a window boundary although the solution is the same.
- Behaviour change: with `PenaltyStrategy::Adaptive` (and no feasibility rules), Baldwinian local search stores the raw objective of the refined solution plus the penalty of the individual's own DNA. Before, it stored the penalised fitness of the refined DNA, which cannot be re-priced consistently. Other penalty strategies are unchanged.
- In the lexicase loop, parents used to lose their Static, Dynamic or Adaptive penalty after selection. They are now priced in every generation, which changes seeded constrained lexicase runs. Individuals added or changed by an extension strategy also carry their penalty now.
- A resumed run or a second `run()` with constraint functions no longer penalises twice. It evaluates the individuals and the best so far once more and scores them once with the current settings, also when the checkpoint came from an unconstrained run, so it costs one evaluation per individual plus one. The Adaptive coefficient restarts at `initial_coefficient` on a resume.
- Seeded runs with constraint functions give different results from 3.1.0. Runs without constraint functions are unchanged. See `MIGRATION.md` and `docs/constraints.md`.
- `docs/constraints.md` is rewritten: its example now compiles, and it no longer names a penalty kind, a repair trait and builder methods that the crate does not have.

### Added — Wall-clock limit and cooperative stop for IslandGa and NSGA-II (GitHub #300, Phase 92)
- `IslandGa` now honours `GaConfiguration::max_duration_secs`, read from its first island configuration (limits on later island configurations are ignored). The clock starts once the initial population of every island has been evaluated, as in `Ga`, so initialisation time is not counted against the limit. The time is checked at the end of every generation, so the generations stop at most one generation after the limit and the run ends with `TerminationCause::TimeLimitReached`; a call therefore takes the initialisation, the limit, up to one generation and building the returned result. The check is skipped on wasm32. Behaviour change: a limit already set on the first island configuration used to be ignored by `IslandGa` and now stops the run.
- `Nsga2Ga::with_max_duration_secs` and `IslandNsga2Ga::with_max_duration_secs` set `max_duration_secs` on the engine's `ga_config`. Both engines also honour the field when it is set on the `GaConfiguration` you pass in. The default is `None` (no limit), `Nsga2Configuration` has no new field, and the check works as for `IslandGa` (the clock starts once the initial population has been evaluated, and on `IslandNsga2Ga` also ranked). On `IslandNsga2Ga` the returned global front is built after the last check, by a merge and sort of all islands, which comes on top of the limit. Behaviour change: a limit already set on that `GaConfiguration` (for example one shared with a `Ga` run) used to be ignored by `Nsga2Ga` and `IslandNsga2Ga` and now stops the run. `run()` still returns `Ok` with the front reached so far; `run_with_callback` reports `TerminationCause::TimeLimitReached` in its `RunOutcome`. To keep the old behaviour, remove the limit from the configuration passed to these engines.
- `run_with_callback(callback, generations_to_callback)` on `IslandGa`, `Nsga2Ga` and `IslandNsga2Ga`. The callback is called every `generations_to_callback` generations, never when that is 0, with the 0-based index of the generation just completed and a view of the current result: the global best chromosome for `IslandGa`, the current first Pareto front for `Nsga2Ga` and the global first front for `IslandNsga2Ga`. Returning `ControlFlow::Break(())` ends the run before the next generation (and before that generation's migration) with `TerminationCause::CallbackRequested`. On `IslandNsga2Ga` the front is built only when a call is due, which costs a merge and a sort of all islands, so pick `generations_to_callback` accordingly.
- `IslandGa::generations_evolved()` and `IslandGa::termination_cause()` report how the last run ended, after `run()` or `run_with_callback`. They are reset at the start of every run.
- `multi_objective::RunOutcome<F>` is what `run_with_callback` returns on `Nsga2Ga` and `IslandNsga2Ga`: the Pareto front (`front()`, `into_front()`), `generations_evolved()` and `termination_cause()`. `F` is the front type of the engine that produced it.
- `IslandGaObserver::on_island_run_terminated(cause, generations_evolved)` and `Nsga2Observer::on_nsga2_run_terminated(cause, generations_evolved)` tell an observer why a run stopped and how many generations it fully executed. They fire once at the end of every run that returns `Ok`, after the existing per-generation and run-end hooks, and have empty default bodies, so existing observers compile unchanged. `CompositeObserver` forwards both and `LogObserver` logs both; `MetricsObserver` and `TracingObserver` keep the empty default. `IslandNsga2Ga` still has no observer.
- When a limit and the callback fall on the same generation, the order is callback, fitness target (`IslandGa` only), then time limit. A stop skips that generation's migration. The callback is not called again when another criterion ends the run; read the cause from the accessors or the outcome. A limit of zero or less stops the run after the first generation; NaN never stops it.
- `run()` keeps its signature on all three engines, and seeded results of runs without a time limit and without a callback are unchanged. See `MIGRATION.md` and the Run control sections of `docs/engines.md`.
- `docs/engines.md`, `docs/observer.md`, `docs/api-reference.md` and `README.md` no longer name island fields, an island hook, an NSGA-II builder path and an NSGA-II objective method that the crate does not have.

### Changed — Per-run RNG for Ga (GitHub #300, Phase 93)
- A seeded `Ga` run, in `run()` and in `run_lexicase()`, now draws from random streams keyed by the seed, the generation, the stage of the generation and the index of the item, instead of a global draw counter. It gives the same result at any rayon thread count and with or without the `parallel` feature. Before, a seeded run was reproducible only on a one-thread pool.
- Behaviour change: seeded `Ga` numbers change once, in this release. A 3.1 result cannot be reproduced with 3.2. The new numbers are the same on every thread count from then on. The golden `rastrigin` best fitness for `--seed 42` moves from 0.000153 to 0.000501 (this includes the parent selection fix below and a larger mutation step in the example), and the eight seeded local search fingerprints move; they are pinned again in the tests.
- The survivor operators (`Fitness`, `Age`, `MuPlusLambda`, `MuCommaLambda`) sort stably, so ties no longer depend on the build or the thread count. This also changes seeded `IslandGa` and `GpGa` output where the populations are large enough for a sort to reorder ties.
- Adaptive operator selection chooses the operators in couple order and records the rewards in couple order, so it no longer depends on which worker finishes first.
- `EdgeRecombination` breaks ties by the smallest gene id, which changes its seeded children.
- `rng::set_seed`, `rng::make_rng` and `rng::make_rng_stream` keep their signatures and their values for direct callers. Callbacks and observers keep drawing from the global seed.
- `with_threads` still does not change the thread count of the rayon pool; choose it with the pool, a dedicated `ThreadPool` and `install`, or `RAYON_NUM_THREADS`.
- Numbers on wasm32 differ from those on 64-bit hosts.
- The rastrigin, tsp_local_search and memetic_nqueens examples no longer force a one-thread pool and print the same output at any thread count.
- See `MIGRATION.md`.
- `rng::set_seed` accepts every `u64`. A value of 2^63 or more was ignored, and the run was not seeded.

### Changed — Per-run RNG for IslandGa and NSGA-II (GitHub #300, Phase 94)
- Seeded `IslandGa`, `Nsga2Ga` and `IslandNsga2Ga` runs now draw from per-run random streams. They give the same result at any rayon thread count, with any per-island `number_of_threads`, and with or without the `parallel` feature.
- The streams are keyed by what the work is. `IslandGa`: the island index for each island's initial population and generations, and the generation plus source island for migration. `Nsga2Ga`: the generation for the offspring and the individual index for evaluation. `IslandNsga2Ga`: the island index for each island's initial population and generations, plus the individual index when the initial population is evaluated.
- `IslandGa` takes the seed of the run from island 0 (`config_for_island(0)`). The `rng_seed` of the other island configurations is ignored, and with no seed on island 0 the run is unseeded even when another island sets one.
- Behaviour change: seeded numbers of the three engines change once, in this release. A 3.1 result cannot be reproduced with 3.2.
- Behaviour change: `IslandGa` and `IslandNsga2Ga` apply their seed before they build the initial populations. In 3.1 they built them first, so a seed set only with `rng::set_seed` before `run()` reached those populations. It no longer does; use `with_rng_seed`.
- The nsga2_zdt1 example now passes `--seed` to the engine and no longer forces a one-thread pool.
- See `MIGRATION.md`.

### Fixed — Operator compatibility checks for IslandGa and NSGA-II (GitHub #308, Phase 95)
- `build()`, `validate()` and `run()` of `IslandGa`, `Nsga2Ga` and `IslandNsga2Ga` now return `GaError::ConfigurationError` for a crossover or a mutation that is not valid for the chromosome, with the same text as `Ga::build()`. Before, these engines ran a permutation chromosome with an operator that repeats or loses genes, such as `Crossover::Uniform`, and produced corrupt individuals. `IslandGa` checks every entry of its configurations, also those beyond `num_islands`, and the message names the config index.
- Behaviour change: the default crossover is `Uniform`, which `UniqueChromosome` rejects, so a permutation run on these engines that never set a crossover now returns an error. Set a crossover that suits the type, for example `Crossover::Order` or `Crossover::Pmx`. The default mutation `Swap` is valid.
- `UniqueChromosome` accepts the crossovers `Pmx`, `Order`, `Cycle`, `EdgeRecombination`, `Clone` and `Rejuvenate`, and the mutations `Swap`, `Inversion`, `Scramble` and `PermutationInsert`.
- A run of the built-in `UniqueChromosome` on `Nsga2Ga` or `IslandNsga2Ga` already ended with an error after initialization, because that type gives no objective values; there, `build()` and `validate()` are what change.
- New method `LinearChromosome::check_operators`, a default method that accepts everything. `UniqueChromosome` and `MultiUniqueChromosome` override it with `operator_compat_check`. Custom chromosomes compile unchanged. A custom type that implements only `OperatorCompat` is checked by `Ga` but not by these three engines until it overrides `check_operators`.
- `Ga` is unchanged, and so are the seeded results. NSGA-III, MOEA/D, SPEA2, SMS-EMOA and IBEA do not check operators yet.
- See `MIGRATION.md`.

### Changed — Lint and build checks in CI (GitHub #304, Phase 96)
- CI now also runs `cargo clippy --all-targets --no-default-features -- -D warnings`, in its own job (`clippy_no_default` in `rust-clippy.yml`), and any warning fails it. The existing `--all-features` job is unchanged.
- The findings of that build are fixed at the cause, with no lint silenced. Without the `logging` feature the internal log macros now check their arguments at compile time and never evaluate them; no public API or result changes.
- `build-perf-gate` prints the time of the test suite (`test_suite_s`) with its baseline and difference but no longer fails because of it, since adding tests is not a regression. The other metrics still fail the job.

### Changed — Limit of seeded runs documented (GitHub #305, Phase 97)
- `docs/configuration.md` and the `rng` module docs now say that a closure which starts its own rayon work inside a work item (fitness, repair, batch evaluator, local search or custom operator) is not covered by the reproducibility guarantee, even if it draws only afterwards while other `make_rng()` work shares the pool. They give the workaround for each case, and `MIGRATION.md` links to it.
- No public API and no seeded result changes.

### Fixed — Audit defects (GitHub #306, Phase 98)
- `Ga` runs `MultiUniqueChromosome` with the new builder `Ga::with_chromosome_template(template)`. The engine clones the template for every individual it creates (the random start with fixed or variable length, the places that seeds leave free, and the refill after an extension strategy, in `run()` and `run_lexicase()`), without the fitness, age or DNA of the template. The children of `MultiGroupPmx`, `MultiGroupOx` and `Rejuvenate` keep the groups of their parents, and `Swap` and `Inversion` stay inside one group of a chromosome with groups. The other engines do not support the type. Without a template `MultiGroupPmx` and `MultiGroupOx` return a `ConfigurationError` that names `with_chromosome_template`, and a DNA that does not have as many genes as the groups cover is an error, not a panic. `MultiGroupPmx` also returns a `CrossoverError`, not a panic, when a group does not hold the same gene IDs in both parents. A custom chromosome whose `group_ranges()` leaves out part of the DNA gets that length error too. Chromosomes without groups, and runs without a template, give the same seeded results as before.
- Behaviour change: `Mutation::Insertion` is no longer valid for `MultiUniqueChromosome`. An insertion adds a gene and breaks the groups, so `Ga::build()` and `check_operators` of the other engines return a `ConfigurationError` that names it. `Swap` and `Inversion` are the valid mutations.
- `CmaEngine`, `PsoEngine`, `EdaEngine` and `EdaRealEngine` now call their specific observers. `CmaEngine::with_cma_observer`, `PsoEngine::with_pso_observer`, `EdaEngine::with_eda_observer` and `EdaRealEngine::with_eda_observer` attach a `CmaObserver`, a `PsoObserver` or an `EdaObserver` next to the `GaObserver` of `with_observer`; both are notified in the same run. Eight hooks that no engine called before now fire: `on_sigma_updated`, `on_covariance_updated` and `on_eigendecomposition_complete` for CMA, `on_velocity_updated`, `on_personal_best_updated` and `on_global_best_updated` for PSO, and `on_model_updated` and `on_offspring_sampled` for both EDA engines. `on_eigendecomposition_complete` is not called on `wasm32`, which has no clock, and no clock is read unless a `CmaObserver` is attached. The condition number of `on_covariance_updated` comes from the last eigendecomposition, so it can be up to `t_eigen - 1` generations old. Observing changes no seeded result.
- Behaviour change: `RouletteWheel` and `StochasticUniversalSampling` weigh an individual by its distance to the worst one when a fitness is negative or the total is not positive, also with `Maximization`. A maximising run whose fitness values are all 0 or less used to evaluate only the initial population, because the selection returned no parents. A run with some negative values and a positive total now chooses other parents, so its seeded results change. Runs whose fitness is never negative keep their seeded results, and so do `Minimization` and `FixedFitness` runs. Called directly, the two selection functions return groups for any fitness without NaN, and an infinite total no longer panics.
- `multi_objective::indicators::hypervolume` is exact for 2 or more objectives. It returned `InvalidIndicatorConfiguration` for any other number than 2, and the error for fewer than 2 objectives now reads "at least 2". `SmsEmoaGa` works with 3 or more objectives; before, it failed with `InvalidIndicatorConfiguration` in its first generation. The cost is O(n^(d-1) log n) in the number of points n and objectives d, and `SmsEmoaGa` computes it for every point of its worst front in every generation, so the time grows quickly with the objectives; there is no limit and no sampling. For more than 4 or 5 objectives use NSGA-III or MOEA/D. Results with 2 objectives do not change, except that a NaN in a point or in the reference point is now an error instead of a NaN result.
- Behaviour change: `learning_rate` of `AosStrategy::ProbabilityMatching` and `c` of `AosStrategy::AdaptivePursuit` were ignored and now scale the step: `alpha * learning_rate` and `min(beta * c, 1.0)`. With the defaults the Probability Matching step goes from 0.8 to 0.24 and the Adaptive Pursuit step from 0.5 to 0.75, once the exploration phase (half the reward window) is over. Seeded and unseeded runs with `with_crossover_portfolio` or `with_mutation_portfolio` change, also those that set no strategy, because the default is `AosStrategy::pm_default()`. Runs with the bandit and runs without a portfolio do not change. `learning_rate: 1.0` and `c: 1.0` give the old results. See `MIGRATION.md` and `docs/aos.md`.
- The guides and rustdoc say which engine takes which specific observer, which operators suit `MultiUniqueChromosome`, that the children of `MultiGroupPmx` equal their parents (its cut covers the whole group; `MultiGroupOx` is the crossover that mixes them), and what the weights of the proportionate selections are.
- See `MIGRATION.md`.

### Deprecated — Traits that nothing uses (GitHub #306, Phase 98)
- `traits::MultiCaseFitness` is deprecated since 3.2.0. No engine or operator uses it, and implementing it does not enable the lexicase selections, which read the scores through `VectorFitness`. Use `VectorFitness`.
- `traits::GroupAware` is deprecated since 3.2.0. No engine or operator uses it; the multi-group crossovers and mutations call `LinearChromosome::group_ranges()`. Use that method.
- Both traits stay in the public API and the crate builds without warnings; code that uses one gets a compiler warning that names the replacement. They are removed in the next major release.

### Fixed — Mutations that need engine state
- `Mutation::NonUniform` now works. It returned an error in every engine although its message said that the engine applied it; `CellularEngine` and `AlpsEngine` hid the error and did not mutate. The engines now pass it the current generation and their `max_generations`.
- `Mutation::Differential` now works in every engine with mutation, not only in `Ga`. `Nsga2Ga`, `Nsga3Ga` and `MoeaDGa` used to reject it, and the others failed or did nothing.
- Both operators accept any chromosome whose genes are `Range<T>`, not only the built-in `Range<T>` chromosome, so they can be used with custom multi-objective chromosomes.
- `IslandGa` accepts `ChromosomeLength::Variable`, so `Mutation::Insertion` and `Mutation::Deletion` work there, and it applies `with_length_penalty` to its survivor selection.

### Fixed — `ProblemSolving::FixedFitness` always prefers the fitness closest to the target
- Some parts of a run took the highest fitness as the best and others the lowest. The best chromosome, elitism, extension strategies, local search, penalties, parsimony pressure, stagnation, adaptive operator rewards and statistics of `Ga`, and the global best, migration and statistics of `IslandGa`, now all use the distance to the target, as the survivor operators already did. The Scatter Search reference set and the statistics of the DE, CMA-ES, PSO and EDA engines follow the same rule.
- `HillClimbEngine` and `PermutateEngine` stop when they reach the target of a `FixedFitness` problem. Before, they never did. With `Minimization` and `Maximization` they now also stop on the target itself, not only past it.
- `LocalSearchContext::with_fitness_target` gives an operator under test the target. Without one, `is_better` still prefers the lower fitness.
- Behaviour change: runs with `FixedFitness` can return a different best individual, and seeded ones give different numbers. The other `Minimization` and `Maximization` runs are unchanged. `Population::fitness_calculation` and `decide_best_chromosome`, which receive no target, now prefer the lowest fitness for `FixedFitness`, not the highest.

### Fixed — Parent selection follows `ProblemSolving`
- Every selection operator preferred the higher fitness, so runs with `Minimization` (the default) chose the worst parents and only the survivor step corrected it. `Ga` (including `run_lexicase` and `select_parents_lexicase`), `IslandGa`, `GpGa` and `CellularEngine` now select in the direction of the problem, and by distance to the target for `FixedFitness`. Lexicase applies it to every case.
- `RouletteWheel` and `StochasticUniversalSampling` weigh an individual by its distance to the worst one when the goal is not `Maximization`, so they also work with zero or negative fitness there.
- `Survivor::DeterministicCrowding` keeps the better of offspring and parent in the direction of the problem, not always the higher one.
- The adaptive probabilities (`with_adaptive_ga`) protect the better parents in the direction of the problem, and fitness sharing makes a crowded individual worse in every direction. Before, sharing rewarded crowding when minimising. With `Maximization` this changes the sharing of negative fitness only.
- Behaviour change: `Minimization` and `FixedFitness` runs give different results, seeded or not. They converge faster, and can converge too early on problems with many local optima if the mutation steps are small. See `MIGRATION.md`.
- Functions called directly (`selection::factory`, `selection::factory_lexicase`, the operators, `deterministic_crowding`, `aga_probability`, `apply_fitness_sharing`) receive no `ProblemSolving` and still prefer the higher fitness.

### Fixed — Survivors that depend on the age
- `Ga` stored the birth generation as the age, and `IslandGa` and `GpGa` stored none. `Survivor::MuCommaLambda` and `Survivor::Age` therefore kept the initial population of a `Ga` for the whole run, and `DeterministicCrowding` took it for the offspring. Offspring are now born at age 0 and everyone ages by 1 in every generation.
- When there are fewer offspring than `population_size`, `Survivor::MuCommaLambda` fills the remaining places with the best parents, so the population does not shrink. The function `mu_comma_lambda` still returns only offspring.
- `IslandGa` without `with_number_of_couples` made no offspring at all. It now uses half the population, like `Ga` and `GpGa`.

### Fixed — Solutions with the same gene ids were taken for equal
- Several parts of the crate compared DNA by gene id only. The genes of a `Range` chromosome usually share one id and the id of a `Binary` gene is its position, so different solutions looked identical. They now compare the values of `Range`, `MultiRangeGenotype` and `Binary` genes too. Other gene types are still compared by id.
- Niching measures the Euclidean distance for numeric genes and counts the differing genes otherwise. Before, it put a whole `Range` or `Binary` population in one niche and separated nothing.
- `Survivor::DeterministicCrowding` pairs each offspring with the closest parent by the same distance.
- `Extension::MassDeduplication` no longer deletes individuals with different values.
- `HallOfFame` no longer rejects a solution because one with the same ids is already archived.
- `with_seeds` works with `Binary` chromosomes, and with `Range` chromosomes that have a single allele. Before, `run()` could end in an `InitializationError`.
- Behaviour change: runs that use these features with `Range`, `MultiRangeGenotype` or `Binary` genes give different results, and `sigma_share` is now a distance between values for numeric genes. `hall_of_fame::genotypic_distance` still compares ids only.

### Fixed — Operators of `UniqueChromosome`
- `UniqueChromosome` accepts `Mutation::PermutationInsert`, `Mutation::Scramble` and `Crossover::Cycle`, and `Ga::build()` rejects `Mutation::Insertion`. 3.0.0 renamed the permutation move to `PermutationInsert`, but the list kept `Insertion`, which changes the length and returned an error when the run started.
- The `job_scheduling` example uses `PermutationInsert` and runs again.

### Fixed — Hall of Fame
- The `HallOfFame` of a `Ga` ranks its entries in the direction of `ProblemSolving`. Before, it archived the worst solutions of a `Minimization` run. An archive created with `HallOfFame::new` still prefers the higher fitness.
- `DistanceMetric::Fitness { min_distance }` now rejects a solution whose fitness is closer than `min_distance` to an archived one, as documented. Before, it did nothing.

### Fixed — `MoeaDGa` and `SmsEmoaGa`
- `ObjectiveDirection::Maximize` works in both. `MoeaDGa` moved away from the optimum, and `SmsEmoaGa` kept the worst individuals or stopped with an error.
- `SmsEmoaGa` no longer stops with an error when an offspring is worse than the reference point. That offspring contributes nothing and is removed first.
- `MoeaDGa` compares an offspring and the solution of a neighbour with the weights of that neighbour, as the algorithm defines. It used the weights of another sub-problem for the offspring. Results of seeded runs change.

### Fixed — IBEA kept none of its offspring
- `IbeaGa` appended the offspring of each generation and then cut the population back to its first `population_size` individuals, the parents. It returned the non-dominated part of the initial population whatever the number of generations. The offspring now compete with their parents in the environmental selection. Behaviour change: results differ, and `on_environmental_selection` reports the individuals really removed.

### Fixed — Chromosomes that know their own fitness

- `Ga` runs without `with_fitness_fn` evaluate the initial population when the length is fixed. Its fitness stayed at 0.0, which won every minimising run.

### Fixed — Termination and NaN fitness
- A second run of the same `Ga`, with `run()` or `run_lexicase()`, no longer starts with the termination cause of the previous one.
- `IslandGa` stops when its best fitness goes past the target without hitting it exactly (`Minimization` and `Maximization`).
- A NaN objective no longer disturbs the order of the finite ones in the NSGA-II, SPEA2 and MOEA/D sorts and in the hypervolume and spread indicators.

### Changed — Documentation
- The README and all the pages in `docs/` are checked against the code: wrong names, defaults and examples are corrected.
- `cargo test --doc` compiles and runs the complete examples of the README and the guides.

## [3.1.0] - 2026-12-15

### Added — Permutation local search (GitHub #296, #153, Phase 89)
- `PermutationHillClimbing` and `SimulatedAnnealing` local search operators for permutation chromosomes (`UniqueChromosome`), with `PermutationHillClimbingConfig`, `SimulatedAnnealingConfig`, `HillClimbingAcceptance` and `PermutationNeighbourhood` (`Swap`, `Insertion`, `TwoOpt`, `Mixed`)
- `LocalSearch::PermutationHillClimbing(cfg)` and `LocalSearch::SimulatedAnnealing(cfg)` enum variants
- `MoveDelta` trait and `PermutationMove` (`Swap`, `Insert`, `Reverse`) with `with_delta(...)` on both operators, so a user can price a move in O(1) (for example a 2-opt tour-length delta); the hook is bypassed under constraint penalties and the final solution is always re-evaluated once
- `ChromosomeLocalSearch::requires_permutation()` and `OperatorCompat::is_permutation_encoding()`: `Ga::build()` rejects permutation operators on non-permutation chromosomes
- `LocalSearchStats.delta_evaluations` (serde default, counted separately from `evaluations`), `LocalSearchContext::penalties_active()` and `count_delta_evaluations()`
- `SimulatedAnnealingConfig` default `target_acceptance` is `0.3`, chosen with a recorded TSP sweep
- `examples/tsp_local_search.rs` (closes #153): plain GA vs memetic hill climbing vs memetic simulated annealing with a 2-opt delta hook, with full and delta evaluation counts; added to the examples smoke workflow
- `benches/local_search.rs` divan benchmark and a rewritten `docs/memetic.md`

### Fixed — Local search statistics (Phase 89)
- `LocalSearchStats.improved` counts strict improvements only (a candidate left unchanged or equal is no longer counted)
- The local-search step no longer reads the clock on `wasm32` (`elapsed` is `0.0` there), so it compiles and runs for `wasm32-unknown-unknown`

### Added — Pluggable local search (GitHub #294)
- `ChromosomeLocalSearch<U>` object-safe trait for custom local search operators
- `LocalSearchContext` with deterministic per-call RNG (`make_rng_stream`), generation, optional deadline, `ProblemSolving`, and `is_better`/`expired` helpers
- `Ga::with_local_search_operator(Arc<dyn ChromosomeLocalSearch<U>>)` — custom operator takes precedence over built-in `LocalSearch` enum
- Concrete adapters for `LocalSearch` enum, `HillClimbingConfig`, and `LegacyLocalSearch<T>` — no blanket impl (coherence safe)
- Deterministic per-call RNG via `rng::make_rng_stream(seed, generation, index)` — cross-thread reproducibility at step level
- `HillClimbingConfig` now supports `Range<f32>` chromosomes (computed in f64, clamped, then narrowed via `narrow_keep_finite`); `Range<f64>` unchanged
- `HillClimbingConfig` follows `ProblemSolving` direction (`is_better`) and honours `LocalSearchConfiguration.hill_climbing`; legacy `LocalSearchOperator` impl preserved byte-for-byte
- N-Queens example (`examples/memetic_nqueens.rs`) with min-conflicts swap operator on `UniqueChromosome<i32>`

### Fixed — Local search and constraint penalties (GitHub #294)
- `HillClimbing` inside `Ga` follows `Maximization` and `LocalSearchConfiguration.hill_climbing` (was ignored, only minimised)
- Constraint penalties are **subtracted** when maximising (D-02) — results change for Maximization with a penalty strategy
- Local search compares and stores **penalised fitness** when penalty strategy configured; engine does not re-penalise operator's result (D-01)
- `FeasibilityRules` does not affect local search (D-03)
- A registered operator and the builder's local-search configuration survive checkpoint resume

### Changed — Local search (GitHub #294)
- Operator errors stop the run with `GaError` (was silently ignored)
- `build()` rejects `HillClimbing` on unsupported chromosome types (now only `Range<f64>` and `Range<f32>`) and local search without a fitness function
- A result worse than the input is reverted (engine restores DNA and fitness)
- Seeded results of memetic runs differ from 3.0.0 because local search now uses its own RNG stream (`ctx.rng`)

### Added — Local search statistics & observer (GitHub #295, Phase 88)
- `LocalSearchStats` struct with `applied`, `improved`, `improvements`, `best_delta`, `evaluations`, `elapsed` fields
- `GenerationStats.local_search: Option<LocalSearchStats>` — `None` when local search is disabled; `Some(zeroed)` when configured but skipped (e.g., `EveryNGenerations` off-cycle); `Some(populated)` when local search was applied
- `GaObserver::on_local_search(&LocalSearchStats)` hook with default no-op implementation — existing observers compile unchanged
- `CompositeObserver` fans out `on_local_search` in registration order
- `LogObserver::on_local_search` emits structured `log::debug` with all 6 fields (target `ga_events`, method `run`)
- `TracingObserver::on_local_search` emits `tracing::debug` event inside generation span with all 6 fields
- `MetricsObserver::on_local_search` emits dedicated `ga.local_search.*` metrics namespace (counters for `applied`, `improved`, `improvements`, `evaluations`; gauge for `best_delta`; histogram for `elapsed_ms`)
- Evaluation counting now includes all fitness calls made by custom operators through the provided fitness function wrapper
- `best_delta` is always positive for improvement (regardless of minimization/maximization) and always finite
- Zero overhead when local search is disabled — `local_search_step` is not called; `GenerationStats.local_search` remains `None`
- v3.0.0 checkpoint compatibility: `#[serde(default)]` on `local_search` field, `LocalSearchStats` derives `Default`
- `GenerationStats` derives `Default` — all optional fields default to `None`/`0`

### Changed — GenerationStats struct literal migration
- `GenerationStats` construction now requires `local_search` field (defaults to `None` via `Default`)
- Downstream code constructing `GenerationStats` directly must add `local_search: None` or `local_search: Some(...)`
- This is a source-compatible change for `from_fitness_values` users; only direct struct literals need update
- 4 in-repo struct literals updated: `from_fitness_values`, test helpers, and serialization tests

### Added — f32 RealGene support (GitHub #293, part 1)
- `RealGene` trait implemented for `Range<f32>` and `MultiRangeGenotype<f32>` — all five RealGene engines (DE, Scatter Search, CMA-ES, PSO, EDA) now accept f32 genes with the same ergonomics as f64
- Operator × gene-type coverage test (`tests/operations/test_f32_coverage.rs`) — compile-time exhaustive match ensures every real-valued mutation/crossover variant is classified and tested on f32 (and f64 baseline); fails to compile if a new variant is added without f32 support

### Fixed — f32 operator non-finite guard
- All 9 mutation narrowing sites (Gaussian, Cauchy, LevyFlight, Polynomial, Uniform, NonUniform, Differential, SelfAdaptiveGaussian) and 9 crossover narrowing sites (SBX, Arithmetic, BlendAlpha, UNDX, SPX, PCX) now guard against non-finite f32 results and f32 overflow
- New `narrow_keep_finite` helper in `src/operations/narrowing.rs` keeps the previous gene value when the narrowed f32 is NaN, ±inf, or overflowed; f64/i32/i64 paths are untouched (D-02)
- f64 `to_bits` fingerprints and 4 golden tests remain byte-identical after every operator-file edit (F32-05 phase gate)

### Added — Documentation
- `src/traits/real_gene.rs` module doc: f32 genes section, precision floor table, limitations, runnable f32 doctest
- `docs/traits.md`: new `RealGene` section with behaviour table, f32 example, precision floor, checkpoint trust note
- `docs/engines.md`, `docs/pso.md`, `docs/cma.md`, `docs/eda.md`: variable type lines updated to include f32 genes and link to RealGene docs
- Stale pre-Phase-56 `DeGene` reference in `docs/engines.md` replaced with `RealGene`

### Added — f32 Genetic Programming support (GitHub #293, part 2)
- `MathNode32` primitive set for f32 Genetic Programming (GPF-01)
- `Node<MathNode32>::eval_with_vars(&[f32]) -> f32` for native f32 variable injection (GPF-02)
- `sanitize_f32_fitness` helper to replace non-finite fitness from f32 evaluation with worst finite value per optimization direction (GPF-03)
- `gp_symbolic_regression_f32` example demonstrating f32 symbolic regression (GPF-04)
- Serde support for `MathNode32` behind `serde` feature flag (D-05)

### Changed
- `ProtectedDiv` threshold for f32 is `1e-6` (vs `1e-10` for f64) to match f32 precision
- f32 GP convergence uses `F32_TOL = 1e-4` relative tolerance (Phase 85 convention)

## [3.0.0] - 2026-06-24

v3.0.0 is a major release focused on **advanced representations, alternative metaheuristics, and architecture simplification**. It introduces five new optimization engines (CMA-ES, PSO, EDA, HillClimb, Permutate), three new genotypes for permutation and per-gene-bounded problems, tree chromosomes for Genetic Programming, variable-length chromosomes, lexicase selection, batch & surrogate-assisted fitness evaluation, and removes the long-deprecated `Reporter<U>` API. See [`MIGRATION.md`](./MIGRATION.md) for migration recipes for every breaking change.

### Added — New engines
- **`CmaEngine<U>`** (`cma` module) — Covariance Matrix Adaptation Evolution Strategy. Hansen-default parameter formulas (auto `cc` / `cs` / `c1` / `cmu`), Jacobi eigendecomposition + Box-Muller sampling (no LAPACK, WASM-compatible). `CmaConfiguration` builder with `with_sigma0()`, `with_population_size()`, `with_cc()` / `with_cs()` / `with_c1()` / `with_cmu()`, `with_fitness_target()`, `with_problem_solving()`.
- **`RestartStrategy::Ipop` / `Bipop`** for `CmaEngine` — Hansen-2009 increasing-population and bi-population restart strategies for multimodal problems. Emits `RestartEvent` via new `GaObserver::on_restart` hook.
- **`PsoEngine<U>`** (`pso` module) — Particle Swarm Optimization with `PsoConfiguration` builder. `PsoInertia::{Constant, LinearDecay, RandomRange}`, `PsoTopology::{Global, Ring, VonNeumann}`, absorbing-boundary handling, full observer wiring.
- **`EdaEngine<U>` / `EdaRealEngine<U>`** (`eda` module) — Estimation of Distribution Algorithm (UMDA). Bernoulli model for binary chromosomes, Gaussian model for continuous. No crossover/mutation — samples directly from the learned distribution. `EdaConfiguration` builder, `EdaResult<U>` output.
- **`HillClimbEngine<U>`** (`hill_climb` module) — Local-search baseline strategy with `HillClimbMode::Stochastic` and `SteepestAscent`. Implements the new `Strategy<U>` trait.
- **`PermutateEngine<U>`** (`permutate` module) — Exhaustive permutation enumeration with a hard safety gate (returns `GaError::PermutationSpaceExceeded` instead of silently running out of memory).
- **`GpGa<N>`** (`gp` module) — Genetic Programming engine on tree chromosomes (`GpChromosome<N>`). Ramped half-and-half initialization, subtree crossover, `GpMutation::{SubtreeMutation, PointMutation, HoistMutation}`, bloat control via `max_depth` and `max_node_count`. Built-in primitive sets: `MathNode` (symbolic regression, with `Const(f64)` ephemeral random constants and `Var(usize)` indexed variables), `BoolNode` (classification trees). `Display` impl prints the evolved program as a Lisp S-expression. Serde support is stack-safe via `serde_stacker` (trees of depth ≥ 64 round-trip without overflow).

### Added — Trait system & chromosome representations
- **`LinearChromosome: ChromosomeT`** supertrait — captures the flat-slice DNA contract (`dna()`, `dna_mut()`, `set_dna()`, `new_gene()`, `set_gene()`). All linear operators now bound on `LinearChromosome` rather than `ChromosomeT`. Tree chromosomes deliberately do **not** implement this trait, making linear-vs-tree mismatches a compile-time error.
- **`TreeChromosome: ChromosomeT`** supertrait — `tree()`, `tree_mut()`, `depth()`, `node_count()` contract for tree-shaped chromosomes. `GpChromosome<N>` is the canonical implementor.
- **`RealGene`** trait (renamed from `DeGene`) in `src/traits/real_gene.rs` — shared real-valued-arithmetic contract for `DeEngine`, `ScatterEngine`, `CmaEngine`, `PsoEngine`. New `bounds()` method.
- **`MultiCaseFitness: ChromosomeT`** trait — per-test-case fitness used by lexicase selection and reused by `GpChromosome` for program-synthesis problems.
- **`Strategy<U>`** trait — unified engine entry point for alternative-strategy engines (`HillClimbEngine`, `PermutateEngine`).
- **`SelfAdaptive: ChromosomeT`** trait — chromosomes carrying their own mutation parameters (sigma) for self-adaptive ES-style updates.
- **`VectorFitness`** trait — for chromosomes returning multi-dimensional fitness vectors.
- **`UniqueChromosome<T>`** + **`UniqueGenotype<T>`** — permutation chromosomes with no duplicate genes (TSP, scheduling, ordering).
- **`MultiRangeChromosome<T>`** + **`MultiRangeGenotype<T>`** — per-gene independent `(min, max)` bounds.
- **`MultiUniqueChromosome<T>`** — multiple independent permutation groups within one chromosome.
- **Variable-length chromosomes** — `ChromosomeLength::Variable { min, max }` policy, `Mutation::Insertion` / `Mutation::Deletion` operators, `Crossover::VariableLength(AlignmentStrategy::{Trim, Pad})`, parsimony pressure via `with_length_penalty()`. Fixed-operator guard panics in `build()` if a variable-length mutation is configured on a `Fixed` chromosome.
- **Lexicase Selection** — `Selection::Lexicase` + `Selection::EpsilonLexicase` for problems with per-case fitness; behavioral-diversity CI test.
- **Multi-parent crossover** — `Crossover::Undx`, `Crossover::Spx`, `Crossover::Pcx` for real-valued chromosomes via the `RealValued` marker trait.
- **Self-adaptive Gaussian mutation** — `Mutation::SelfAdaptiveGaussian` with log-normal sigma update.

### Added — Framework extensions
- **`ConstraintHandling`** + **`PenaltyStrategy::{Static, Dynamic, Adaptive, Death}`** + Deb's feasibility rules + `RepairOperator` (Phase 40).
- **`HallOfFame<U>`** + **`HallOfFameConfig`** + **`DistanceMetric`** — bounded elite archive with deduplication and optional minimum-distance diversity (Phase 41).
- **Warm starting & population seeding** — initial population, seeded population, checkpoint resumption (Phase 42).
- **`AosStrategy`** + **`AosState`** — Adaptive Operator Selection with Probability Matching, Adaptive Pursuit, and Multi-Armed Bandit credit assignment (Phase 43).
- **`BatchFitnessEvaluator<U>`** trait — single-call fitness evaluation for a batch of chromosomes (enables GPU / API-based evaluators). Wired into `Ga` and `CmaEngine`; mutually exclusive with the scalar `fitness_fn` (Ga: `ConfigurationError`; CMA: last-writer-wins, documented).
- **Fitness cache** — opt-in via builder flag; cache hit rate exposed in `GenerationStats`. WASM-compatible (no threads, no `std::time`).
- **`SurrogateModel<U>`** trait — surrogate-assisted evaluation. Attach via `.with_surrogate(model, prescreening_fraction)`; only top-fraction surrogate-ranked offspring proceed to true fitness. True-fitness call count exposed in `GenerationStats` and observable via `GaObserver`.

### Added — Observability
- **`GaObserver::on_restart`** hook — fires when `CmaEngine` triggers an IPOP/BIPOP restart, carrying a `RestartEvent` with `RestartKind`, generation number, and new population size.
- All five new engines (`CmaEngine`, `PsoEngine`, `EdaEngine`, `HillClimbEngine`, `PermutateEngine`) accept `Option<Arc<dyn GaObserver<U>>>` with the same zero-overhead `None` branch.

### Added — Visualization
- **`visualization::plot_pareto_front`** (`visualization` feature) — 2D and 3D Pareto-front plotting for multi-objective runs. New `--plot` flag on `nsga2_zdt1`, `spea2_zdt1`, `sms_emoa_zdt1`, `ibea_zdt1`, `nsga3_dtlz2`, `rastrigin` examples produces PNG/SVG output. Pre-rendered images committed to `docs/images/` and linked from `README.md`.
- **`visualization::plot_true_fitness_calls`** — surrogate-savings chart.

### Added — Examples
- `cma_es_rastrigin` — CMA-ES on Rastrigin.
- `ipop_rastrigin` — CMA-ES with IPOP restarts on multimodal Rastrigin (DIMENSIONS=10, stagnation_threshold=50, max_restarts=3).
- `pso_rastrigin` — PSO on Rastrigin.
- `eda_trap` — UMDA on the deceptive trap problem.
- `surrogate_rastrigin` — Surrogate-assisted GA on Rastrigin.

### Added — Dependency hygiene
- **`logging` feature (default-on)**. Disable via `default-features = false` to shed the `log` crate entirely for ultra-lean / embedded / wasm-only builds. The library uses an internal macro family (`crate::log_info!`, `crate::log_debug!`, `crate::log_trace!`, `crate::log_warn!`, `crate::log_error!`) that expands to `::log::*` when the feature is enabled and to `()` when disabled. `LogObserver` is only available when `logging` is on. (Phase 68 / Plan 68-02)
- **`parallel` feature (default-on)**. Disable via `default-features = false` to shed rayon + crossbeam dependencies for embedded / wasm-only builds. All rayon call-sites are gated under `#[cfg(all(not(target_arch = "wasm32"), feature = "parallel"))]`; sequential fallbacks are provided under `#[cfg(any(target_arch = "wasm32", not(feature = "parallel")))]`. Phase 69 Action #3.

### Changed (breaking)
- **Library no longer auto-installs `env_logger`**. Apps wanting log output must call `env_logger::init()` (or any other `log` subscriber) themselves in `main()`. Sheds ~12 transitive deps; `env_logger` is now a dev-dependency only. (Phase 68 / Plan 68-01)
- **`ChromosomeT` split** — `ChromosomeT` is now a minimal core (fitness, age). The flat-slice DNA surface moved to the new `LinearChromosome: ChromosomeT` supertrait. Custom chromosome implementors must split their impls. Tree chromosomes implement `TreeChromosome: ChromosomeT` instead.
- **`DeGene` → `RealGene`** hard rename. Trait moved to `src/traits/real_gene.rs`. Affects custom `DeEngine` / `ScatterEngine` impls.
- **`LinearChromosome::default(mut self) -> Self`** reset helper renamed to `reset()` to avoid clashing with `std::default::Default`.
- **`Mutation` enum variant parameters** — adjusted for clarity (see `MIGRATION.md` for full mapping).
- **`SelectionOperator::select`** return-type tightened (see `MIGRATION.md`).
- **`ChromosomeLength`** replaces `LimitConfiguration::genes_per_chromosome` — chromosome-length policy now lives with the chromosome, not the limits.
- **`StoppingCriteria` struct flattened** — its three fields (`stagnation_generations`, `convergence_threshold`, `max_duration_secs`) become individual builder methods on the engine configuration.
- **`LimitConfiguration` field removals** — `needs_unique_ids` and `alleles_can_be_repeated` removed. Use `UniqueChromosome<T>` / `UniqueGenotype<T>` for permutation problems.
- **`GaConfiguration` fields** are now `pub(crate)`. External read access goes through accessor methods.

### Removed
- **`configuration::LogLevel` enum** and **`ConfigurationT::with_logs()` builder method** — both only configured the now-removed `env_logger` auto-installer. Filter log verbosity via `RUST_LOG` or your own subscriber. (Phase 68 / Plan 68-01)
- **`Reporter<U>` trait** and built-in `NoopReporter`, `SimpleReporter`, `DurationReporter` (deprecated since 2.2.0). Use `GaObserver<U>` + `LogObserver` instead. `.with_reporter()` builder method removed; use `.with_observer()`.

### Architecture & quality
- Non-breaking directory reorganization: `src/engines/`, `src/types/`, `src/observe/`, `src/traits/` are the canonical sub-trees; `src/lib.rs` re-exports via `#[path]` aliases so the public API path is unchanged.
- `lib.rs` engine catalog and "When to Use Which Engine" decision table refreshed to cover all 17 engines.
- Repo hygiene: `*.log` added to `.gitignore`; stray `server.log` removed from working tree.
- Tune `[profile.dev]`, `[profile.dev.package."*"]`, and `[profile.test]` for faster local dev/test wall-clock (~5-15 % clean dev build; ~50 % test runtime). See `docs/DEVELOPMENT.md` §Cargo profiles. (Phase 67 / Plan 67-01)
- CI switched from `cargo test` to `cargo nextest run` in `rust-unit-tests.yml`, `coverage.yml` (`cargo llvm-cov nextest`), and installs nextest in `wasm-check.yml` for future-proofing. Local `cargo test` workflow unchanged. (Phase 67 / Plan 67-02)
- CI now installs and uses `mold` as the Linux linker in `rust-unit-tests.yml`, `coverage.yml`, `rust-clippy.yml`, `examples-smoke.yml`. `.cargo/config.toml` declares `linker = "clang"` + `-fuse-ld=mold` for `x86_64-unknown-linux-gnu`; a commented-out lld block documents the macOS opt-in. WASM block preserved. (Phase 67 / Plan 67-03)
- CI now uses `mozilla-actions/sccache-action@v0.0.9` with `RUSTC_WRAPPER=sccache` across five workflows (`rust-unit-tests.yml`, `coverage.yml`, `wasm-check.yml`, `rust-clippy.yml`, `examples-smoke.yml`). Cache hit-rate logged via `sccache --show-stats`. `build-perf-gate.yml` intentionally excluded to preserve cold-build measurements. (Phase 67 / Plan 67-04)
- Bench harness migrated from criterion to divan (Phase 69 Action #7). All 13 bench files (`selection`, `crossover`, `mutation`, `survivor`, `ga_run`, `nsga2`, `island_ga`, `de`, `scatter`, `alps`, `cellular`, `rastrigin`, `metrics_observer`) ported to divan 0.1.21. criterion removed from `[dev-dependencies]`. No public-API change. (Phase 69 / Plan 69-01)
- `src/engines/ga.rs` (3342 lines) split into 11 submodules under `src/engines/ga/`: `mod.rs` (orchestrator), `lifecycle.rs`, `generation.rs`, `adaptive.rs`, `aos.rs`, `extension.rs`, `cache.rs`, `batch.rs`, `stats.rs`, `observer.rs`, `stopping.rs`. No API change; zero semantic change verified via cargo expand symbol diff and 1661 passing tests. (Phase 69 / Plan 69-04). See `.planning/intel/ga-internals.md` for per-submodule responsibilities and visibility rules.
- Coverage baseline harness via `cargo-llvm-cov` + new CI gate enforcing per-module thresholds. (Phase 64 / Plan 64-01)
- v3.0.0 release notes & migration guide finalized — `MIGRATION.md` covers all 10 breaking changes with `### Compiler error` blocks; `## [3.0.0]` CHANGELOG entry dated and consolidated. (Phase 65 / Plans 65-01, 65-02)


---

## [2.4.0] - 2026-05-18

### Added
- **Standard benchmark functions** (`benchmarks` feature): comprehensive suite for evaluating optimization algorithms. Single-objective: `Ackley`, `Rastrigin`, `Sphere`. Bi-objective ZDT suite: `ZDT1`–`ZDT6`. Many-objective DTLZ suite: `DTLZ1`–`DTLZ7`. All functions implement the `BenchmarkFn` trait with unified `evaluate(&[f64]) -> Vec<f64>` interface, metadata bounds, and known optimum values. Gated behind the `benchmarks` feature flag — no impact on default builds.
- **Memetic algorithm framework** (`LocalSearch` operator): hill-climbing local search refinement that improves individual solutions after mutation. Configurable via `LocalSearchConfiguration` with `HillClimbingConfig` (step_size, max_iterations). Supports `Lamarckian` (genotype updated) and `Baldwinian` (fitness only) modes. Application strategies: `AllOffspring`, `BestN`, `Probabilistic`, `EveryNGenerations`. Integrated into the `Ga` generation loop via `.with_local_search()` builder method. New `LocalSearchOperator` trait for custom implementations.
- New example: `memetic_rastrigin.rs` demonstrating local search on the Rastrigin benchmark.
- **Comprehensive documentation refactor**: all 11 engines documented to "ficha técnica" standard with Description, When to Use, parameter tables, compilable examples, and cross-references. All 19 example files have inline doc comments (`/*!` / `//!` blocks). Crate-level `src/lib.rs` expanded to 242 `//!` lines covering all engines, feature flags, and decision guidance. 17 new `docs/` guide files (per-engine guides + concept guides). `docs/examples.md` and `docs/engines.md` rewritten with current API. Zero `cargo doc --no-deps` warnings.

---

## [2.3.0] - 2026-04-27

### Added
- **`GaObserver<U>` trait** (`observer` module): telemetry-agnostic observability hook with 12 lifecycle callbacks covering generation start/end, operator results (selection, crossover, mutation, survivor), extension events, new-best events, and run start/finish. All methods have default no-op implementations for forward compatibility.
- **`ExtensionEvent` struct**: carries the extension strategy name, generation number, and diversity value at the moment an extension was triggered — passed to `on_extension`.
- **`NoopObserver`**: zero-cost `GaObserver` implementation for when no observer is needed.
- **`LogObserver`**: drop-in replacement for the previous hardcoded `log!()` calls. Implements all 12 `GaObserver` hooks (and both sub-trait extensions) with identical log output. Zero behavior change for existing setups.
- **`TracingObserver`** (`observer-tracing` feature): structured OpenTelemetry-compatible spans and events via the `tracing` crate. Each generation opens a span; operator results and special events become child spans/events. Gated behind the `observer-tracing` feature flag — no impact on default builds.
- **`IslandGaObserver<U>` sub-trait**: extends `GaObserver<U>` with Island-GA-specific hooks (`on_migration`, `on_island_generation_complete`). `LogObserver` implements this trait.
- **`Nsga2Observer<U>` sub-trait**: extends `GaObserver<U>` with NSGA-II-specific hooks (`on_front_assigned`, `on_crowding_distance_computed`). `LogObserver` implements this trait.
- **`AllObserver<U>` supertrait**: blanket supertrait combining `GaObserver<U>`, `IslandGaObserver<U>`, and `Nsga2Observer<U>` for observers that span all GA modes.
- **`CompositeObserver<U>`**: fan-out observer that forwards every hook call to a list of `Arc<dyn AllObserver<U>>` observers. Constructed with a fluent `add()` builder. Enables combining `LogObserver` + `TracingObserver` + `MetricsObserver` without custom glue code.
- **`MetricsObserver`** (`observer-metrics` feature): records per-generation gauges (`best_fitness`, `worst_fitness`, `avg_fitness`, `diversity`), histograms (crossover offspring count, mutation events), and counters (new-best events, extension triggers) via the `metrics` crate facade. Gated behind the `observer-metrics` feature flag — compatible with any `metrics`-compatible backend (Prometheus, StatsD, etc.).
- `Extension::as_str()` method: human-readable name for each extension strategy, used by `LogObserver` and `MetricsObserver`.
- Re-exports: `GaObserver`, `AllObserver`, `CompositeObserver`, `NoopObserver`, `LogObserver` available from the crate root.

### Changed
- `Ga<U>` now accepts an optional `Arc<dyn GaObserver<U>>` via `.with_observer(obs)`. All 12 hook call sites are wired into the execution loop; zero overhead when no observer is set (`Option::None` branch, no allocations).
- `IslandGa<U>` wired with `IslandGaObserver<U>` hooks at migration and per-island generation boundaries.
- `Nsga2Ga<U>` wired with `Nsga2Observer<U>` hooks at front-assignment and crowding-distance steps.
- `log!()` calls removed from `ga.rs` execution paths — all logging now routes through `LogObserver`.

### Deprecated
- `Reporter<U>` trait and `.with_reporter()` builder: superseded by `GaObserver<U>` + `LogObserver`. `Reporter<U>` remains functional for this release; it will be removed in a future version.

---

## [2.2.0] - 2026-03-22

### Added
- **Extension strategies for population diversity control**: optional diversity-rescue mechanisms that trigger when fitness standard deviation drops below a configurable threshold. Four strategies: `MassExtinction`, `MassGenesis`, `MassDegeneration`, `MassDeduplication`.
- `ExtensionOperator` trait for custom implementations.
- Builder methods: `with_extension_method()`, `with_extension_diversity_threshold()`, `with_extension_survival_rate()`, `with_extension_mutation_rounds()`, `with_extension_elite_count()`.
- **Population diversity metric**: `GenerationStats` now exposes a `diversity` field (fitness standard deviation) updated every generation. Extension strategies and adaptive mutation use it internally; users can read it in callbacks and reporters.
- **List genotype**: `genotypes::List<T>` and `chromosomes::ListChromosome<T>` for problems over finite symbolic alphabets (colors, directions, categories, etc.). Works with all existing operators. Includes `list_random_initialization` and `list_random_initialization_without_repetitions` initializers, plus a new `Mutation::ListValue` operator.
- **Reporter trait**: attach lifecycle observers to `Ga` via `.with_reporter(Box::new(r))`. Hooks: `on_start`, `on_generation_complete(&GenerationStats)`, `on_new_best(generation, chromosome)`, `on_finish(TerminationCause, &[GenerationStats])`. Zero overhead when no reporter is configured. Built-in: `NoopReporter`, `SimpleReporter` (stdout every N gens), `DurationReporter` (wall-clock timing summary).
- **Visualization** (`visualization` feature): generate PNG or SVG charts from run statistics — `plot_fitness`, `plot_diversity`, `plot_histogram`. Format detected from path extension. Powered by `plotters`; absent from the binary unless the feature is enabled.

---

## [2.1.0] - 2026-03-22

### Added
- **Extension strategies for population diversity control**: optional diversity-rescue mechanisms that trigger when fitness standard deviation drops below a configurable threshold. Four strategies: `MassExtinction`, `MassGenesis`, `MassDegeneration`, `MassDeduplication`.
- `ExtensionOperator` trait for custom implementations.
- Builder methods: `with_extension_method()`, `with_extension_diversity_threshold()`, `with_extension_survival_rate()`, `with_extension_mutation_rounds()`, `with_extension_elite_count()`.
- **Population diversity metric**: `GenerationStats` now exposes a `diversity` field (fitness standard deviation) updated every generation. Extension strategies and adaptive mutation use it internally; users can read it in callbacks and reporters.
- **List genotype**: `genotypes::List<T>` and `chromosomes::ListChromosome<T>` for problems over finite symbolic alphabets (colors, directions, categories, etc.). Works with all existing operators. Includes `list_random_initialization` and `list_random_initialization_without_repetitions` initializers, plus a new `Mutation::ListValue` operator.
- **Reporter trait**: attach lifecycle observers to `Ga` via `.with_reporter(Box::new(r))`. Hooks: `on_start`, `on_generation_complete(&GenerationStats)`, `on_new_best(generation, chromosome)`, `on_finish(TerminationCause, &[GenerationStats])`. Zero overhead when no reporter is configured. Built-in: `NoopReporter`, `SimpleReporter` (stdout every N gens), `DurationReporter` (wall-clock timing summary).
- **Visualization** (`visualization` feature): generate PNG or SVG charts from run statistics — `plot_fitness`, `plot_diversity`, `plot_histogram`. Format detected from path extension. Powered by `plotters`; absent from the binary unless the feature is enabled.

---

## [2.0.0] - 2026-03-01

### Added
- **Island Model GA** (`IslandGa`): evolve multiple sub-populations in parallel with configurable migration policies and topologies (ring, fully-connected, custom).
- **NSGA-II multi-objective optimizer** (`Nsga2Ga`): non-dominated sorting, crowding distance, per-objective direction (min/max), and constraint handling with constrained tournament selection.
- **Island + NSGA-II hybrid** (`IslandNsga2Ga`): orchestrator combining island model with NSGA-II for distributed multi-objective optimization.
- **Fitness sharing / niching**: maintain population diversity by penalizing similar individuals.
- **Elitism support**: `with_elitism(n)` preserves the top N individuals across generations.
- **Early-stop callbacks**: `ControlFlow`-based callbacks with per-generation `GenerationStats` (best/worst/avg fitness, std dev).
- **Compound stopping criteria** (`StoppingCriteria`): stagnation detection (N generations without improvement), convergence threshold (fitness std dev), and time limit (wall-clock seconds). New `TerminationCause` variants: `StagnationReached`, `ConvergenceReached`, `TimeLimitReached`.
- **Serde support** (feature flag `serde`): opt-in serialization/deserialization for all core types.
- **Checkpoint save/load**: save and restore GA progress to/from disk via the `serde` feature.
- **Seedable RNG**: reproducible GA runs with user-supplied random seeds.
- **New selection operators**: `Selection::Rank`, `Selection::Boltzmann`, `Selection::Truncation`.
- **New crossover operators**: `Crossover::SinglePoint`, `Crossover::Order` (OX), `Crossover::Sbx` (Simulated Binary), `Crossover::BlendAlpha` (BLX-α), `Crossover::Pmx` (Partially Mapped), `Crossover::Arithmetic`.
- **New mutation operators**: `Mutation::Value` (for `Range<T>`), `Mutation::BitFlip` (for binary chromosomes), `Mutation::Creep` (uniform perturbation), `Mutation::Gaussian` (normal perturbation), `Mutation::Polynomial`, `Mutation::NonUniform`, `Mutation::Insertion`.
- **New survivor strategies**: μ+λ and μ,λ survivor selection.
- `GaError` enum for structured error handling — all factories and operators return `Result<T, GaError>` instead of panicking.
- `stats` module with `GenerationStats` for per-generation tracking.
- `error` module (`src/error.rs`) with variants: `ConfigurationError`, `ValidationError`, `CrossoverError`, `MutationError`, `InitializationError`, `SelectionError`.
- `build()` validation step on `Ga`, `IslandGa`, `Nsga2Ga` builders.
- Standard trait implementations (`Debug`, `Clone`, `Default`, `PartialEq`) on core types.
- `dna_mut()` on `ChromosomeT` for zero-copy in-place gene edits.
- Operator traits (`SelectionOperator`, `CrossoverOperator`, `MutationOperator`) for extensibility.
- Builder methods: `with_sbx_eta()`, `with_blend_alpha()`, `with_mutation_step()`, `with_mutation_sigma()`, `with_stopping_criteria()`.
- OneMax binary example ("Hello World" of genetic algorithms).
- Comprehensive benchmark suite: hot-path benchmarks for `Ga::run`, NSGA-II, and Island GA.
- Extensive test coverage: unit tests for zero-coverage modules, edge-case tests for all operators, integration tests for NSGA-II, Island GA, AGA, niching, and Range chromosomes.
- `AGENT_INSTRUCTIONS.md` and `CONTRIBUTING.md`.

### Changed
- **BREAKING**: All thread-based parallelism replaced with `rayon` (`par_iter`, `into_par_iter`). Manual thread spawning removed.
- **BREAKING**: Parent pairs returned as `Vec<(usize, usize)>` instead of `HashMap<usize, usize>` (deterministic ordering, no duplicate key collisions).
- **BREAKING**: Mutation factory uses `ValueMutable` trait with default swap fallback instead of `Any`/`downcast`.
- **BREAKING**: `get_` prefix removed from accessor methods (e.g., `get_fitness()` → `fitness()`).
- **BREAKING**: Non-negative `i32` fields changed to `usize`.
- **BREAKING**: Builder pattern unified to consuming `self -> Self`.
- **BREAKING**: `ConfigurationT` broken into focused sub-traits.
- `ValueMutable` trait extended with `creep_mutate()` and `gaussian_mutate()` methods.
- `GeneT::get_id()` now returns `i32` directly (was wrapped).
- `ChromosomeT::set_dna` uses `Cow<'a, [Gene]>` to avoid redundant copies.
- Selection functions accept `&[U]` instead of `&Vec<U>`.
- Internal configuration structs use `#[derive(Default)]` where applicable.

### Removed
- `Any`/`downcast` usage in mutation factory.
- Manual thread spawning and join handles (replaced by `rayon`).
- `pprof` profiler integration from benchmarks (version incompatibility with Criterion 0.7+).

### Fixed
- Critical correctness bugs in selection, crossover, mutation, and fitness evaluation.
- Eliminated all panics and undefined behavior — safety hardening across the library.
- Eliminated all `clippy` warnings across library, tests, and benchmarks.
- SBX and BLX-α crossover enabled through enum dispatch via `Any` downcasting.
- Warnings added when `ValueMutable` defaults fall back to swap mutation.
- Flaky CI tests fixed (concurrency-safe RNG, increased time limits).

### Performance
- Parallelize NSGA-II objective evaluation with `rayon`.
- Parallelize island evolution with `rayon` `par_iter_mut`.
- Eliminate objectives cloning in NSGA-II by using slice references.
- Eliminate full population clone in best-chromosome update.
- Eliminate per-chromosome clone in fitness calculation.
- Use `select_nth_unstable` to clone only elite individuals in `extract_elite`.
- Use `HashSet` for segment membership in order crossover.
- Use `HashMap` for gene ID lookup in cycle crossover.
- Use `HashSet` for `unique_gene_ids` and O(N) `same_dna_length`.
- Use `truncate`/`drain` instead of loop `remove` in survivor selection.
- Use Fisher-Yates partial shuffle in random selection.

---

## [1.6.0] - 2024-10-30

### Added
- Benchmark suite using Criterion with `pprof` profiling for selection, crossover, mutation, and survivor operations.

### Fixed
- Cycle crossover bug: incorrect DNA generation for offspring during cycle detection ([#94](https://github.com/leimbernon/rust_genetic_algorithms/issues/94)).
- Inversion mutation crash: `None` reference error when accessing gene indices ([#95](https://github.com/leimbernon/rust_genetic_algorithms/issues/95)).
- Roulette wheel selection: simplified and corrected `total_fitness` calculation to avoid incorrect probability distribution ([#93](https://github.com/leimbernon/rust_genetic_algorithms/issues/93)).

### Changed
- Simplified test folder structure.
- Downgraded minimum Rust version for GitHub Actions compatibility.

---

## [1.5.0] - 2024-08-30

### Added
- **Progress callback**: register a callback function that is invoked after each generation, receiving the current population and generation number. Enables real-time monitoring and custom logging.
- Termination cause reported in the callback.
- Unit tests for the callback mechanism.

---

## [1.4.2] - 2024-08-27

### Fixed
- Version metadata correction (no functional changes).

---

## [1.4.1] - 2024-08-27

### Fixed
- Setters returning `&mut self` for builder chaining in save-progress configuration.

---

## [1.4.0] - 2024-08-24

### Added
- **Save/load GA progress**: new configuration parameters to persist genetic algorithm state (population, generation, configuration) to disk and resume from a checkpoint. Enables long-running experiments to survive interruptions.
- New dependencies for serialization support.

### Changed
- Removed `Copy` derive from configuration structs to support non-Copy fields.

---

## [1.3.2] - 2023-11-22

### Fixed
- Bug where the number of couples was not set correctly, causing a panic when the configuration omitted `number_of_couples` ([#75](https://github.com/leimbernon/rust_genetic_algorithms/issues/75)).

---

## [1.3.1] - 2023-11-18

### Fixed
- Packages and security dependencies updated.
- Documentation improvements.

---

## [1.3.0] - 2023-11-17

### Added
- **Configuration builder pattern**: fluent API to configure GA with chained method calls (`with_selection()`, `with_crossover()`, `with_mutation()`, `with_limits()`). Replaces verbose struct initialization.
- `ConfigurationT` trait for GA configuration, enabling custom configuration implementations.
- Configuration trait integrated into the `Ga` structure.

### Changed
- Configuration is now set within the `Ga` builder chain instead of being constructed separately and passed in.
- Trait renaming: added `T` suffix for consistency (e.g., `Configuration` → `ConfigurationT`).
- Deleted CircleCI badge (all CI now runs on GitHub Actions).

---

## [1.2.0] - 2023-11-04

### Added
- **Population initialization within GA**: the GA can now initialize the population automatically from configuration, removing the need to manually create and pass a population.
- Parameter to set initial population directly if already constructed.
- Condition checker updated to validate initialization parameters.

### Changed
- If population is provided, initialization step is skipped.
- Documentation simplified and updated.

---

## [1.1.0] - 2023-10-12

### Added
- **Adaptive Genetic Algorithm (AGA)**: crossover and mutation probabilities automatically adjust based on population fitness statistics.
  - Adaptive crossover probability: adjusts based on individual fitness relative to population average and maximum fitness.
  - Adaptive mutation probability: same adaptive mechanism applied to mutation rates.
  - New AGA-specific configuration parameters (`probability_max`, `probability_min`).
- **Random population initialization**: functions to initialize a population with random DNA, with or without repeated alleles. Supports multithreading.
- Allele uniqueness validation: panic if unique alleles are required but fewer alleles than DNA length are provided ([#51](https://github.com/leimbernon/rust_genetic_algorithms/issues/51)).
- Panic with descriptive message when fitness target is not set for fixed-fitness problems ([#50](https://github.com/leimbernon/rust_genetic_algorithms/issues/50)).
- Custom `LogLevel` enum replacing direct use of `log::LevelFilter` in configuration ([#49](https://github.com/leimbernon/rust_genetic_algorithms/issues/49)).
- `Gene::set_id()` function for setting gene IDs after construction.
- Average and maximum fitness tracked on the population without extra iteration.
- Condition checkers for AGA crossover and mutation configuration.
- Scramble mutation fix for edge cases.

### Fixed
- Fitness proportionate selection: corrected probability calculation.
- Scramble mutation: off-by-one error in gene range.
- `add_individuals` function: error when adding individuals to a population ([#57](https://github.com/leimbernon/rust_genetic_algorithms/issues/57)).

### Changed
- Functions renamed: removed "multithread" from function names where single-thread and multithread variants were consolidated.

---

## [1.0.1] - 2023-09-05

### Fixed
- Info-level log messages reduced — generation-level detail moved to debug logs to avoid flooding the console.

---

## [1.0.0] - 2023-09-05

### Added
- **Logging system**: log traces at all levels (error, warn, info, debug, trace) across all GA operations — selection, crossover, mutation, survivor, and main GA loop.
- Log level configurable via `GaConfiguration` (uses `env_logger`).
- `kv_unstable` feature for structured log key-value pairs.
- `SECURITY.md` security policy.

### Changed
- **BREAKING**: Getters no longer return references for `Copy` types (`get_id`, `get_fitness`, `get_age` return values directly).
- **BREAKING**: `get_dna()` returns `&[Gene]` (slice) instead of `Vec<Gene>`.
- **BREAKING**: `get_dna_mut()` replaced by `set_dna()` and `set_gene()` for controlled mutation.
- **BREAKING**: `GeneT::get_id()` made optional (default implementation provided).
- **BREAKING**: `Gene` is now a type alias used inside `Genotype`, making the genotype generic over the gene type.
- `new_gene()` method made optional with a default implementation.
- `GeneT::new_gene()` provides a default implementation.
- Condition that didn't match requirements fixed ([#23](https://github.com/leimbernon/rust_genetic_algorithms/issues/23)).
- Duplicated lines removed from README.
- Clippy results uploaded to GitHub via CI.
- Technical debt addressed: lint fixes and test improvements.

---

## [0.9.2] - 2023-08-22

### Fixed
- Technical debt: code quality improvements and lint fixes.

---

## [0.9.1] - 2023-08-22

### Fixed
- Technical debt: Rust code quality improvements and lint compliance.

---

## [0.9.0] - 2023-08-22

### Added
- **Operator probabilities**: crossover, mutation, and selection operations now support configurable probability values, allowing fine-grained control over how often each operator is applied.
- Selection method probability configuration.
- README updated with probability configuration documentation.

### Changed
- GA configuration simplified to include probabilities inline.

---

## [0.8.4] - 2023-07-26

### Changed
- CI/CD improvements: added unit testing badge, set up `rust-unit-tests.yml` workflow.
- Documentation improved.

---

## [0.8.3] - 2023-07-26

### Fixed
- Minor documentation fixes.

---

## [0.8.2] - 2023-07-26

### Changed
- Added Rust syntax highlighting to code documentation.
- Version number updated.

---

## [0.8.1] - 2023-07-26

### Changed
- Documentation improvements and version number fix.

---

## [0.8.0] - 2023-07-25

### Added
- **Best individual by generation**: new function `get_best_individual_by_generation()` to retrieve the best-performing individual at any given generation. Useful for tracking convergence history.
- New configuration field to support per-generation tracking.

### Changed
- Renamed `get_best_fitness_by_generation` to `get_best_individual_by_generation` (returns full individual, not just fitness).

---

## [0.7.3] - 2023-07-25

### Changed
- README improvements and version number update.

---

## [0.7.2] - 2023-07-25

### Changed
- Code style fixes.
- Added `rust-clippy.yml` GitHub Actions workflow for automated linting.

---

## [0.7.1] - 2023-01-07

### Fixed
- Cleanup of unused functions.

---

## [0.7.0] - 2023-01-07

### Added
- **Full multithreading for crossover operations**: crossover now runs in parallel across parent pairs, completing the multithreading coverage for all major GA operations.

---

## [0.6.0] - 2023-01-02

### Added
- **Multithreaded mutation**: mutation operations now execute in parallel using threads.

---

## [0.5.1] - 2022-12-26

### Fixed
- Tournament selection multithreading error: race condition fixed when running tournament selection across multiple threads.

---

## [0.5.0] - 2022-12-26

### Added
- **Multithreading support**: fitness calculation, parent selection, and tournament selection now run in parallel using threads. First major performance feature.
- Documentation for multithreading usage.

---

## [0.4.0] - 2022-12-25

### Added
- **Tournament selection** operator.
- **Run-based API** (`ga.run()`): simplified entry point that handles the full GA loop (selection → crossover → mutation → survivor → repeat).
- **Configuration struct**: centralized GA configuration with all parameters in one place.
- **Fitness target termination**: GA stops when a target fitness value is reached.
- **Fitness distance calculation**: measure how far current best is from the target.
- `LICENSE` file (Apache-2.0).

### Changed
- Major refactoring of configuration management — parameters moved into a dedicated configuration module.
- Naming conventions standardized.

---

## [0.3.0] - 2022-12-24

### Added
- **Uniform crossover** operator.
- **Scramble mutation** operator.
- **Stochastic universal sampling** selection operator.

### Changed
- README updated with new operators documentation.

---

## [0.2.1] - 2022-12-18

### Changed
- README styling improvements.

---

## [0.2.0] - 2022-12-18

### Added
- **Roulette wheel selection** (fitness proportionate selection) operator.
- **Multipoint crossover** operator (configurable number of crossover points).
- **Inversion mutation** operator.
- **Age-based selection** operator.

---

## [0.1.1] - 2022-12-04

### Changed
- README improvements with additional information about the library.

---

## [0.1.0] - 2022-12-04

### Added
- Initial release of the `genetic_algorithms` library.
- Core genetic algorithm loop: selection → crossover → mutation → survivor selection → repeat.
- **Gene and Genotype traits**: generic abstractions for representing individuals with typed DNA.
- **Cycle crossover** operator.
- **Swap mutation** operator.
- **Random selection** operator.
- **Fitness-based survivor selection** operator.
- **Population** struct with support for adding/removing individuals.
- Phenotype (fitness) calculation.
- Maximization and minimization problem support.
- Unit tests for all implemented operators.

---

[3.2.0]: https://github.com/leimbernon/rust_genetic_algorithms/compare/v3.1.0...v3.2.0
[3.1.0]: https://github.com/leimbernon/rust_genetic_algorithms/compare/v3.0.0...v3.1.0
[3.0.0]: https://github.com/leimbernon/rust_genetic_algorithms/compare/2.4.0...v3.0.0
[2.4.0]: https://github.com/leimbernon/rust_genetic_algorithms/compare/2.3.0...2.4.0
[2.3.0]: https://github.com/leimbernon/rust_genetic_algorithms/compare/2.2.1...2.3.0
[2.2.1]: https://github.com/leimbernon/rust_genetic_algorithms/compare/2.2.0...2.2.1
[2.2.0]: https://github.com/leimbernon/rust_genetic_algorithms/compare/2.1.0...2.2.0
[2.1.0]: https://github.com/leimbernon/rust_genetic_algorithms/compare/2.0.0...2.1.0
[2.0.0]: https://github.com/leimbernon/rust_genetic_algorithms/compare/1.6.0...2.0.0
[1.6.0]: https://github.com/leimbernon/rust_genetic_algorithms/compare/1.5.0...1.6.0
[1.5.0]: https://github.com/leimbernon/rust_genetic_algorithms/compare/1.4.2...1.5.0
[1.4.2]: https://github.com/leimbernon/rust_genetic_algorithms/compare/1.4.1...1.4.2
[1.4.1]: https://github.com/leimbernon/rust_genetic_algorithms/compare/1.4.0...1.4.1
[1.4.0]: https://github.com/leimbernon/rust_genetic_algorithms/compare/1.3.2...1.4.0
[1.3.2]: https://github.com/leimbernon/rust_genetic_algorithms/compare/1.3.1...1.3.2
[1.3.1]: https://github.com/leimbernon/rust_genetic_algorithms/compare/1.3.0...1.3.1
[1.3.0]: https://github.com/leimbernon/rust_genetic_algorithms/compare/1.2.0...1.3.0
[1.2.0]: https://github.com/leimbernon/rust_genetic_algorithms/compare/1.1.0...1.2.0
[1.1.0]: https://github.com/leimbernon/rust_genetic_algorithms/compare/1.0.1...1.1.0
[1.0.1]: https://github.com/leimbernon/rust_genetic_algorithms/compare/1.0.0...1.0.1
[1.0.0]: https://github.com/leimbernon/rust_genetic_algorithms/compare/0.9.2...1.0.0
[0.9.2]: https://github.com/leimbernon/rust_genetic_algorithms/compare/0.9.1...0.9.2
[0.9.1]: https://github.com/leimbernon/rust_genetic_algorithms/compare/0.9.0...0.9.1
[0.9.0]: https://github.com/leimbernon/rust_genetic_algorithms/compare/0.8.4...0.9.0
[0.8.4]: https://github.com/leimbernon/rust_genetic_algorithms/compare/0.8.3...0.8.4
[0.8.3]: https://github.com/leimbernon/rust_genetic_algorithms/compare/0.8.2...0.8.3
[0.8.2]: https://github.com/leimbernon/rust_genetic_algorithms/compare/0.8.1...0.8.2
[0.8.1]: https://github.com/leimbernon/rust_genetic_algorithms/compare/0.8.0...0.8.1
[0.8.0]: https://github.com/leimbernon/rust_genetic_algorithms/compare/0.7.3...0.8.0
[0.7.3]: https://github.com/leimbernon/rust_genetic_algorithms/compare/0.7.2...0.7.3
[0.7.2]: https://github.com/leimbernon/rust_genetic_algorithms/compare/0.7.1...0.7.2
[0.7.1]: https://github.com/leimbernon/rust_genetic_algorithms/compare/0.7.0...0.7.1
[0.7.0]: https://github.com/leimbernon/rust_genetic_algorithms/compare/0.6.0...0.7.0
[0.6.0]: https://github.com/leimbernon/rust_genetic_algorithms/compare/0.5.1...0.6.0
[0.5.1]: https://github.com/leimbernon/rust_genetic_algorithms/compare/0.5.0...0.5.1
[0.5.0]: https://github.com/leimbernon/rust_genetic_algorithms/compare/0.4.0...0.5.0
[0.4.0]: https://github.com/leimbernon/rust_genetic_algorithms/compare/0.3.0...0.4.0
[0.3.0]: https://github.com/leimbernon/rust_genetic_algorithms/compare/0.2.1...0.3.0
[0.2.1]: https://github.com/leimbernon/rust_genetic_algorithms/compare/0.2.0...0.2.1
[0.2.0]: https://github.com/leimbernon/rust_genetic_algorithms/compare/0.1.1...0.2.0
[0.1.1]: https://github.com/leimbernon/rust_genetic_algorithms/compare/0.1.0...0.1.1
[0.1.0]: https://github.com/leimbernon/rust_genetic_algorithms/releases/tag/0.1.0
