---
gsd_state_version: "1.0"
milestone: v3.1.0
milestone_name: f32 Support & Pluggable Local Search
current_phase: 85
current_phase_name: f32 for Real-Valued Operators & Engines
status: verifying
stopped_at: Phase 89 complete, ready to verify Phase 85
last_updated: "2026-12-14T13:57:26.612Z"
last_activity: 2026-12-14
last_activity_desc: Phase 89 complete, transitioned to Phase 85
state_head: 4ebace81fd98abdb74657dec161e6a50f69112fb
progress:
  total_phases: 5
  completed_phases: 4
  total_plans: 26
  completed_plans: 26
  percent: 80
---

# Project State

## Project Reference

See: .planning/PROJECT.md (updated 2026-12-10)

**Core value:** Users can solve complex optimization problems with composable, performant genetic algorithms — without fighting the library
**Current focus:** Phase 89 — Permutation Local Search & TSP Memetic Example

## Current Position

Milestone: v3.1.0 — f32 Support & Pluggable Local Search (Phases 85-89)
Phase: 85 — f32 for Real-Valued Operators & Engines
Plan: 5
Status: Phase complete — ready for verification
Last activity: 2026-12-14 — Phase 89 complete, transitioned to Phase 85

Progress: [████████░░] 80%

Tracks: f32 (85 → 86) and local search (87 → 88 → 89) are independent and may run in parallel; the local-search chain is strict.

## Accumulated Context

### Decisions

- v3.0.0: GaError::InternalError(String) is the canonical variant for violated internal invariants (poisoned mutexes); mutex callers use map_err propagation, never unwrap/expect
- v2.3.0: `#[path]` re-exports in lib.rs are the canonical non-breaking restructure pattern — no semver bump needed
- v2.3.0: `mod.rs` directory form required when restructured modules have nested submodules
- v2.3.0: New engines land in `src/engines/` with their own subdirectory; `src/lib.rs` adds the re-export
- v2.3.0: `DeGene` trait extension pattern for engines requiring type-specific arithmetic (f64)
- v2.4.0: Observer wiring uses same `Option<Arc<dyn GaObserver<U>>>` pattern as `ga.rs` — zero overhead when None, no per-engine sub-traits
- v2.4.0: Observer import path is `use crate::observer::GaObserver` (not `crate::observe::observer::GaObserver`) — lib.rs re-exports via `#[path]` alias
- v2.4.0: normalize_st uses ASF-based intercepts with degenerate-nadir fallback + epsilon clamp for DTLZ2 and sparse-population safety
- v2.4.0: SMS-EMOA uses steady-state (mu+1) with hypervolume contribution removal; IBEA uses pairwise I_eps+ indicator with exponential scaling
- v3.0.0: Architecture audit goes first — its decisions shape how new types (Strategy trait, advanced genotypes, variable-length chromosomes) are designed
- v3.0.0: `ChromosomeT` splits into `ChromosomeT` (minimal core) and `LinearChromosome: ChromosomeT` (flat-slice contract) — `TreeChromosome: ChromosomeT` is a parallel branch, never a subtrait of `LinearChromosome`
- v3.0.0: `MultiCaseFitness: ChromosomeT` locked in Phase 50 before Phase 53 — reused by `GpChromosome` for GP program synthesis
- v3.0.0: No new external crates required except conditional `serde_stacker` (gated behind existing `serde` feature flag) — verify wasm32 compatibility before committing
- v3.0.0: `GpGa<U: TreeChromosome>` is a separate engine from `Ga<U: LinearChromosome>` — GP loop differences (ramped init, bloat control, depth limits) do not belong in the standard GA hot path
- v3.0.0: `Box<N>` recursive enum for tree nodes (rejected arena crates) — subtree clone is O(subtree), not O(arena); arena index-remapping across arenas is too complex
- [Phase ?]: .planning/phases/71-per-operator-mutation-params/71-01-SUMMARY.md
- [Phase ?]: v3.0.0: Mutation and all *Params structs derive Copy (D-01); MutationConfiguration derives Copy (D-02) — zero-runtime-cost prerequisite for Plan 02 clone elimination
- [Phase ?]: v3.0.0: offspring_buf allocated once before generation loop (Vec::with_capacity(population_size * 2)) and reused each generation via parent_crossover out: &mut Vec<U> (D-07/D-08/D-09)
- [Phase ?]: v3.0.0: Uncrossed pairs produce no offspring — return Ok(Vec::new()) when crossover probability roll fails (D-04/D-05); offspring = crossed_pairs * 2 per generation
- [Phase ?]: v3.0.0: 1-child multi-parent crossover fallback uses parent_2 not parent_1 (D-06)
- [Phase ?]: v3.0.0: extract_elite returns Vec<usize> indices (D-10) — allocation-free extract phase; caller clones from pre-survivor-selection snapshot
- [Phase ?]: v3.0.0: Discretionary local-search clone retained — >=10 elimination target met exactly (10 of 19); parallel-path clone architecturally required for rayon
- [Phase ?]: with_fitness_fn trigger pattern for calculate_fitness during init
- [Phase 85]: Plan 85-01: multi-entry Range<f32>::with_real_value clamps to the envelope (min lo, max hi); bounds() stays first-entry (D-05). Flagged costly assumption A2.
- [Phase 85]: Plan 85-01: f64 to_bits fingerprints (tests/test_f64_fingerprint.rs, commit 531e656) are enforced only on macos-aarch64; goldens guard other platforms.
- [Phase 87]: 87-04: local_search_step and refine_offspring require U::Gene: Debug (hash_dna for the untouched-individual exemption)
- [Phase 87]: 87-05: FixedFitness penalties stay additive; only Maximization subtracts. Local search wraps the raw function with constraints::penalize only when constraint fns and a strategy exist
- [Phase 89]: 89-01: pair-index decode is an O(n) row walk (no allocation); single-stage and Mixed neighbourhoods share one VND stage loop; BestImprovement applies the best already-evaluated move even when a pass is cut short
- [Phase 89]: 89-02: SimulatedAnnealing T0 auto-calibrated from sampled uphill losses (chi0 0.4), cooling alpha = ratio^(1/max_iterations), best-so-far returned, max_iterations counts proposals only
- [Phase 89]: 89-03: penalties_active true only when constraint fns AND a non-None PenaltyStrategy are configured; delta evaluations counted per candidate regardless of outcome with saturating adds; LocalSearchStats.improved counts strict improvements only
- [Phase 89]: 89-04: MoveDelta hook counts only Some answers; D-03 final re-evaluation restores start when not strictly better; MoveEvaluation drops used_delta
- [Phase 89]: 89-05: custom operator wins over enum in local_search_check; only requires_permutation() operators are type-checked
- [Phase 89]: 89-06: SA default target_acceptance 0.4 -> 0.3 from TSP sweep; HC defaults (1000/500) and final_temperature_ratio 0.01 kept
- [Phase 89]: 89-07: example closing sentence is computed from the run so it cannot overclaim a memetic win; run hint is RUST_LOG=debug because LogObserver logs local-search stats at debug

### Decisions (v3.1.0 — locked at roadmap creation)

- v3.1.0: Zero new dependencies; stay on rand 0.9, metrics 0.24, MSRV 1.81. Additive-only minor release (new traits, builder methods, `Copy`-payload enum variants, `#[serde(default)]` fields, default no-op observer hooks)
- v3.1.0: Local search sees **penalised** fitness — engine re-applies constraint penalties to the operator's result; operator receives the uncached raw fitness fn (LS-07)
- v3.1.0: Legacy `HillClimbing` is **fixed** to honour `ProblemSolving::Maximization` and `LocalSearchConfiguration.hill_climbing`; CHANGELOG "fixed"; seeded results of existing memetic users change (RNG source moves to `ctx.rng`) (LS-09)
- v3.1.0: **Strict error propagation on ALL local-search paths** (custom + legacy enum): first error by index stops the run with `GaError`, individual restored first, fitness-fn `.expect()` becomes `ConfigurationError`; CHANGELOG "changed" (LS-08). Supersedes research recommendation to silent-skip the legacy path
- v3.1.0: **Delta-evaluation hook ships in v3.1.0** — optional, falls back to full evaluation on `None`, structs not enum variants (PLS-04)
- v3.1.0: `LocalSearchContext` carries `problem_solving`, is `#[non_exhaustive]` with `new(..)`, has `is_better`/`expired` helpers (LS-02)
- v3.1.0: `best_delta` positive = improvement for Min and Max; initialised `0.0`; always finite; measured before Baldwinian restore (LSS-02)
- v3.1.0: Configured-but-skipped generations report `Some(zeroed)` `LocalSearchStats`; `None` only when LS is off (LSS-01)
- v3.1.0: GP f32 via additive `MathNode32`; `GpNode` trait unchanged; fitness stays f64; generic GP value type deferred to v4 (GPF-01)
- v3.1.0: Local-search operator `Arc<dyn ChromosomeLocalSearch<U>>` lives on the `Ga` struct, never in `GaConfiguration`; adapters for the legacy enum are concrete, never a blanket impl
- v3.1.0: Per-call RNG is a pure keyed derivation `rng::make_rng_stream(seed, generation, index)` that never touches the global `COUNTER`
- v3.1.0: f32 engine internals (CMA-ES/PSO/EDA/DE state) stay f64; clamp in f64 then narrow to f32; f32 impls are added beside f64 code so golden-test RNG order is untouched
- v3.1.0: Extract-then-extend — the duplicated memetic block moves verbatim into `src/engines/ga/memetic.rs` as a behaviour-preserving step before any new behaviour (first plan of Phase 87)

### Decisions (phase 59)

- v3.0.0: IPOP-CMA-ES example uses DIMENSIONS=10, stagnation_threshold=50, max_restarts=3 — bounds example to at most 800 generations while demonstrating restart benefit on multimodal Rastrigin landscape

### Roadmap Evolution

- 2026-05-19: Roadmap created — Phases 47-53 defined for v3.0.0
- 2026-05-31: Phases 54 (N-ary selection) and 55 (VectorFitness) completed
- 2026-06-01: Phase 56 (CMA-ES) complete; phases 57-65 added to ROADMAP with goals and success criteria; `DeGene` renamed to `RealGene`
- 2026-12-10: v3.1.0 roadmap created — Phases 85-89 (f32 operators/engines, GP f32, LS foundation, LS stats/observer, permutation LS + TSP); 31/31 requirements mapped; v3.0.0 collapsed to an archive reference

### Decisions (phase 56)

- v3.0.0: `DeGene` hard-renamed to `RealGene` in phase 56 — relocated to `src/traits/real_gene.rs`; `CmaEngine` and future real-valued engines use `U::Gene: RealGene` bound
- v3.0.0: `CmaEngine` uses Jacobi eigendecomposition (no lapack) + Box-Muller sampling; WASM-compatible (no par_iter, no Instant)

### Decisions (phase 60)

- v3.0.0: `BatchFitnessEvaluator<U>` placed in `src/fitness/batch.rs`, re-exported via `src/lib.rs`
- v3.0.0: CMA mutual-exclusivity for batch vs scalar is last-writer-wins (batch silently overrides scalar) — Ga uses stricter ConfigurationError because its `fitness_fn` is Optional
- v3.0.0: `batch_evaluate_pop` structurally replicated on CmaEngine (not shared utility) — bounded footprint; extraction deferred to refactor phase
- v3.0.0: batch+cache partition (D-06) releases Mutex before `evaluate_batch` call to avoid blocking during expensive GPU/remote evaluations (Pitfall 2 / T-60-05)

### Decisions (phase 76)

- v3.0.0: Module deduplication via `pub use` re-export: delete duplicate file, add `pub use` in mod.rs — eliminates code duplication so parallel improvements in shared module apply to all engines
- v3.0.0: Parallel NDS threshold of n >= 100 chosen to balance parallelization overhead against speedup for typical multi-objective workloads
- v3.0.0: `domination_count` derived by inverting `dominated_set` rather than from per-thread results — the parallel split means per-thread results only capture dominators j > i
- v3.0.0: Cross-thread merge deduplication via `sort_unstable + dedup` prevents front extraction underflow from duplicate entries

### Blockers/Concerns

- No blockers. Research flags to honour during planning:
  - Phase 85 (MEDIUM): CMA-ES/PSO/Scatter re-read state from f32-quantised genes — convergence tolerances need empirical tuning
  - Phase 86: short design spike to confirm f32 constants/terminals only (not f32-native evaluation)
  - Phase 87: highest-risk refactor (memetic extraction) and the behaviour changes to legacy local search (HillClimbing fix, strict errors) — needs CHANGELOG entries
  - Phase 88: `GenerationStats` struct-literal change (4 in-repo sites) — run `cargo semver-checks`
- `.planning/config.json` is absent: `phase_id_convention` defaults to `sequential`; granularity assumed standard-to-fine (5 phases requested by orchestrator)
- Cargo.toml version bump to 3.1.0 must be the first commit on `milestone/v3.1.0` before any phase work merges

## Deferred Items

Items acknowledged and deferred at milestone close on 2026-06-24:

| Category | Item | Status |
|----------|------|--------|
| verification | Phase 67 VERIFICATION.md: human_needed | deferred |

## Session Continuity

Last session: 2026-12-14T13:48:07.032Z
Stopped at: Phase 89 complete, ready to verify Phase 85
Resume file: None

### Phase 86 Context Session (2026-12-10)

Phase: 86 (GP with f32 Terminals) — CONTEXT gathered
Decisions captured:

- D-01: MathNode32 mirrors MathNode exactly (Add, Sub, Mul, ProtectedDiv, Const(f32), Var(usize))
- D-02: Non-finite fitness sanitized to worst finite per ProblemSolving (min→f64::MAX, max→f64::MIN)
- D-03: f32 eval_with_vars uses same name as f64 version (no clash on different concrete type)
- D-04: Example is direct port of f64 gp_symbolic_regression.rs
- D-05: MathNode32 derives Serde behind feature flag, mirroring MathNode pattern

Deferred: transcendental functions, generic GP value type (v4), f32-native evaluation trait (v4)
Next: /gsd-plan-phase 86

## Performance Metrics

| Phase | Plan | Duration | Notes |
|-------|------|----------|-------|
| Phase 70-replace-operator-downcasting P01 | 2min | 2 tasks | 3 files |
| Phase 71 P01 | 50min | - tasks | - files |
| Phase 75 P01 | 5min | 2 tasks | 2 files |
| Phase 75 P02 | 7min | 3 tasks | 2 files |
| Phase 75 P03 | 30min | 4 tasks | 14 files |
| Phase 76 P01 | 1min | 1 task | 2 files |
| Phase 76 P02 | 8min | 2 tasks | 3 files |
| Phase 78 P01 | 5min | 3 tasks | 6 files |
| Phase 80 P01 | 5min | 2 tasks | 2 files |
| Phase Phase 80 PP02 | 2min | 1 task tasks | 1 file files |
| Phase 80 P03 | 5min | 2 tasks | 2 files |
**Per-Plan Metrics:**

| Plan | Duration | Tasks | Files |
|------|----------|-------|-------|
| Phase 85 P01 | 20 min | 2 tasks | 6 files |
| Phase 87 P01 | 25 min | 2 tasks | 3 files |
| Phase 87 P02 | 15min | 3 tasks | 9 files |
| Phase 87 P03 | 40min | 3 tasks | 9 files |
| Phase 87 P04 | 55min | 3 tasks | 7 files |
| Phase 87 P05 | 40min | 2 tasks | 6 files |
| Phase 88 P02 | 45min | 3 tasks | 4 files |
| Phase 88 P03 | 30min | 3 tasks | 8 files |
| Phase 89 P01 | 45min | 3 tasks | 6 files |
| Phase 89 P02 | 25min | 2 tasks | 4 files |
| Phase 89 P03 | 25min | 3 tasks | 9 files |
| Phase 89 P04 | 30min | 2 tasks | 5 files |
| Phase 89 P05 | 25min | 2 tasks | 8 files |
| Phase 89 P06 | 35min | 3 tasks | 5 files |
| Phase 89 P07 | 40min | 3 tasks | 10 files |

## Operator Next Steps

- Run `/gsd-plan-phase 85` (f32 track) and/or `/gsd-plan-phase 87` (local-search track) — the two tracks are independent
- First commit on `milestone/v3.1.0` must bump `Cargo.toml` to `3.1.0`
