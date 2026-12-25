# Phase 88: Local Search Statistics & Observer - Context

**Gathered:** 2026-12-11
**Status:** Ready for planning

<domain>
## Phase Boundary

Users can see exactly what local search did each generation — through `GenerationStats.local_search` (an `Option<LocalSearchStats>` with `applied`, `improved`, `improvements`, `best_delta`, `evaluations`, `elapsed`) and through the `GaObserver::on_local_search` hook (default no-op, so existing observers compile). `CompositeObserver`, `LogObserver`, `TracingObserver`, and `MetricsObserver` forward the hook. Zero overhead when local search is disabled; v3.0.0 checkpoints still load (`serde(default)`); `GenerationStats` gains `Default`. Requirements LSS-01..LSS-05, GitHub #295.

Not in this phase: built-in permutation local search operators (`PermutationHillClimbing`, `SimulatedAnnealing`), delta-evaluation hook, or the TSP example (Phase 89).
</domain>

<decisions>
## Implementation Decisions

### Hook firing policy
- **D-01:** `on_local_search` fires **only when `applied > 0`** (at least one candidate was processed by local search). When the application strategy skips the generation (e.g., `EveryNGenerations` off-cycle), the hook does not fire. This follows the research recommendation in ROADMAP.md. — **Reversibility:** reversible — changing the condition is a one-line edit in the generation loop.

### Hook payload
- **D-02:** `on_local_search` receives **only `&LocalSearchStats`**. Observers already track generation via `on_generation_start`/`on_generation_end`; no need to duplicate it. Keeps the trait minimal. — **Reversibility:** reversible — adding a `generation` parameter later is a non-breaking addition (default impl ignores it).

### Evaluation counting
- **D-03:** Fitness evaluations made by custom operators are counted via a **wrapper function** around the raw `fitness_fn` passed to `improve()`. The wrapper increments a counter on each call. This matches the ROADMAP note: "evaluation counting is a wrapper around the raw fitness function." The counter is aggregated in the sequential reduce after the indexed parallel collect. — **Reversibility:** costly — the counting logic is embedded in the hot path (`refine_offspring`); changing it requires rewriting the parallel/sequential aggregation.

### LocalSearchStats location
- **D-04:** `LocalSearchStats` is defined in **`src/stats.rs`** alongside `GenerationStats`. Same serialization concerns, natural home for stats types, easy for users to find. — **Reversibility:** reversible — moving the struct later is a mechanical refactor.

### Elapsed time type
- **D-05:** `elapsed` uses **`f64` milliseconds**. Matches the observer hook pattern where `Duration` is converted to `f64` ms for metrics (e.g., `TracingObserver`, `MetricsObserver`). Serializes cleanly with `serde` without extra dependencies. — **Reversibility:** reversible — changing the unit is a search/replace across the stats collection and observer emission sites.

### Default implementation
- **D-06:** `LocalSearchStats` **derives `Default`** (all fields zero). Required for the "zeroed" case on configured-but-skipped generations (Locked Decision 7) and for `#[serde(default)]` on `GenerationStats.local_search`. — **Reversibility:** reversible — manual impl can replace derive if non-zero defaults are ever needed.

### Struct literal updates
- **D-07:** **All `GenerationStats` construction sites** are updated: `from_fitness_values`, the 4 in-repo struct literals, and any test helpers. Ensures `Default` works everywhere and `local_search: None` is the default when LS is off. — **Reversibility:** reversible — mechanical updates.

### the agent's Discretion
- Field ordering in `LocalSearchStats` (matches requirements order: `applied`, `improved`, `improvements`, `best_delta`, `evaluations`, `elapsed`).
- Exact `serde` attributes on `LocalSearchStats` fields (all `#[serde(default)]` for forward compatibility).
- Whether `MetricsObserver` emits a dedicated metric for local search (e.g., `ga.local_search.evaluations`, `ga.local_search.elapsed_ms`) or reuses existing gauges.
</decisions>

<canonical_refs>
## Canonical References

**Downstream agents MUST read these before planning or implementing.**

### Milestone planning
- `.planning/ROADMAP.md` §"Phase 88" — success criteria, notes, phase gate
- `.planning/REQUIREMENTS.md` §"LSS — Local search statistics & observability" — LSS-01..LSS-05
- `.planning/ROADMAP.md` §"v3.1.0 Milestone Notes" — Locked Decisions 6, 7 (best_delta sign, zeroed stats)

### Prior phase context
- `.planning/phases/87-pluggable-local-search-foundation/87-CONTEXT.md` — extracted memetic architecture, `refine_offspring`, `StepContext`, `LocalSearchContext`, locked decisions on penalties, errors, HillClimbing

### Existing code
- `src/stats.rs` — `GenerationStats` definition, `from_fitness_values`, serialization
- `src/observe/observer/mod.rs` — `GaObserver` trait, `NoopObserver`, `AllObserver`, hook list
- `src/observe/observer/composite.rs` — `CompositeObserver` fan-out impl
- `src/observe/observer/log.rs` — `LogObserver` log-level reproduction
- `src/observe/observer/tracing_observer.rs` — `TracingObserver` tracing spans
- `src/observe/observer/metrics_observer.rs` — `MetricsObserver` metrics facade
- `src/engines/ga/memetic.rs` — `local_search_step`, `refine_offspring`, `select_candidates`, `StepContext`
- `src/engines/ga/stats.rs` — `collect_generation_stats` wrapper
- `src/operations/local_search/context.rs` — `LocalSearchContext` with `is_better`, `expired`
- `src/traits/operators.rs` — `ChromosomeLocalSearch` trait
- `src/configuration.rs` — `LocalSearchConfiguration`, `LocalSearchApplicationStrategy`

### Tests and validation
- `tests/engines/local_search.rs` — existing local search engine tests
- `tests/operations/test_local_search.rs` — operator contract tests (to be extended)
- `cargo test --features observer-tracing,observer-metrics` — observer feature matrix
- `cargo test --test golden_tests` — seeded determinism
</canonical_refs>

<code_context>
## Existing Code Insights

### Reusable Assets
- `src/engines/ga/memetic.rs::refine_offspring` — single call site for all local search; already returns per-candidate outcomes; natural place to collect stats
- `src/engines/ga/memetic.rs::select_candidates` — determines which offspring indices receive local search; `applied = candidates.len()`
- `src/engines/ga/stats.rs::collect_generation_stats` — stats factory; extend to attach `local_search`
- `src/observe/observer/mod.rs::GaObserver` — add `on_local_search` default no-op hook
- `src/observe/observer/composite.rs` — fan-out pattern to replicate for new hook
- `src/operations/local_search/context.rs::LocalSearchContext` — already has `is_better` for `best_delta` sign logic

### Established Patterns
- Observer hooks: default no-op in trait, explicit impl in each observer, fan-out in `CompositeObserver`
- `GenerationStats` optional fields use `#[serde(default)]` + `Option<T>` (`cache_hits`, `cache_misses`, `true_fitness_calls`, `dynamic_mutation_probability`)
- Per-call RNG via `rng::make_rng_stream(seed, generation, index)` — deterministic across thread counts
- Parallel collect + sequential reduce in `refine_offspring` for deterministic stats without atomics
- `#[non_exhaustive]` structs constructed via `::new(...)` (e.g., `LocalSearchContext`)

### Integration Points
- `Ga<U>::local_search_step` (in `memetic.rs`) — called from two run loops in `mod.rs` (lines ~1692, ~2796); stats collected after survivor selection, before `on_generation_end`
- `collect_generation_stats` called in both run loops (lines ~1866, ~2970); `local_search` field populated here
- `notify(|obs| obs.on_generation_end(&notify_stats))` (lines ~2008, ~3080) — `on_local_search` should fire before this, after stats are finalized
- Checkpoint serialization: `Checkpoint { stats: Vec<GenerationStats>, ... }` — `serde(default)` on `local_search` ensures v3.0.0 compatibility
</code_context>

<specifics>
## Specific Ideas

- `LocalSearchStats` field types: `applied: u64`, `improved: u64`, `improvements: u64`, `best_delta: f64`, `evaluations: u64`, `elapsed: f64` (ms)
- `best_delta` measured **before** Baldwinian restore (Locked Decision 6); positive = improvement for both Min/Max
- Evaluation wrapper: `struct CountingFitnessFn<F> { inner: F, counter: &AtomicU64 }` — but since parallel collect is indexed, use thread-local counters merged in sequential reduce (no atomics in hot path)
- `on_local_search` fires inside the generation loop, after `local_search_step` and before `collect_generation_stats` / `on_generation_end`
- Zero overhead when LS disabled: `local_search: None` in `GenerationStats`; `on_local_search` never called because `local_search_step` returns early at `if ls_config.is_none()`
</specifics>

<deferred>
## Deferred Ideas

None — discussion stayed within phase scope.
</deferred>

---

*Phase: 88-Local Search Statistics & Observer*
*Context gathered: 2026-12-11*