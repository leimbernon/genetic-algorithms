# Phase 87: Pluggable Local Search Foundation - Context

**Gathered:** 2026-12-11
**Status:** Ready for planning

<domain>
## Phase Boundary

Users can plug their own object-safe local-search operator into `Ga` (`ChromosomeLocalSearch<U>` + `Ga::with_local_search_operator`), with a deterministic per-call RNG, correct fitness and min/max semantics, strict error handling, and working Lamarckian/Baldwinian modes. Existing `LocalSearch` enum users keep working through concrete adapters. Requirements LS-01..LS-10, GitHub #294.

Not in this phase: local-search statistics and the `on_local_search` hook (Phase 88); built-in permutation operators, delta evaluation and the TSP example (Phase 89).

</domain>

<decisions>
## Implementation Decisions

The locked decisions in `.planning/ROADMAP.md` §"v3.1.0 Milestone Notes" (1, 2, 3, 5) and the Phase 87 notes still apply. The decisions below add to them; D-01 refines locked decision 1.

### Fitness under constraints
- **D-01:** The fitness function handed to the operator returns **penalised** fitness: the engine wraps the raw, uncached fitness function and adds the constraint penalty on every call. This replaces the wording of locked decision 1 ("operator receives the uncached raw fitness function; engine re-applies penalties to the result"), which would compare raw candidates with an already penalised baseline. The result the operator stores is already penalised, so the engine must not penalise it a second time. Without constraint functions, the operator gets the plain uncached function. — **Reversibility:** costly — it is the published semantics of the `fitness_fn` argument; custom operators will be written against it.
- **D-02:** Fix the penalty sign for `ProblemSolving::Maximization`. Penalties are always added today, so violations raise the score of a maximised problem. Use one shared, direction-aware penalty helper for the initial population, the offspring blocks and the local-search wrapper. CHANGELOG "fixed" entry. — **Reversibility:** costly — results change for existing users who combine Maximization with a penalty strategy.
- **D-03:** Local search follows the penalty strategy only. `ConstraintHandling::FeasibilityRules` does not influence local search in this phase; state this in the docs. Fixing the rules themselves is deferred.

### Custom operator contract
- **D-04:** If an operator returns `Ok` with a fitness worse than before the call, the engine **reverts** the individual to its snapshot (DNA and fitness). Local search never worsens an offspring. "Worse" follows `ProblemSolving`, measured on penalised fitness and before any Baldwinian restore. Operators may accept worse moves internally but should return their best. — **Reversibility:** costly — part of the documented trait contract; Phase 88 stats and Phase 89 operators build on it.
- **D-05:** Stale fitness is caught by a **debug-only check**: in debug builds the engine re-evaluates each result once with the same fitness function the operator received and fails a `debug_assert!` on mismatch. Release builds do not re-evaluate. Document that a non-deterministic fitness function will trip it. The check runs before a Baldwinian restore, because afterwards DNA and fitness differ on purpose.

### HillClimbing type support
- **D-06:** On the engine path, `HillClimbing` supports `Range<f64>` **and `Range<f32>`** chromosomes, using a safe downcast instead of the current `unsafe` pointer cast. Compute and clamp in f64, then narrow (Phase 85 convention). `MultiRange` is not included. The legacy `LocalSearchOperator` impl stays byte-for-byte for direct callers (roadmap note).
- **D-07:** Misconfiguration is rejected at **`build()`** with a `ConfigurationError`: `HillClimbing` on an unsupported chromosome type (name the type in the message), and local search configured without a fitness function (batch-evaluator mode). Custom operators are not type-checked. Keep a run-time error as the fallback instead of the `.expect()`. Phase 89 adds a similar guard for permutation operators, so the check should be easy to extend. — **Reversibility:** costly — configurations that used to build and silently do nothing will now fail.

### Custom operator example
- **D-08:** The runnable example solves **N-Queens** on a `UniqueChromosome` (permutation of columns) with a hand-written min-conflicts swap operator. Known optimum: 0 conflicts. It must not overlap with Phase 89's TSP example.
- **D-09:** The example runs a **plain GA and a memetic GA** with the same seed and generation count and prints both best results side by side.

### Determinism scope
- **D-10:** LS-03 is scoped to the **local-search step**: for the same seed, generation and input population it gives identical results at 1 and 4 threads, and seeded whole runs are identical on 1 thread. Whole `Ga` runs on several threads stay non-deterministic, because crossover and mutation call the global-counter `make_rng()` inside `par_iter` (`src/engines/ga/generation.rs:124`). Do not change those call sites in this phase; document the limit. Decided 2026-12-11 after research; LS-03 and success criterion 2 were reworded to match.

### Claude's Discretion
- Test layout: follow #294 — operator and contract tests in `tests/operations/test_local_search.rs` (declared in `tests/test_operations.rs`), existing engine tests stay in `tests/engines/local_search.rs`, seeded determinism tests in their own test binary.
- `Probabilistic` strategy keeps `make_rng()` so seeded golden tests do not shift (roadmap recommendation).
- How non-finite results are treated under D-04 (recommended: treat them as worse and revert).
- Comparison tolerance for the D-05 check, and the example's board size, file name and population settings.

</decisions>

<canonical_refs>
## Canonical References

**Downstream agents MUST read these before planning or implementing.**

### Milestone planning
- `.planning/ROADMAP.md` §"v3.1.0 Milestone Notes" and §"Phase 87" — locked decisions, success criteria, notes, phase gate
- `.planning/REQUIREMENTS.md` — LS-01..LS-10
- GitHub issue #294 — original API proposal and acceptance criteria

### Research
- `.planning/research/ARCHITECTURE.md` §"#294 — pluggable local search" — trait, context, adapters, RNG stream, deadline, per-candidate flow. Its "silent-skip on the legacy path" advice is superseded by locked decision 3
- `.planning/research/PITFALLS.md` — Pitfalls 1, 2, 5, 6, 7, 8, 10, 11, 20, 23, 25, 26, 27
- `.planning/research/SUMMARY.md` — milestone-level summary

### Docs to correct
- `docs/memetic.md` — documents a `search()` method, `max_steps` and `bounds` that do not exist; also says local search is sequential. Phase 89 rewrites it; Phase 87 must at least not leave the new API contradicted
- `src/engines/ga/mod.rs:61` — wrong type for the `local_search` field
- `src/constraints.rs` — module and `PenaltyStrategy` docs say the penalty is "added" for every problem direction (affected by D-02)

</canonical_refs>

<code_context>
## Existing Code Insights

### Reusable Assets
- `src/operations/local_search.rs` — `LocalSearch`, `HillClimbingConfig`, `LocalSearchApplicationStrategy`, `LocalSearchMode`, factories
- `src/rng.rs` — `make_rng()` uses a global counter, so it depends on call order; `make_rng_stream` goes here
- `src/validators/generic_validator.rs` — `operator_compat_check::<U>` is already called from `build()`; natural neighbour for the D-07 check
- `examples/job_scheduling.rs` — existing `UniqueChromosome` example to copy conventions from
- `examples/memetic_rastrigin.rs` — existing memetic example; its seeded results may change (LS-09)

### Established Patterns
- `src/engines/ga/` already has extracted step modules (`adaptive.rs`, `aos.rs`, `batch.rs`, `cache.rs`); `memetic.rs` follows them
- Rayon call sites use the combined `wasm32` + `parallel` gate (CLAUDE.md)

### Integration Points
- Duplicated memetic block: `src/engines/ga/mod.rs:1635-1739` and `:2874-2978`
- Duplicated offspring penalty block: `src/engines/ga/mod.rs:1595-1633` and `:2834-2872`; population version in `apply_penalty_to_chromosomes` (`:2332`). All three need D-02
- `build()` replaces `self.fitness_fn` with the cached wrapper at `src/engines/ga/mod.rs:871-879`, so the uncached function must be kept before that point
- The `Dynamic` and `Adaptive` strategies depend on the current `age` and `penalty_coefficient`; the local-search wrapper must use the same values as the offspring block in that generation
- `with_local_search` at `src/engines/ga/mod.rs:1234` — pattern for the new builder method

</code_context>

<specifics>
## Specific Ideas

- N-Queens with a min-conflicts swap operator, comparing plain GA and memetic GA side by side.
- Tests worth having for the new decisions: an infeasible individual stays worse than a comparable feasible one after local search, in both problem directions; an operator that deliberately returns a worse individual is reverted; `HillClimbing` on `Binary` fails at `build()`.

</specifics>

<deferred>
## Deferred Ideas

- Apply `FeasibilityRules` to offspring every generation. Today `process_constraints_population` runs only for the initial population, so the rules barely affect a run. Tracked in GitHub #297, together with the Adaptive penalty never adapting (same cause).
- `HillClimbing` on `MultiRange` chromosomes.

</deferred>

---

*Phase: 87-Pluggable Local Search Foundation*
*Context gathered: 2026-12-11*
