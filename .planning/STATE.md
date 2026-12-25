---
gsd_state_version: "1.0"
milestone: v3.2.0
milestone_name: Run Control, Reproducibility & Constraint Fixes
current_phase: 99
current_phase_name: Multi-Objective Fitness as Closures
status: planning
stopped_at: Phase 98 complete, ready to plan Phase 99
last_updated: "2026-12-25T16:14:50.217Z"
last_activity: 2026-12-25
last_activity_desc: Phase 98 complete, transitioned to Phase 99
state_head: b9f8d99f53fd768026b635844225dba3c9c0511a
progress:
  total_phases: 16
  completed_phases: 10
  total_plans: 33
  completed_plans: 33
  percent: 63
---

# Project State

## Project Reference

See: .planning/PROJECT.md (updated 2026-12-25)

**Core value:** Users can solve complex optimization problems with composable, performant genetic algorithms — without fighting the library
**Current focus:** Phase 99 — Multi-Objective Fitness as Closures

## Current Position

Phase: 99 — Multi-Objective Fitness as Closures
Plan: Not started
Status: Ready to plan
Last activity: 2026-12-25 — Phase 98 complete, transitioned to Phase 99

Progress: [██████░░░░] 63%

## Accumulated Context

### Decisions (v3.2.0 — locked at roadmap creation)

- v3.2.0: Additive-only minor release — `run()` signatures unchanged; run outcome via `generations_evolved()` / `termination_cause()` accessors; reuse existing `TerminationCause` variants, add none (RUN-06)
- v3.2.0: Per-run RNG is owned by the engine, shared by `Ga` / `IslandGa` / `Nsga2Ga`, built on `rng::make_rng_stream(seed, generation, index)`; `rng::set_seed` / `make_rng` stay as a compatibility shim; unseeded behaviour unchanged (RNG-01, RNG-03, RNG-04, RNG-06)
- v3.2.0: `Nsga2Ga` / island NSGA-II wall-clock limit is a new `Option` config field + builder, default `None`; checked once per generation, gated off on wasm32 (RUN-01..03)
- v3.2.0: Scope fence — #301 (run control for NSGA-III / MOEA/D / SPEA2 / SMS-EMOA / IBEA) and per-run RNG for DE, Scatter, Cellular, ALPS, CMA-ES, PSO, EDA and the other MO engines stay out
- v3.2.0: Phase order 90 (MSRV) → 91 (constraints) ∥ 92 (run control) → 93 (Ga RNG, after 91) → 94 (Island/NSGA-II RNG, after 92 and 93). 91 and 92 share no files; 93 and 92 share no files; 91 and 93 share the Ga run loops; 92 and 94 share the island / NSGA-II run loops
- v3.2.0: RNG-05 (cross-run isolation) and RNG-06 (shim + documented numeric change) are owned by Phase 93; Phase 94 re-checks isolation on the other engines and extends the CHANGELOG/MIGRATION entry
- v3.2.0: #300 spans Phases 92-94 — close the GitHub issue only after Phase 94 is verified

### Decisions (v3.1.0)

- v3.1.0: Zero new dependencies; stayed on rand 0.9, metrics 0.24, MSRV 1.81 (MSRV rises to 1.95 in v3.2.0). Additive-only minor release
- v3.1.0: Local search sees **penalised** fitness — engine re-applies constraint penalties to the operator's result; operator receives the uncached raw fitness fn (LS-07)
- v3.1.0: Legacy `HillClimbing` is **fixed** to honour `ProblemSolving::Maximization` and `LocalSearchConfiguration.hill_climbing` (LS-09)
- v3.1.0: **Strict error propagation on ALL local-search paths**: first error by index stops the run with `GaError`, individual restored first (LS-08)
- v3.1.0: **Delta-evaluation hook ships in v3.1.0** — optional, falls back to full evaluation on `None`, structs not enum variants (PLS-04)
- v3.1.0: `LocalSearchContext` carries `problem_solving`, is `#[non_exhaustive]` with `new(..)`, has `is_better`/`expired` helpers (LS-02)
- v3.1.0: `best_delta` positive = improvement for Min and Max; initialised `0.0`; always finite; measured before Baldwinian restore (LSS-02)
- v3.1.0: Configured-but-skipped generations report `Some(zeroed)` `LocalSearchStats`; `None` only when LS is off (LSS-01)
- v3.1.0: GP f32 via additive `MathNode32`; `GpNode` trait unchanged; fitness stays f64 (GPF-01)
- v3.1.0: Local-search operator `Arc<dyn ChromosomeLocalSearch<U>>` lives on the `Ga` struct, never in `GaConfiguration`; adapters for the legacy enum are concrete, never a blanket impl
- v3.1.0: Per-call RNG is a pure keyed derivation `rng::make_rng_stream(seed, generation, index)` that never touches the global `COUNTER`
- v3.1.0: f32 engine internals (CMA-ES/PSO/EDA/DE state) stay f64; clamp in f64 then narrow to f32; f32 impls are added beside f64 code so golden-test RNG order is untouched
- v3.1.0: Extract-then-extend — the duplicated memetic block moved verbatim into `src/engines/ga/memetic.rs` as a behaviour-preserving step before any new behaviour
- v3.1.0 Phase 85: f64 `to_bits` fingerprints (`tests/test_f64_fingerprint.rs`) are enforced only on macos-aarch64; goldens guard other platforms. Phase 93 must re-pin them deliberately
- v3.1.0 Phase 87: `local_search_step` and `refine_offspring` require `U::Gene: Debug` (hash_dna for the untouched-individual exemption)
- v3.1.0 Phase 87: `FixedFitness` penalties stay additive; only Maximization subtracts; local search wraps the raw function with `constraints::penalize` only when constraint fns and a strategy exist
- v3.1.0 Phase 89: `penalties_active` true only when constraint fns AND a non-None `PenaltyStrategy` are configured; SA default `target_acceptance` is 0.3; `MoveDelta` hook counts only `Some` answers

### Decisions (v3.0.0 and earlier)

- v3.0.0: `GaError::InternalError(String)` is the canonical variant for violated internal invariants (poisoned mutexes); mutex callers use `map_err` propagation, never `unwrap`/`expect`
- v3.0.0: Architecture audit went first — `ChromosomeT` splits into minimal core and `LinearChromosome: ChromosomeT`; `TreeChromosome: ChromosomeT` is a parallel branch
- v3.0.0: `GpGa<U: TreeChromosome>` is a separate engine from `Ga<U: LinearChromosome>`; `Box<N>` recursive enum for tree nodes
- v3.0.0: `DeGene` hard-renamed to `RealGene` (`src/traits/real_gene.rs`); `CmaEngine` uses Jacobi eigendecomposition, WASM-compatible
- v3.0.0: Mutation and all `*Params` structs derive `Copy`; `offspring_buf` allocated once before the generation loop and reused; uncrossed pairs produce no offspring
- v3.0.0: `extract_elite` returns `Vec<usize>` indices; module deduplication via `pub use` re-export; parallel NDS threshold n >= 100
- v3.0.0: `BatchFitnessEvaluator<U>` in `src/fitness/batch.rs`; batch+cache partition releases the Mutex before `evaluate_batch`
- v2.4.0: Observer wiring uses `Option<Arc<dyn GaObserver<U>>>` — zero overhead when None; import path `use crate::observer::GaObserver`
- v2.3.0: `#[path]` re-exports in lib.rs are the canonical non-breaking restructure pattern; `mod.rs` directory form required when restructured modules have nested submodules; new engines land in `src/engines/<name>/`

### Roadmap Evolution

- 2026-05-19: Roadmap created — Phases 47-53 defined for v3.0.0
- 2026-06-01: Phase 56 (CMA-ES) complete; phases 57-65 added; `DeGene` renamed to `RealGene`
- 2026-12-10: v3.1.0 roadmap created — Phases 85-89; 31/31 requirements mapped
- 2026-12-15: v3.1.0 shipped
- 2026-12-20: v3.2.0 roadmap created — Phases 90-94 (MSRV, constraints, run control, Ga RNG, Island/NSGA-II RNG); 20/20 requirements mapped (REQUIREMENTS.md total corrected from 19 to 20)
- 2026-12-24: Phases 95-98 added to v3.2.0 for the issues opened after the pre-release audit: 95 (#303, #304), 96 (#305), 97 (#307), 98 (#306); 34/34 requirements mapped. PR #302 waits for them
- 2026-12-24: Phases 95-98 replaced by 95-104 for issues #308-#312, in the order the user set: 95 (#308), 96 (#304), 97 (#305), 98 (#306), 99 (#309), 100 (#310), 101 (#311), 102 (#307), 103 (#312), 104 (#303 and docs audit); 48/48 requirements mapped. The context of the former Phase 95 is split between 96 (with D-01, `test_suite_s` report-only) and 104. PR #302 waits for all of them
- Phase 96.1 inserted after Phase 96: Fix the Flaky Baldwinian Penalty Test (#313); fixed in 3c66655; 49/49 requirements mapped (URGENT)

### Pending Todos

None yet.

### Blockers/Concerns

- No blockers. Risks to honour during planning:
  - Phase 90: lint fixes for the new toolchain can touch many `src/` files — merge before other phases branch
  - Phase 91: `process_constraints_population` is called only with generation 0 today; parents already hold adjusted fitness, so per-generation processing must not double-apply penalties. `apply_feasibility_rules` computes `worst_feasible` direction-blind; Adaptive window picks "best" with a max-fitness fold regardless of `ProblemSolving`
  - Phase 92: no `on_run_end` call site found in `src/engines/island/` or `src/engines/nsga2/` — confirm run-end notification before wiring RUN-07
  - [Phase 93] Done and UAT-verified 2026-12-24. Open info item: CHANGELOG had to mention that legacy `rng::set_seed` values >= 2^63 now seed instead of falling back to entropy — checked in the milestone docs audit
  - [Audit 2026-12-24] Full pre-PR audit of code, docs and tests done; its fixes are in CHANGELOG `[3.2.0]`. Fixed in Phase 98 (#306): `MultiUniqueChromosome` works in no engine; `CmaObserver` / `PsoObserver` / `EdaObserver` are never called; roulette selection gives no couples when the total fitness is not positive; `SmsEmoaGa` works with 2 objectives only; `learning_rate` and `c` of `AosStrategy` have no effect; `MultiCaseFitness` and `GroupAware` are used by no engine; the last two traits are deprecated
  - [Phase 93] Two pre-existing flaky tests under `--all-features` (see 93 deferred-items.md)
  - [Phase 96] Flaky test `adaptive_prices_the_refined_objective_on_the_own_violation` (1-2 % of runs, older than Phase 96) fails the unit test job of PR #302 now and then; the test was at fault, not the engine; fixed and merged in Phase 96.1 (#313)
- `.planning/config.json` is absent: `phase_id_convention` defaults to `sequential`; granularity assumed standard (5 phases)

## Deferred Items

Items acknowledged and deferred at milestone close on 2026-06-24:

| Category | Item | Status |
|----------|------|--------|
| verification | Phase 67 VERIFICATION.md: human_needed | deferred |

Carried out of v3.1.0 into v3.2.0 scope: FeasibilityRules / Adaptive penalty only run on generation 0 (#297 → Phase 91).

## Session Continuity

Last session: 2026-12-25T14:44:15.009Z
Stopped at: Phase 98 complete, ready to plan Phase 99
Resume file: None

Next: `/gsd-verify-work 98`, then `/gsd-discuss-phase 99`

## Performance Metrics

| Plan | Duration | Tasks | Files |
|------|----------|-------|-------|
| Phase 90 P01 | 25min | 2 tasks | 2 files |
| Phase 90 P02 | 40min | 2 tasks | 9 files |
| Phase 90 P03 | 10min | 2 tasks | 7 files |
| Phase 91 P01 | 18min | 3 tasks | 5 files |
| Phase 91 P02 | 12min | 3 tasks | 5 files |
| Phase 91 P03 | 25min | 2 tasks | 6 files |
| Phase 92 P01 | 7min | 3 tasks | 9 files |
| Phase 92 P02 | 8min | 3 tasks | 11 files |
| Phase 92 P03 | 17min | 3 tasks | 11 files |
| Phase 93 P01 | 40 min | 2 tasks | 8 files |
| Phase 93 P02 | 55 min | 2 tasks | 4 files |
| Phase 93 P03 | 50 min | 3 tasks | 8 files |
| Phase 93 P04 | 35 min | 2 tasks | 2 files |
| Phase 93 P05 | 25min | 2 tasks | 12 files |
| Phase 93 P06 | 25 min | 2 tasks | 7 files |
| Phase 94 P02 | 2min | 2 tasks | 3 files |
| Phase 94 P01 | 4 min | 2 tasks | 5 files |
| Phase 94 P03 | 7 min | 3 tasks | 11 files |
| Phase 94 P04 | 16min | 3 tasks | 9 files |
| Phase 95 P01 | 12 min | 3 tasks | 12 files |
| Phase 95 P02 | 20 min | 3 tasks | 12 files |
| Phase 96 P01 | 6 min | 2 tasks | 5 files |
| Phase 96 P02 | 13 min | 2 tasks | 6 files |
| Phase 97 P01 | 5 min | 3 tasks | 4 files |
| Phase 97 P02 | 10 min | 2 tasks | 4 files |
| Phase 98 P03 | 55 min | 3 tasks | 9 files |
| Phase 98 P01 | 35 min | 3 tasks | 9 files |
| Phase 98 P04 | 25 min | 2 tasks | 5 files |
| Phase 98 P05 | 20 min | 2 tasks | 9 files |
| Phase 98 P06 | 15min | 2 tasks | 3 files |
| Phase 98 P02 | 25min | 2 tasks | 9 files |
| Phase 98 P08 | 20min | 2 tasks | 5 files |
| Phase 98 P07 | 75 min | 3 tasks | 6 files |

## Decisions

- [Phase 90]: Stay on edition 2021; MSRV CI job pinned via dtolnay/rust-toolchain@1.95 with toolchain guard and resolver fallback
- [Phase 90]: serde_stacker moved to dev-dependencies; serde feature no longer pulls it in (D-08)
- [Phase 90]: manual_is_multiple_of fixed in 4 src spots, enabled by rust-version 1.95
- [Phase 91]: Loaded or reused populations with constraint functions are re-evaluated and priced once at generation 1; infeasible rule fitness is capped one ulp beyond the worst feasible; constrained niching keeps un-shared fitness aside
- [Phase 91]: [91-02] Adaptive coefficient: 1.1 step, floor 0.001, ceiling 1e12, unanimous window; re-pricing by (new - old) * violation, no fitness call; lexicase parents priced again after selection for every penalty strategy
- [Phase 91]: 91-03: guide, CHANGELOG and MIGRATION describe what a user sees, with no internal helper names; docs/ARCHITECTURE.md history line keeps 11 and notes the two later submodules
- [Phase 92]: IslandGa checks callback, fitness target, time limit, then migration per generation (Ga's order); Break at a coinciding stop reports CallbackRequested and no final callback call is made
- [Phase 92]: on_island_run_terminated(cause, generations_evolved) is the IslandGaObserver run-end hook; run_control.rs (RunClock, CallbackCadence) is crate-private and shared with the NSGA-II engines
- [Phase 92]: RunOutcome<F> returned by the NSGA-II run_with_callback; generic over the two distinct ParetoFront types, private fields plus accessors (92-02)
- [Phase 92]: NSGA-II run order per generation: callback, time limit, then migration; no final callback call on other stops; hook on_nsga2_run_terminated (92-02)
- [Phase 93]: Stream context is crate-private; a fork taken on the legacy path is transparent, so IslandGa/GpGa and direct callers keep 3.1 draws and Phase 92 pins stay put
- [Phase 93]: Stage values 1-5 (Init, InitBatch, InitScore, Selection, Offspring) are an output contract pinned from the 93-05 re-pin on
- [Phase 93]: 93-02: Regrowth is its own RNG stage (12), separate from Extension, because on_extension_triggered sits between the extension operator and the regrowth loop; survivor step stays outside every stage
- [Phase 93]: Survivor sorts are stable (par_sort_by / sort_by) so the parallel and sequential builds order ties alike; cross_build_pin holds the OneMax fingerprints (D-07)
- [Phase 93]: AOS picks each couple's operators in a sequential pre-pass in couple order under its own fork; rewards are returned per couple and recorded in couple order (D-08)
- [Phase 93]: EdgeRecombination sorts unvisited neighbours so ties go to the smallest gene id (D-10)
- [Phase 93]: 93-04: isolation tests passed on first run, no src change; make_rng_stream pinned at 0820f71 values; unseeded ga_run bench within 1.4 % of 0820f71
- [Phase 93]: 93-05: PIN_ISLAND_GA did not move under the stable survivor sorts, so only the Ga f64 fingerprint (engine_ga), rastrigin golden and 8 local search fingerprints were re-pinned
- [Phase 93]: 93-06: docs state the thread-count guarantee for Ga only; other engines keep the same-seed-and-thread-count caveat until Phase 94
- [Phase 93]: 93-06: test_operations has two flaky tests (local_search contract_runs_under_every_strategy, lexicase diversity) at 0820f71 too; deferred, see deferred-items.md
- [Phase 94]: 94-02: the lexicase diversity test is its own test binary on a one-thread pool; the local search contract test uses with_rng_seed(42); seeds, assertions and thresholds unchanged
- [Phase 94]: 94-01: IslandGa roots its streams in the rng_seed of island 0 only; migration has its own stage keyed by generation and source island
- [Phase 94]: 94-01: PIN_ISLAND_GA did not move, it is the fingerprint of the all-ones OneMax optimum; 94-04 has no new IslandGa value to pin
- [Phase 94]: Nsga2Ga and IslandNsga2Ga reuse Stage::Init and Stage::Offspring; EngineTag values 0x8000_0000_0000_4e32 and 0x8000_0000_0049_4e32
- [Phase 94]: IslandNsga2Ga applies the seed before it builds its islands
- [Phase 94]: PIN_NSGA2 and PIN_ISLAND_GA do not move (saturated optima); only PIN_ISLAND_NSGA2 has a new value, 0xd3f7ec18a0f85725, for 94-04
- [Phase 94]: Only PIN_ISLAND_NSGA2 was re-pinned; PIN_ISLAND_GA and PIN_NSGA2 keep their values because their pin problems end at the optimum and do not detect changed draws
- [Phase 94]: Two flaky unseeded local search tests found by the phase gate are seeded with with_rng_seed(42); a minimization run that reaches 0 stops early
- [Phase 95]: 95-01: LinearChromosome::check_operators (default Ok) is the engine hook; UniqueChromosome and MultiUniqueChromosome override it via operator_compat_check, no OperatorCompat bound on the engines (D-03)
- [Phase 95]: 95-01: IslandGa checks every ga_configs entry after the migration_count loop and appends the config index; the NSGA-II engines return the check last in validate() (D-05, D-06, D-07)
- [Phase 95]: 95-02: MIGRATION section titled after the three engines, since a section titled 'UniqueChromosome accepts other operators' already exists
- [Phase 96]: log_disabled! macro (three arms, if false) replaces the four disabled log macros; arguments are used, never evaluated
- [Phase 96]: test_suite_s is report-only in build-perf-gate; other metrics and 2% tolerance unchanged
- [Phase 96]: 96-02: CHANGELOG records Phase 96; MIGRATION.md untouched since nothing changes for upgrading users
- [Phase 97]: 97-01: migration pins use a binary fixture (4 islands, FullyConnected), captured before the D-08 refactor; PIN_ISLAND_NSGA2_NOISY added so the refactor is guarded by a pin that reaches island/nsga2.rs
- [Phase 97]: 97-01: zdt1 golden compares the count line and 10 sampled front points to 4 decimals (10 of 100 points); limit stated in the file comment
- [Phase 97]: WR-01 is closed by documentation: rayon gives the engine no way to set the context of a job it did not create; the workaround is a separate rayon pool for the other make_rng() work
- [Phase 98]: CmaEngine, PsoEngine, EdaEngine and EdaRealEngine take their specific observer in a second slot (with_cma_observer, with_pso_observer, with_eda_observer); AllObserver unchanged (98-03, D-18)
- [Phase 98]: CMA condition number is (d_max/d_min)^2 from the last decomposition; eigendecomposition hook not called on wasm32 (98-03, D-19)
- [Phase 98]: PSO hook order per generation: personal bests in the sweep, velocity once, global best before on_new_best (98-03)
- [Phase 98]: 98-01: template builder on Ga is named with_chromosome_template (user selection); missing template reported by MultiGroupPmx with a text naming the builder
- [Phase 98]: 98-04: roulette and SUS keep the fitness as weight when none is negative and the total is positive and finite; otherwise the distance to the worst individual (D-14, D-15)
- [Phase 98]: 98-05: hypervolume is exact for 2+ objectives with no limit; cost O(n^(d-1) log n) documented, not capped (D-16)
- [Phase 98]: Rejuvenate clones the parent only when it has groups; other types keep U::new() plus the DNA so their results do not change
- [Phase 98]: Mutation::Insertion removed from MultiUniqueChromosome valid_mutations; only Ga runs the type, with a template
- [Phase 98]: 98-07: cargo semver-checks not installed; public API diff against v3.1.0 (only additions) is the binding check
- [Phase 98]: 98-07: MultiCaseFitness and GroupAware deprecated since 3.2.0, lint allowed on the two re-exports only
