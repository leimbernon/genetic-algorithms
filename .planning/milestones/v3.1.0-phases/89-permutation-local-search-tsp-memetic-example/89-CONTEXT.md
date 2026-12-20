# Phase 89: Permutation Local Search & TSP Memetic Example - Context

**Gathered:** 2026-12-14
**Status:** Ready for planning

<domain>
## Phase Boundary

Users can improve `UniqueChromosome` permutations with built-in `PermutationHillClimbing` (Swap / Insertion / TwoOpt / Mixed neighbourhoods; FirstImprovement / BestImprovement with optional sample size) and `SimulatedAnnealing` (geometric cooling, `exp(-delta/T)` acceptance, optional auto-calibrated T0, best-so-far return) inside a memetic `Ga`. The phase also delivers an optional delta-evaluation hook, a `build()` guard against non-permutation chromosomes, a TSP memetic example, a divan benchmark and a `docs/memetic.md` rewrite. Requirements PLS-01..PLS-07; GitHub #296 and #153.

Not in this phase: Or-opt, MultiUnique-aware moves, local search in other engines, SA reheating or a standalone SA engine (see REQUIREMENTS.md "Future" / "Out of Scope").

</domain>

<decisions>
## Implementation Decisions

The locked milestone decisions in `.planning/ROADMAP.md` §"v3.1.0 Milestone Notes" (in particular 1, 3, 4 and 5), the Phase 89 notes, and the Phase 87/88 CONTEXT decisions still apply. Phase 87 D-04 is a given here: the engine reverts results that are worse, so operators return their best.

### Delta-evaluation hook
- **D-01:** The hook returns the **fitness change** `new_fitness - old_fitness` of a move applied to the current DNA, in the same units and sign as the fitness function. The operators apply direction through `ctx.is_better`, so hook authors never reason about min/max. `None` means "evaluate fully". Moves are reorder-only (`Swap(i, j)`, `Insert(from, to)`, `Reverse(i, j)`), matching the neighbourhood moves. — **Reversibility:** costly — this is the published contract of the hook trait; user hooks are written against it.
- **D-02:** When constraint penalties are active (constraint fns plus a `PenaltyStrategy` other than `None`), the operators **ignore the hook** and use full evaluation through the penalised `fitness_fn` they received. The result is always correct, just slower. Document this. The operator needs to know penalties are active: add a field or helper to `LocalSearchContext`, which is `#[non_exhaustive]`, so the change is additive. Planner picks the shape.
- **D-03:** Operators that used delta evaluation **re-evaluate once at the end** with the full `fitness_fn` and store that value as the final fitness. Delta drift or a buggy hook can never leave a stale fitness, and the Phase 87 debug stale-fitness check keeps passing.
- **D-04:** Delta calls are counted in a **new field `LocalSearchStats.delta_evaluations: u64`** (`#[serde(default)]`); `evaluations` keeps meaning full fitness calls. Operators need a way to report delta calls, e.g. a counter on `LocalSearchContext` that `refine_offspring` sums in its sequential reduce. `LocalSearchStats` has not shipped yet (v3.1.0 is unreleased), so the new field breaks nothing. Update the observers that emit per-field values (Log/Tracing/Metrics) to include it.

### build() guard
- **D-05:** Add a default method `ChromosomeLocalSearch::requires_permutation(&self) -> bool { false }`. The built-in permutation operator structs return `true`, and `build()` checks it for both the enum variants **and** operators registered through `with_local_search_operator`. User operators can opt in. This narrows Phase 87 D-07 ("custom operators are not type-checked"): they are checked only when they declare the requirement. — **Reversibility:** costly — this adds a public trait method that user operators may override.
- **D-06:** Add a default method `OperatorCompat::is_permutation_encoding() -> bool { false }`. `UniqueChromosome` returns `true`. `MultiUniqueChromosome` stays `false`, because moves would cross group boundaries. User-defined permutation types can opt in. Rejections are a `GaError::ConfigurationError` that names the chromosome type and extend `local_search_check` in `src/validators/generic_validator.rs` (its match on `LocalSearch` has no wildcard arm, so the new variants force a decision there).

### Search budget and defaults
- **D-07:** `PermutationHillClimbing.max_iterations` counts **moves evaluated** (each neighbour tried, full or delta). The search also stops at a true local optimum (a full pass with no improvement) and after `max_no_improve` moves, and polls `ctx.expired()` inside the loop.
- **D-08:** `PermutationHillClimbingConfig::default()` = **`TwoOpt` + `FirstImprovement`**, with a randomised scan order from `ctx.rng`. `Mixed` = a Swap → Insertion → TwoOpt cascade that restarts from Swap on improvement (hill climbing) and a random move type per step (SA), as the roadmap fixes.
- **D-09:** SA `cooling_rate: Option<f64>`. `None` derives `alpha = (Tf/T0)^(1/max_iterations)`, so the schedule always finishes within the budget. `Some(rate)` overrides it. The config stays `Copy`.
- **D-10:** Auto-calibrated T0 targets an acceptance ratio χ₀ exposed as a config field, starting at **0.4**. The final default is picked from the GA-vs-memetic benchmark during the phase; record the chosen value and why in the SUMMARY.

### TSP example and benchmark
- **D-11:** **One example, `examples/tsp_local_search.rs`** (`[[example]]` with `required-features = ["logging"]`), on `UniqueChromosome`. It runs a plain GA and the memetic variants side by side, and covers the #153 criteria: Order (OX) crossover with a comment on why, Inversion mutation, a progress callback, the documented optimum and the final route. When closing #153, comment on it to explain the name (`tsp_local_search`, not `tsp`) and the chromosome type (`UniqueChromosome`, not `Range<i32>`).
- **D-12:** The instance is **cities on a circle**: the optimum is exactly known (the polygon perimeter), so the example and the test report the gap to optimum without external data.
- **D-13:** The example and the divan bench compare **plain GA / memetic + PermutationHillClimbing / memetic + SimulatedAnnealing with an O(1) 2-opt delta hook**. The TSP delta hook lives in the example and bench; there is no TSP-specific code in the library.
- **D-14:** The PLS-06 test asserts that the memetic GA beats the plain GA **at equal generations** (10-attempt retry loop). The example also prints the evaluations each side used (`evaluations` + `delta_evaluations` from `LocalSearchStats`), so the cost is shown honestly. There is no equal-evaluation assertion.

### Claude's Discretion
- Name and exact shape of the hook trait (e.g. `MoveDelta<T>` vs a closure type), and how structs carry it (`with_delta(Arc<...>)`).
- Exact config field names and defaults other than those above (`max_iterations`, `max_no_improve`, `sample_size`, `final_temperature` ratio, number of T0 calibration samples).
- Instance size (n) for the example, the test and the bench. A convex circle instance is easy for 2-opt, so the bench may add a seeded random instance to make timings meaningful.
- Test file layout, following Phase 87: operator tests in `tests/operations/test_local_search.rs`, engine-level TSP test in `tests/engines/`, all wired into their harness.
- Bench file name (`benches/local_search.rs` per roadmap gate `cargo bench --bench local_search --no-run`).

</decisions>

<canonical_refs>
## Canonical References

**Downstream agents MUST read these before planning or implementing.**

### Milestone planning
- `.planning/ROADMAP.md` §"v3.1.0 Milestone Notes" and §"Phase 89" — locked decisions, success criteria, notes, phase gate (`cargo bench --bench local_search --no-run`)
- `.planning/REQUIREMENTS.md` §"PLS" — PLS-01..PLS-07
- GitHub issue #296 — operator API proposal and acceptance criteria
- GitHub issue #153 — TSP example criteria (closed by D-11)

### Prior phase context
- `.planning/phases/87-pluggable-local-search-foundation/87-CONTEXT.md` — penalised fitness (D-01), revert-worse contract (D-04), debug stale-fitness check (D-05), build()-time checks (D-07)
- `.planning/phases/88-local-search-statistics-observer/88-CONTEXT.md` — `LocalSearchStats` fields, counting wrapper, hook firing

### Research
- `.planning/research/FEATURES.md` — T19-T24, D1, D4-D8, A6/A9 (permutation LS, delta hook, SA calibration, Mixed semantics)
- `.planning/research/ARCHITECTURE.md` §"#296 — permutation LS operators" — reorder-only in-place moves, enum variants with Copy configs, guard placement
- `.planning/research/PITFALLS.md` — SA sign errors, invalid permutations, tiny-n handling

### Docs to rewrite
- `docs/memetic.md` — full rewrite covering the permutation operators, delta hook and stats

</canonical_refs>

<code_context>
## Existing Code Insights

### Reusable Assets
- `src/operations/local_search.rs` — parent file of the `local_search/` submodules (`adapter`, `context`); add `neighbourhood`, `permutation_hill_climbing`, `simulated_annealing` beside them. Never add `local_search/mod.rs` (E0761).
- `src/operations/local_search/adapter.rs` — `impl ChromosomeLocalSearch<U> for LocalSearch` currently always forwards to HillClimbing and `LocalSearchConfiguration::built_in_operator` returns `&self.hill_climbing`; both must dispatch on the new variants.
- `src/operations/local_search/context.rs` — `LocalSearchContext` (`is_better`, `expired`); gets the penalty flag (D-02) and delta counter (D-04).
- `src/engines/ga/memetic.rs::refine_offspring` — per-candidate tuple and sequential reduce where `delta_evaluations` is summed.
- `src/validators/generic_validator.rs::local_search_check` — extend for D-05/D-06.
- `src/traits/operator_compat.rs` — add `is_permutation_encoding`; `src/types/chromosomes/unique.rs:74` overrides it.
- `examples/memetic_nqueens.rs`, `examples/job_scheduling.rs` — UniqueChromosome / memetic example conventions.

### Established Patterns
- Rayon call sites use the combined `wasm32` + `parallel` gate; `Instant` use must be wasm-gated.
- Enum + Copy config variants; `#[serde(default)]` for new stats fields; per-call RNG only from `ctx.rng`.

### Integration Points
- `Ga::build()` → `local_search_check::<U>(config, has_custom_operator, has_fitness_fn)` — needs access to the custom operator to call `requires_permutation()`.
- Observers (`src/observe/observer/{log,tracing_observer,metrics_observer}.rs`) — emit `delta_evaluations`.
- `Cargo.toml` — new `[[bench]] local_search` (harness = false, divan) and `[[example]] tsp_local_search`.

### Possible Phase 88 defects found while scouting (unverified, fix during Phase 88 verification or early in this phase)
- `src/engines/ga/memetic.rs:250` — `improved` is incremented for every non-reverted candidate, including ones whose fitness did not change.
- `src/engines/ga/memetic.rs:153` — `Instant::now()` in `refine_offspring` is not wasm-gated (would panic at run time on wasm32).

</code_context>

<specifics>
## Specific Ideas

- Circle TSP lets the example print "gap to optimum: x%".
- The O(1) 2-opt delta for symmetric TSP is `d(a,c) + d(b,d) - d(a,b) - d(c,d)`; it is the showcase for the hook.
- Property tests: random permutations × every neighbourhood × both directions keep the same alphabet; hill climbing never worsens; SA result is never worse than its input; n < 2 / n < 3 handled as no-ops.

</specifics>

<deferred>
## Deferred Ideas

None new. The discussion stayed within phase scope. Or-opt, MultiUnique-aware moves and SA reheating remain in REQUIREMENTS.md Future / Out of Scope.

</deferred>

---

*Phase: 89-Permutation Local Search & TSP Memetic Example*
*Context gathered: 2026-12-14*
