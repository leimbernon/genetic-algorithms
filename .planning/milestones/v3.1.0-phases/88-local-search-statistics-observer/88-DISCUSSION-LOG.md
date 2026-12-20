# Phase 88: Local Search Statistics & Observer - Discussion Log

> **Audit trail only.** Do not use as input to planning, research, or execution agents.
> Decisions are captured in CONTEXT.md — this log preserves the alternatives considered.

**Date:** 2026-12-11
**Phase:** 88-local-search-statistics-observer
**Areas discussed:** Hook timing, Hook payload, Eval counting, Stats location, Elapsed type, Default impl, Struct literals

---

## Hook timing

| Option | Description | Selected |
|--------|-------------|----------|
| Only when applied > 0 (research recommendation) | Fire only when at least one candidate was processed by local search. Quieter for users who want signal only when something happened. Matches the ROADMAP note. | ✓ |
| Always when local search is configured | Fire every generation where local search config exists, even if strategy skipped it (e.g., EveryNGenerations). Gives consistent per-generation visibility. | |
| You decide | I'll follow your recommendation based on the codebase patterns. | |

**User's choice:** Only when applied > 0 (research recommendation)
**Notes:** Matches the ROADMAP.md note "on_local_search fires only when applied > 0 (research recommendation) — Phase 88 planning."

---

## Hook payload

| Option | Description | Selected |
|--------|-------------|----------|
| Just LocalSearchStats (recommended) | Pass the stats struct directly. Observers already have generation from on_generation_end context. Minimal, clean. | ✓ |
| Generation + LocalSearchStats | Pass (generation: usize, stats: &LocalSearchStats). More explicit for observers that don't track generation themselves. | |
| Full context: generation, candidates, mode, strategy | Richer payload for advanced logging. More complex API surface. | |

**User's choice:** Just LocalSearchStats (recommended)
**Notes:** Observers track generation via on_generation_start/on_generation_end; no need to duplicate.

---

## Eval counting

| Option | Description | Selected |
|--------|-------------|----------|
| Wrapper function around raw fitness_fn (recommended) | Wrap the fitness_fn passed to operator with a counter. Matches ROADMAP: 'evaluation counting is a wrapper around the raw fitness function'. Transparent to operator. | ✓ |
| Operator returns count via improve() return value | Change ChromosomeLocalSearch::improve to return (improvements, evaluations) tuple. Breaking change to trait. | |
| Thread-local counter in LocalSearchContext | Add evaluation counter to LocalSearchContext. Operator manually increments. More burden on operator authors. | |

**User's choice:** Wrapper function around raw fitness_fn (recommended)
**Notes:** Matches the ROADMAP note about indexed parallel collect + sequential reduce with wrapper around raw fitness function.

---

## Stats location

| Option | Description | Selected |
|--------|-------------|----------|
| In src/stats.rs alongside GenerationStats (recommended) | Natural home; same serialization concerns; keeps stats types together. Easy for users to find. | ✓ |
| In src/operations/local_search/mod.rs | Colocated with local search types. But stats.rs is the established stats module. | |
| In src/engines/ga/memetic.rs (private) | Internal to the engine. But users need to read it from GenerationStats. | |

**User's choice:** In src/stats.rs alongside GenerationStats (recommended)
**Notes:** Consistent with existing stats module organization.

---

## Elapsed type

| Option | Description | Selected |
|--------|-------------|----------|
| f64 (milliseconds) — matches observer hook pattern | Observer hooks receive Duration but convert to f64 ms for metrics. f64 serializes cleanly with serde. | ✓ |
| Duration | Native Rust type. Requires serde_with or custom serialize for human-readable output. More precise but heavier. | |
| u64 (nanoseconds) | Integer nanoseconds. No floating-point, serializes cleanly. Less intuitive to read. | |

**User's choice:** f64 (milliseconds) — matches observer hook pattern
**Notes:** Consistent with how TracingObserver and MetricsObserver convert Duration to f64 ms.

---

## Default impl

| Option | Description | Selected |
|--------|-------------|----------|
| Yes, derive Default (all zeros) (recommended) | Simple, matches the 'zeroed' requirement for configured-but-skipped generations. Required for serde(default) on GenerationStats.local_search anyway. | ✓ |
| Manual impl with explicit zeros | Same effect but more explicit. Useful if some fields need non-zero defaults later. | |

**User's choice:** Yes, derive Default (all zeros) (recommended)
**Notes:** Required for the zeroed case and serde(default).

---

## Struct literals

| Option | Description | Selected |
|--------|-------------|----------|
| Yes, update all construction sites (recommended) | Update from_fitness_values, the 4 struct literals, and any test helpers. Ensures Default works everywhere. | ✓ |
| Only the 4 struct literals mentioned | Minimal change. from_fitness_values is the primary constructor; if it sets local_search: None, Default may not be used there. | |

**User's choice:** Yes, update all construction sites (recommended)
**Notes:** Comprehensive update ensures consistency.

---

## the agent's Discretion

- Field ordering in `LocalSearchStats` (matches requirements order: `applied`, `improved`, `improvements`, `best_delta`, `evaluations`, `elapsed`).
- Exact `serde` attributes on `LocalSearchStats` fields (all `#[serde(default)]` for forward compatibility).
- Whether `MetricsObserver` emits a dedicated metric for local search (e.g., `ga.local_search.evaluations`, `ga.local_search.elapsed_ms`) or reuses existing gauges.

## Deferred Ideas

None — discussion stayed within phase scope.