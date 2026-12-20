# Phase 88: Local Search Statistics & Observer - Research

**Researched:** 2026-12-11
**Domain:** Rust genetic algorithms library — statistics collection, observer pattern, memetic algorithm instrumentation
**Confidence:** HIGH

## Summary

Phase 88 adds observability for the local search (memetic) step introduced in Phase 87. Users need to see exactly what local search did each generation — how many candidates were processed, how many improved, how many individual improvements occurred, the best fitness delta, how many fitness evaluations were consumed, and how much wall-clock time was spent. This data is exposed in two ways:

1. **`GenerationStats.local_search`**: An `Option<LocalSearchStats>` field on the per-generation statistics struct. `None` when local search is disabled entirely; `Some(zeroed)` when local search is configured but skipped for that generation (e.g., `EveryNGenerations` off-cycle).
2. **`GaObserver::on_local_search`**: A new lifecycle hook with a default no-op implementation so existing observers compile without changes. The four built-in observers (`CompositeObserver`, `LogObserver`, `TracingObserver`, `MetricsObserver`) forward/emit this hook.

Key constraints from Phase 87 decisions (locked in CONTEXT.md):
- Hook fires **only when `applied > 0`** (D-01)
- Hook receives **only `&LocalSearchStats`** (D-02)
- Evaluation counting uses a **wrapper function** around the raw fitness function (D-03)
- `LocalSearchStats` lives in **`src/stats.rs`** (D-04)
- `elapsed` uses **`f64` milliseconds** (D-05)
- `LocalSearchStats` **derives `Default`** (D-06)
- All `GenerationStats` construction sites updated (D-07)

Zero overhead when local search is disabled: the generation loop returns early at `if ls_config.is_none()` and never calls `on_local_search`. Checkpoint compatibility is maintained via `#[serde(default)]` on the new `Option<LocalSearchStats>` field and `Default` on `LocalSearchStats` itself.

**Primary recommendation:** Implement statistics collection inside `refine_offspring` (the single call site for all local search) using thread-local counters merged in the sequential reduce phase, then populate `GenerationStats.local_search` in `collect_generation_stats` and fire `on_local_search` before `on_generation_end`.

## User Constraints (from CONTEXT.md)

### Locked Decisions
- **Hook firing policy (D-01):** `on_local_search` fires **only when `applied > 0`** (at least one candidate was processed by local search). When the application strategy skips the generation (e.g., `EveryNGenerations` off-cycle), the hook does not fire. — **Reversibility:** reversible — changing the condition is a one-line edit in the generation loop.
- **Hook payload (D-02):** `on_local_search` receives **only `&LocalSearchStats`**. Observers already track generation via `on_generation_start`/`on_generation_end`; no need to duplicate it. Keeps the trait minimal. — **Reversibility:** reversible — adding a `generation` parameter later is a non-breaking addition (default impl ignores it).
- **Evaluation counting (D-03):** Fitness evaluations made by custom operators are counted via a **wrapper function** around the raw `fitness_fn` passed to `improve()`. The wrapper increments a counter on each call. This matches the ROADMAP note: "evaluation counting is a wrapper around the raw fitness function." The counter is aggregated in the sequential reduce after the indexed parallel collect. — **Reversibility:** costly — the counting logic is embedded in the hot path (`refine_offspring`); changing it requires rewriting the parallel/sequential aggregation.
- **LocalSearchStats location (D-04):** `LocalSearchStats` is defined in **`src/stats.rs`** alongside `GenerationStats`. Same serialization concerns, natural home for stats types, easy for users to find. — **Reversibility:** reversible — moving the struct later is a mechanical refactor.
- **Elapsed time type (D-05):** `elapsed` uses **`f64` milliseconds**. Matches the observer hook pattern where `Duration` is converted to `f64` ms for metrics (e.g., `TracingObserver`, `MetricsObserver`). Serializes cleanly with `serde` without extra dependencies. — **Reversibility:** reversible — changing the unit is a search/replace across the stats collection and observer emission sites.
- **Default implementation (D-06):** `LocalSearchStats` **derives `Default`** (all fields zero). Required for the "zeroed" case on configured-but-skipped generations (Locked Decision 7) and for `#[serde(default)]` on `GenerationStats.local_search`. — **Reversibility:** reversible — manual impl can replace derive if non-zero defaults are ever needed.
- **Struct literal updates (D-07):** **All `GenerationStats` construction sites** are updated: `from_fitness_values`, the 4 in-repo struct literals, and any test helpers. Ensures `Default` works everywhere and `local_search: None` is the default when LS is off. — **Reversibility:** reversible — mechanical updates.

### the agent's Discretion
- Field ordering in `LocalSearchStats` (matches requirements order: `applied`, `improved`, `improvements`, `best_delta`, `evaluations`, `elapsed`).
- Exact `serde` attributes on `LocalSearchStats` fields (all `#[serde(default)]` for forward compatibility).
- Whether `MetricsObserver` emits a dedicated metric for local search (e.g., `ga.local_search.evaluations`, `ga.local_search.elapsed_ms`) or reuses existing gauges.

### Deferred Ideas (OUT OF SCOPE)
None — discussion stayed within phase scope.

---

## Phase Requirements

| ID | Description | Research Support |
|----|-------------|------------------|
| LSS-01 | User can read `GenerationStats.local_search: Option<LocalSearchStats>` (`applied`, `improved`, `improvements`, `best_delta`, `evaluations`, `elapsed`) — `None` when local search is off, `Some(zeroed)` on configured-but-skipped generations | `src/stats.rs` — add `LocalSearchStats` struct, add `local_search: Option<LocalSearchStats>` to `GenerationStats`, update `from_fitness_values` and all construction sites, implement `Default` for `GenerationStats` |
| LSS-02 | `best_delta` is positive for improvement under both minimisation and maximisation and is always finite (serialisable) | Use `LocalSearchContext::is_better` logic (already handles Min/Max/FixedFitness) to compute delta; ensure finiteness before storing |
| LSS-03 | User's `GaObserver` receives `on_local_search` (default no-op, so existing observers compile); `CompositeObserver`, `LogObserver`, `TracingObserver` and `MetricsObserver` forward/emit it | `src/observe/observer/mod.rs` — add hook to `GaObserver` trait with default impl; update 4 observer impls |
| LSS-04 | Evaluation counts include calls made by custom operators through the provided fitness function | Wrapper function around `fitness_fn` in `refine_offspring` that increments a thread-local counter; merged in sequential reduce |
| LSS-05 | No measurable overhead when local search is disabled; v3.0.0 checkpoints still load (`serde(default)`); `GenerationStats` gets `Default` and the struct-literal change is noted in MIGRATION/CHANGELOG | Early return in `local_search_step` when `ls_config.is_none()`; `#[serde(default)]` on `Option<LocalSearchStats>`; derive `Default` on `GenerationStats` |

---

## Architectural Responsibility Map

| Capability | Primary Tier | Secondary Tier | Rationale |
|------------|-------------|----------------|-----------|
| Local search statistics collection | API / Backend (Rust library) | — | Core library logic; runs in the GA engine hot path |
| Observer hook dispatch | API / Backend (Rust library) | — | Trait-based observer pattern; synchronous in-process |
| Statistics serialization (checkpoints) | Database / Storage | API / Backend | `serde` serialization of `GenerationStats` for checkpoint persistence |
| Metrics emission (Prometheus, etc.) | CDN / Static (exporters) | API / Backend | `MetricsObserver` emits via `metrics` facade; external scrapers consume |

---

## Standard Stack

### Core
| Library | Version | Purpose | Why Standard |
|---------|---------|---------|--------------|
| `rand` | 0.9.x | RNG for per-call streams, candidate selection | Already in `Cargo.toml`; MSRV 1.81 compatible |
| `serde` | 1.0.x | Serialization for checkpoints, `GenerationStats` | Already in `Cargo.toml` behind `serde` feature flag |
| `metrics` | 0.24.x | Metrics facade for `MetricsObserver` | Already in `Cargo.toml` behind `observer-metrics` feature |
| `tracing` | 0.1.x | Structured spans/events for `TracingObserver` | Already in `Cargo.toml` behind `observer-tracing` feature |
| `log` | 0.4.x | Logging facade for `LogObserver` | Already in `Cargo.toml` behind `logging` feature |
| `rayon` | 1.10.x | Parallel iteration in `refine_offspring` | Already in `Cargo.toml` behind `parallel` feature |

### Supporting
| Library | Version | Purpose | When to Use |
|---------|---------|---------|-------------|
| `criterion` | 0.5.x | Benchmarks for local search overhead | Dev dependency; benchmarks in `benches/` |

### Alternatives Considered
| Instead of | Could Use | Tradeoff |
|------------|-----------|----------|
| Thread-local counters in `refine_offspring` | `AtomicU64` in hot path | Atomics add cache-line contention; thread-local + sequential reduce is faster and deterministic |
| `Instant::elapsed()` in each candidate | Single `Instant` at start of `refine_offspring` | Per-candidate timing adds overhead; single measurement is sufficient for aggregate `elapsed` |

**Installation:** No new dependencies — all crates already in `Cargo.toml`.

**Version verification:** All crates verified against existing `Cargo.toml` — no new packages to audit.

---

## Package Legitimacy Audit

> **Required** whenever this phase installs external packages. Run the Package Legitimacy Gate protocol before completing this section.

**No new packages are installed in this phase.** All dependencies are already declared in `Cargo.toml`. This section is included for completeness.

| Package | Registry | Age | Downloads | Source Repo | Verdict | Disposition |
|---------|----------|-----|-----------|-------------|---------|-------------|
| (none) | — | — | — | — | — | — |

**Packages removed due to [SLOP] verdict:** none
**Packages flagged as suspicious [SUS]:** none

---

## Architecture Patterns

### System Architecture Diagram

```text
┌─────────────────────────────────────────────────────────────────────────────┐
│                        Ga<U>::run() Generation Loop                          │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│  for generation in 0..max_generations {                                     │
│      on_generation_start(generation)           ◄── Observer hook           │
│      │                                                                       │
│      ├─ select_parents()                                                     │
│      ├─ crossover() → offspring                                              │
│      ├─ mutate(offspring)                                                    │
│      ├─ evaluate_fitness(offspring)                                          │
│      │                                                                       │
│      ├─ local_search_step(offspring, generation, ...)                       │
│      │    │                                                                   │
│      │    ├─ select_candidates()  → indices where LS applies               │
│      │    ├─ refine_offspring(candidates)                                    │
│      │    │    │                                                              │
│      │    │    ├─ parallel collect: each candidate gets                      │
│      │    │    │   • its own RNG stream (seed, gen, index)                  │
│      │    │    │   • CountingFitnessFn wrapper (thread-local counter)       │
│      │    │    │   • operator.improve(individual, fitness_fn, ctx)          │
│      │    │    │   • returns (idx, Result<Option<U>, GaError>)             │
│      │    │    │                                                              │
│      │    │    └─ sequential reduce:                                         │
│      │    │         • merge evaluation counters                              │
│      │    │         • track: applied, improved, improvements, best_delta    │
│      │    │         • on error: return first by index, leave offspring      │
│      │    │         • on success: apply Lamarckian/Baldwinian merge         │
│      │    │                                                                   │
│      │    └─ returns Result<(), GaError> + stats aggregated in StepContext  │
│      │                                                                       │
│      ├─ survivor_selection(offspring + parents)                             │
│      │                                                                       │
│      ├─ collect_generation_stats()                                           │
│      │    │                                                                   │
│      │    └─ populates GenerationStats {                                    │
│      │           ...,                                                        │
│      │           local_search: Some(LocalSearchStats { ... }) | None       │
│      │       }                                                               │
│      │                                                                       │
│      ├─ if applied > 0: on_local_search(&local_search_stats)  ◄── NEW HOOK  │
│      │                                                                       │
│      └─ on_generation_end(&stats)                  ◄── Observer hook        │
│  }                                                                           │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
                                    │
                                    ▼
┌─────────────────────────────────────────────────────────────────────────────┐
│                        Observer Dispatch (notify)                           │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│  Arc<dyn GaObserver<U>>  ──►  CompositeObserver  ──►  Fan-out to all       │
│                                                                             │
│  Built-in observers implementing GaObserver:                                │
│  ┌─────────────────┐  ┌─────────────────┐  ┌────────────────────────────┐  │
│  │ LogObserver     │  │ TracingObserver │  │ MetricsObserver            │  │
│  │ (log crate)     │  │ (tracing crate) │  │ (metrics crate)            │  │
│  │                 │  │                 │  │                            │  │
│  │ on_local_search │  │ on_local_search │  │ on_local_search            │  │
│  │ → log::debug    │  │ → tracing::debug│  │ → metrics::counter/histogram│
│  └─────────────────┘  └─────────────────┘  └────────────────────────────┘  │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
```

### Recommended Project Structure
```
src/
├── stats.rs                              # GenerationStats, LocalSearchStats (NEW)
├── observe/
│   └── observer/
│       ├── mod.rs                        # GaObserver trait + on_local_search hook (NEW)
│       ├── composite.rs                  # CompositeObserver fan-out (UPDATE)
│       ├── log.rs                        # LogObserver impl (UPDATE)
│       ├── tracing_observer.rs           # TracingObserver impl (UPDATE)
│       └── metrics_observer.rs           # MetricsObserver impl (UPDATE)
├── engines/
│   └── ga/
│       ├── memetic.rs                    # refine_offspring stats collection (UPDATE)
│       ├── stats.rs                      # collect_generation_stats (UPDATE)
│       └── mod.rs                        # generation loop hook firing (UPDATE)
```

### Pattern 1: Thread-Local Counters + Sequential Reduce (Deterministic Parallel Aggregation)
**What:** In `refine_offspring`, each parallel task maintains its own counters for evaluations, improvements, etc. After `par_iter().map().collect()`, a sequential loop merges the per-task counters into aggregate totals.
**When to use:** Any parallel hot path where deterministic results across thread counts are required and atomics would add contention.
**Example:**
```rust
// Source: src/engines/ga/memetic.rs (existing pattern in refine_offspring)
let refine = |idx: usize| -> (usize, Result<Option<U>, GaError>) {
    // Thread-local counters
    let mut evaluations = 0u64;
    let mut improvements = 0u64;
    let mut best_delta = 0.0f64;
    
    let counting_fn = |dna: &[U::Gene]| {
        evaluations += 1;
        raw_fitness_fn(dna)
    };
    
    // ... operator.improve(&mut individual, &counting_fn, &mut ctx) ...
    
    (idx, (outcome, evaluations, improvements, best_delta))
};

#[cfg(all(not(target_arch = "wasm32"), feature = "parallel"))]
let results: Vec<_> = candidates.par_iter().map(|&idx| refine(idx)).collect();
#[cfg(any(target_arch = "wasm32", not(feature = "parallel")))]
let results: Vec<_> = candidates.iter().map(|&idx| refine(idx)).collect();

// Sequential reduce — deterministic, no atomics
let mut total_evaluations = 0u64;
let mut total_improvements = 0u64;
let mut best_delta = 0.0f64;
for (idx, (outcome, evals, imps, delta)) in results {
    total_evaluations += evals;
    total_improvements += imps;
    if delta > best_delta { best_delta = delta; }
    // ... error handling, merge refined individuals ...
}
```

### Pattern 2: Observer Hook Default No-Op + Fan-Out
**What:** New hooks added to `GaObserver` trait have empty default implementations. `CompositeObserver` iterates its inner observers and calls the hook on each. Each built-in observer implements the hook explicitly.
**When to use:** Adding new lifecycle events without breaking existing observer implementations.
**Example:**
```rust
// Source: src/observe/observer/mod.rs (existing pattern)
pub trait GaObserver<U: ChromosomeT>: Send + Sync {
    // ... existing hooks ...
    
    /// Called after local search completes for a generation.
    fn on_local_search(&self, _stats: &LocalSearchStats) {}
}

// Source: src/observe/observer/composite.rs (existing pattern)
impl<U: ChromosomeT> GaObserver<U> for CompositeObserver<U> {
    fn on_local_search(&self, stats: &LocalSearchStats) {
        for obs in &self.observers {
            obs.on_local_search(stats);
        }
    }
}
```

### Anti-Patterns to Avoid
- **Atomics in the hot path:** Using `AtomicU64` for evaluation counting inside `refine_offspring`'s parallel closure adds cache-line contention and breaks deterministic aggregation across thread counts. Use thread-local + sequential reduce instead.
- **Firing `on_local_search` when `applied == 0`:** The hook must only fire when at least one candidate was processed (D-01). Firing on skipped generations adds noise and violates the locked decision.
- **Adding `generation` to `on_local_search` payload:** Observers already track generation via `on_generation_start`/`on_generation_end`. Adding it duplicates state and bloats the trait (D-02).
- **Forgetting `#[serde(default)]` on `GenerationStats.local_search`:** Without it, v3.0.0 checkpoints (which lack the field) will fail to deserialize.

---

## Don't Hand-Roll

| Problem | Don't Build | Use Instead | Why |
|---------|-------------|-------------|-----|
| Fitness evaluation counting | Custom atomic counter in operator | Wrapper function + thread-local counter in `refine_offspring` | Operators must not manage evaluation counting; the engine owns the fitness function and evaluation budget. Wrapper ensures all calls (including operator-internal re-evaluations) are counted. |
| Per-generation statistics struct | Ad-hoc tuples or maps | `GenerationStats` with `local_search: Option<LocalSearchStats>` | Consistent serialization, checkpoint compatibility, observer payload, and API surface. |
| Observer hook dispatch | Manual `if let Some(obs) = ...` in generation loop | `notify(|obs| obs.on_local_search(&stats))` via `observer::dispatch` | Centralized no-op-when-None pattern; zero overhead when no observer attached. |
| Checkpoint serialization | Custom binary format | `serde` with `#[serde(default)]` on new optional fields | Backward/forward compatibility guaranteed; v3.0.0 checkpoints load without migration. |

**Key insight:** The GA engine already has a unified statistics collection point (`collect_generation_stats`) and a unified observer dispatch (`notify`). Extending these existing mechanisms is far simpler and more robust than building parallel infrastructure.

---

## Runtime State Inventory

> Not a rename/refactor/migration phase — **omitted**.

---

## Common Pitfalls

### Pitfall 1: Evaluation Counter Not Including Operator-Internal Re-evaluations
**What goes wrong:** The evaluation count only includes the initial fitness evaluation of each offspring, missing calls the operator makes inside `improve()` (e.g., hill climbing evaluating neighbors).
**Why it happens:** The operator receives a `fitness_fn` parameter; if the engine doesn't wrap it, the operator's internal calls bypass the counter.
**How to avoid:** Wrap the `fitness_fn` passed to `improve()` with a closure that increments a thread-local counter on every call. This is already the pattern in `refine_offspring` for the penalised fitness function.
**Warning signs:** `evaluations` field in `LocalSearchStats` equals `applied` (only one eval per candidate) when the operator is known to do multiple evaluations.

### Pitfall 2: `best_delta` Sign Wrong for Maximisation
**What goes wrong:** `best_delta` is negative for improvements when `ProblemSolving::Maximization` is configured.
**Why it happens:** Delta computed as `new_fitness - original_fitness` without considering optimisation direction.
**How to avoid:** Use `LocalSearchContext::is_better` to determine improvement direction, then compute `best_delta` as `improved_fitness - original_fitness` for minimization (positive = better) and `original_fitness - improved_fitness` for maximization (positive = better). The locked decision D-02 says: "positive = improvement for both Min/Max".
**Warning signs:** Tests with `ProblemSolving::Maximization` show negative `best_delta` for improved candidates.

### Pitfall 3: `on_local_search` Fires on Skipped Generations
**What goes wrong:** The hook fires even when `EveryNGenerations` strategy skips the generation (`applied == 0`).
**Why it happens:** Hook fired unconditionally after `local_search_step` instead of checking `applied > 0`.
**How to avoid:** Gate the hook with `if stats.local_search.as_ref().map(|s| s.applied).unwrap_or(0) > 0` (or track `applied` in the step context).
**Warning signs:** Observer logs show `on_local_search` with zeroed stats every N generations.

### Pitfall 4: Checkpoint Deserialization Fails for v3.0.0 Checkpoints
**What goes wrong:** Loading a v3.0.0 checkpoint (created before `local_search` field existed) panics or errors.
**Why it happens:** Missing `#[serde(default)]` on the new `Option<LocalSearchStats>` field.
**How to avoid:** Add `#[cfg_attr(feature = "serde", serde(default))]` to the `local_search` field in `GenerationStats`. Verify with a golden test that loads a v3.0.0 checkpoint fixture.
**Warning signs:** `cargo test --test golden_tests` fails on checkpoint loading.

### Pitfall 5: `GenerationStats` Construction Sites Missed
**What goes wrong:** Some code paths construct `GenerationStats` without the new `local_search` field, causing compile errors or default values that don't match expectations.
**Why it happens:** `from_fitness_values` and 4 in-repo struct literals (per CONTEXT.md D-07) must all be updated.
**How to avoid:** Search for `GenerationStats {` in the codebase and update every occurrence. Add `local_search: None` to each.
**Warning signs:** `cargo check` fails with "missing field `local_search`".

---

## Code Examples

### LocalSearchStats Definition (src/stats.rs)
```rust
// Source: Based on existing GenerationStats pattern in src/stats.rs:36-87
/// Statistics collected during a single generation's local search step.
///
/// Present as `GenerationStats.local_search: Option<LocalSearchStats>`.
/// `None` when local search is disabled; `Some(zeroed)` when configured but
/// skipped for this generation (e.g., `EveryNGenerations` off-cycle).
///
/// # Examples
///
/// ```rust
/// use genetic_algorithms::stats::LocalSearchStats;
///
/// let stats = LocalSearchStats {
///     applied: 10,
///     improved: 3,
///     improvements: 7,
///     best_delta: 0.42,
///     evaluations: 250,
///     elapsed: 15.3,
/// };
/// assert_eq!(stats.applied, 10);
/// ```
#[derive(Debug, Clone, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct LocalSearchStats {
    /// Number of offspring candidates that received local search this generation.
    #[cfg_attr(feature = "serde", serde(default))]
    pub applied: u64,
    /// Number of candidates whose fitness improved after local search.
    #[cfg_attr(feature = "serde", serde(default))]
    pub improved: u64,
    /// Total number of individual improvements across all candidates.
    /// A single candidate may improve multiple times (e.g., hill climbing steps).
    #[cfg_attr(feature = "serde", serde(default))]
    pub improvements: u64,
    /// Best fitness delta observed this generation.
    ///
    /// Always positive for improvement (regardless of minimisation/maximisation)
    /// and always finite. Measured **before** Baldwinian restore (Locked Decision 6).
    #[cfg_attr(feature = "serde", serde(default))]
    pub best_delta: f64,
    /// Total fitness function evaluations consumed by local search this generation.
    /// Includes all calls made by the operator through the provided fitness function.
    #[cfg_attr(feature = "serde", serde(default))]
    pub evaluations: u64,
    /// Wall-clock time spent in local search this generation, in milliseconds.
    #[cfg_attr(feature = "serde", serde(default))]
    pub elapsed: f64,
}
```

### GaObserver Hook Addition (src/observe/observer/mod.rs)
```rust
// Source: Based on existing GaObserver trait in src/observe/observer/mod.rs:98-159
pub trait GaObserver<U: ChromosomeT>: Send + Sync {
    // ... existing hooks (on_run_start through on_run_end) ...
    
    /// Called after local search completes for a generation, but only when
    /// at least one candidate was processed (`applied > 0`).
    ///
    /// Receives the aggregated `LocalSearchStats` for the generation.
    /// Default implementation is a no-op so existing observers compile unchanged.
    fn on_local_search(&self, _stats: &LocalSearchStats) {}
}
```

### MetricsObserver Emission (src/observe/observer/metrics_observer.rs)
```rust
// Source: Based on existing MetricsObserver in src/observe/observer/metrics_observer.rs:76-146
impl<U: ChromosomeT> GaObserver<U> for MetricsObserver {
    // ... existing hooks ...
    
    fn on_local_search(&self, stats: &LocalSearchStats) {
        metrics::counter!("ga.local_search.applied", "run_id" => self.run_id)
            .increment(stats.applied);
        metrics::counter!("ga.local_search.improved", "run_id" => self.run_id)
            .increment(stats.improved);
        metrics::counter!("ga.local_search.improvements", "run_id" => self.run_id)
            .increment(stats.improvements);
        metrics::gauge!("ga.local_search.best_delta", "run_id" => self.run_id)
            .set(stats.best_delta);
        metrics::counter!("ga.local_search.evaluations", "run_id" => self.run_id)
            .increment(stats.evaluations);
        metrics::histogram!("ga.local_search.elapsed_ms", "run_id" => self.run_id)
            .record(stats.elapsed);
    }
}
```

### TracingObserver Emission (src/observe/observer/tracing_observer.rs)
```rust
// Source: Based on existing TracingObserver in src/observe/observer/tracing_observer.rs:91-288
impl<U: ChromosomeT> GaObserver<U> for TracingObserver {
    // ... existing hooks ...
    
    fn on_local_search(&self, stats: &LocalSearchStats) {
        let guard = self.gen_span.lock().ok();
        let _entered = guard
            .as_deref()
            .and_then(|opt| opt.as_ref())
            .map(|span| span.enter());
        tracing::debug!(
            applied = stats.applied,
            improved = stats.improved,
            improvements = stats.improvements,
            best_delta = stats.best_delta,
            evaluations = stats.evaluations,
            elapsed_ms = stats.elapsed,
            "local_search_complete"
        );
    }
}
```

### RefineOffspring Stats Collection (src/engines/ga/memetic.rs)
```rust
// Source: Based on existing refine_offspring in src/engines/ga/memetic.rs:135-217
fn refine_offspring<U>(
    offspring: &mut [U],
    candidates: &[usize],
    mode: LocalSearchMode,
    operator: &dyn ChromosomeLocalSearch<U>,
    fitness_fn: &(dyn Fn(&[U::Gene]) -> f64 + Sync),
    step: StepContext,
) -> Result<(/* stats */ LocalSearchStats), GaError>
where
    U: LinearChromosome,
    U::Gene: Debug,
{
    let source: &[U] = offspring;
    let start = Instant::now();
    
    let refine = |idx: usize| -> (usize, Result<Option<U>, GaError>, u64, u64, f64) {
        let original = &source[idx];
        let mut individual = original.clone();
        let mut rng = crate::rng::make_rng_stream(step.rng_seed, step.generation as u64, idx as u64);
        let mut ctx = LocalSearchContext::new(
            &mut rng,
            step.generation,
            step.deadline,
            step.problem_solving,
        );
        if ctx.expired() {
            return (idx, Ok(None), 0, 0, 0.0);
        }
        
        // Thread-local evaluation counter
        let mut evaluations = 0u64;
        let counting_fn = |dna: &[U::Gene]| {
            evaluations += 1;
            fitness_fn(dna)
        };
        
        let original_fitness = original.fitness();
        let outcome = operator
            .improve(&mut individual, &counting_fn, &mut ctx)
            .map(|improvements| {
                debug_assert!(
                    fitness_is_current(original, &individual, fitness_fn),
                    "local search operator returned Ok but the stored fitness does not match its DNA"
                );
                let reverted = !individual.fitness().is_finite()
                    || ctx.is_better(original_fitness, individual.fitness());
                if reverted {
                    None
                } else {
                    Some(individual)
                }
            });
        
        // Compute best_delta for this candidate (if improved)
        let mut best_delta = 0.0f64;
        if let Ok(Some(ref refined)) = outcome {
            let delta = match step.problem_solving {
                ProblemSolving::Minimization | ProblemSolving::FixedFitness => {
                    original_fitness - refined.fitness()  // positive = improvement
                }
                ProblemSolving::Maximization => {
                    refined.fitness() - original_fitness  // positive = improvement
                }
            };
            if delta.is_finite() && delta > best_delta {
                best_delta = delta;
            }
        }
        
        let candidate_improvements = outcome.as_ref().ok().and_then(|o| o.as_ref()).map(|_| 1u64).unwrap_or(0);
        (idx, outcome, evaluations, candidate_improvements, best_delta)
    };

    #[cfg(all(not(target_arch = "wasm32"), feature = "parallel"))]
    let results: Vec<_> = candidates.par_iter().map(|&idx| refine(idx)).collect();
    #[cfg(any(target_arch = "wasm32", not(feature = "parallel")))]
    let results: Vec<_> = candidates.iter().map(|&idx| refine(idx)).collect();

    // Sequential reduce — deterministic aggregation
    let mut total_evaluations = 0u64;
    let mut total_improvements = 0u64;
    let mut total_improved = 0u64;
    let mut best_delta = 0.0f64;
    let mut first_error: Option<(usize, GaError)> = None;
    let mut refined: Vec<(usize, U)> = Vec::with_capacity(results.len());
    
    for (idx, outcome, evals, imps, delta) in results {
        total_evaluations += evals;
        total_improvements += imps;
        if delta > best_delta { best_delta = delta; }
        
        match outcome {
            Ok(Some(individual)) => {
                total_improved += 1;
                refined.push((idx, individual));
            }
            Ok(None) => {}
            Err(error) => {
                let earlier = match first_error {
                    Some((first, _)) => idx < first,
                    None => true,
                };
                if earlier {
                    first_error = Some((idx, error));
                }
            }
        }
    }
    
    if let Some((_, error)) = first_error {
        return Err(error);
    }

    for (idx, individual) in refined {
        match mode {
            LocalSearchMode::Lamarckian => offspring[idx] = individual,
            LocalSearchMode::Baldwinian => {
                offspring[idx].set_fitness(individual.fitness());
            }
        }
    }
    
    let elapsed = start.elapsed().as_secs_f64() * 1000.0;
    
    Ok(LocalSearchStats {
        applied: candidates.len() as u64,
        improved: total_improved,
        improvements: total_improvements,
        best_delta,
        evaluations: total_evaluations,
        elapsed,
    })
}
```

### Generation Loop Hook Firing (src/engines/ga/mod.rs)
```rust
// Source: Based on existing generation loop in src/engines/ga/mod.rs ~line 1692, 1867, 2009
// First run loop (around line 1692):
self.local_search_step(&mut offspring_buf, i, age, search_deadline)?;

// ... survivor selection ...

let mut notify_stats = stats::collect_generation_stats(i, &fitness_values, is_maximization);
// Populate optional fields (cache_hits, etc.)
// NEW: local_search stats come from local_search_step return value
notify_stats.local_search = Some(local_search_stats); // or None if LS disabled

// NEW: Fire on_local_search only when applied > 0
if let Some(ref ls) = notify_stats.local_search {
    if ls.applied > 0 {
        self.notify(|obs| obs.on_local_search(ls));
    }
}

self.notify(|obs| obs.on_generation_end(&notify_stats));
```

---

## State of the Art

| Old Approach | Current Approach | When Changed | Impact |
|--------------|------------------|--------------|--------|
| No local search statistics | `GenerationStats.local_search: Option<LocalSearchStats>` | Phase 88 (this phase) | Users can monitor memetic algorithm behavior per generation |
| No observer hook for local search | `GaObserver::on_local_search` (default no-op) | Phase 88 (this phase) | Observers can react to local search events without breaking changes |
| Fitness evaluation counting only for engine evaluations | Wrapper counts all operator-internal evaluations | Phase 88 (this phase) | Accurate evaluation budget accounting for memetic runs |
| Checkpoint incompatibility on new fields | `#[serde(default)]` + `Default` derive | v2.2.0+ pattern | Zero-migration checkpoint upgrades |

**Deprecated/outdated:**
- Manual `log!()` calls in `ga.rs` for local search (replaced by `LogObserver::on_local_search`)
- Direct `metrics::counter!` calls in engine (replaced by `MetricsObserver::on_local_search`)

---

## Assumptions Log

| # | Claim | Section | Risk if Wrong |
|---|-------|---------|---------------|
| A1 | `LocalSearchStats` derives `Default` (all fields zero) is sufficient for "zeroed" case | D-06, LSS-01 | If non-zero defaults needed later, manual `Default` impl required — low risk, reversible |
| A2 | `f64` milliseconds for `elapsed` is the right unit | D-05 | If nanosecond precision needed, search/replace across stats + observers — medium risk |
| A3 | No new dependencies needed (all crates in Cargo.toml) | Standard Stack | If a new crate is needed, violates v3.1.0 "zero new dependencies" decision — low risk, verified |
| A4 | `best_delta` computed as described matches "positive = improvement for Min/Max" | D-02, LSS-02 | If sign convention differs, observer metrics and user code break — medium risk, testable |
| A5 | Thread-local + sequential reduce in `refine_offspring` preserves determinism across thread counts | Pattern 1, D-03 | If non-deterministic, golden tests fail — high risk, but existing pattern already proven |

---

## Open Questions

1. **MetricsObserver metric naming**
   - What we know: CONTEXT.md leaves metric naming to discretion
   - What's unclear: Whether to use `ga.local_search.*` namespace or extend existing `ga.generation.*` / `ga.operator.*`
   - Recommendation: Use dedicated `ga.local_search.*` namespace for clarity and to avoid collision; matches the distinct lifecycle phase

2. **LogObserver log level**
   - What we know: Other operator hooks use `log::debug` (e.g., `on_crossover_complete`)
   - What's unclear: Whether `on_local_search` should be `info` (user-facing event) or `debug` (detailed timing)
   - Recommendation: `debug` — consistent with other operator-complete hooks; users can increase level if needed

3. **TracingObserver span vs event**
   - What we know: Other operator hooks emit TRACE events inside the generation span
   - What's unclear: Whether local search deserves its own span or just an event
   - Recommendation: Event (not span) — local search is a sub-phase of the generation, not a parallel concern; matches `selection_complete` etc. pattern

---

## Environment Availability

> Phase has no external dependencies beyond the Rust toolchain — **SKIPPED (no external dependencies identified)**

---

## Validation Architecture

### Test Framework
| Property | Value |
|----------|-------|
| Framework | Rust built-in test + Criterion (benchmarks) |
| Config file | None — `Cargo.toml` defines `[[test]]` and `[[bench]]` |
| Quick run command | `cargo test --test test_engines -- local_search` |
| Full suite command | `cargo test --features observer-tracing,observer-metrics,parallel,serde,logging` |

### Phase Requirements → Test Map
| Req ID | Behavior | Test Type | Automated Command | File Exists? |
|--------|----------|-----------|-------------------|-------------|
| LSS-01 | `GenerationStats.local_search` returns `Some/None` correctly | unit + integration | `cargo test test_local_search_stats` | ❌ Wave 0 |
| LSS-02 | `best_delta` positive for Min/Max, finite | unit | `cargo test test_best_delta_sign` | ❌ Wave 0 |
| LSS-03 | `on_local_search` fires, observers forward | integration | `cargo test test_observer_local_search` | ❌ Wave 0 |
| LSS-04 | Evaluation count includes operator-internal calls | integration | `cargo test test_evaluation_counting` | ❌ Wave 0 |
| LSS-05 | Zero overhead when LS disabled; checkpoint compat | integration + golden | `cargo test --test golden_tests` | ✅ (golden tests exist) |

### Sampling Rate
- **Per task commit:** `cargo test --test test_engines -- local_search` (fast subset)
- **Per wave merge:** `cargo test --features observer-tracing,observer-metrics,parallel,serde,logging`
- **Phase gate:** Full suite green before `/gsd-verify-work`

### Wave 0 Gaps
- [ ] `tests/engines/test_local_search_stats.rs` — covers LSS-01, LSS-02, LSS-04
- [ ] `tests/observe/test_observer_local_search.rs` — covers LSS-03
- [ ] Framework install: none — existing test infrastructure sufficient

---

## Security Domain

> Required when `security_enforcement` is enabled (absent = enabled). Omit only if explicitly `false` in config.

### Applicable ASVS Categories

| ASVS Category | Applies | Standard Control |
|---------------|---------|-----------------|
| V2 Authentication | no | — |
| V3 Session Management | no | — |
| V4 Access Control | no | — |
| V5 Input Validation | yes | `LocalSearchStats` fields validated by Rust type system; `best_delta` finiteness enforced |
| V6 Cryptography | no | — |

### Known Threat Patterns for Rust GA Library

| Pattern | STRIDE | Standard Mitigation |
|---------|--------|---------------------|
| Checkpoint deserialization of untrusted data | Tampering | `serde` with `#[serde(default)]` + validation; no arbitrary code execution |
| Fitness function panic in operator | Denial of Service | Operator panics propagate to GA run caller; no sandbox — user responsibility |

---

## Sources

### Primary (HIGH confidence)
- `src/stats.rs:36-157` — `GenerationStats` definition, `from_fitness_values`, optional field patterns with `#[serde(default)]`
- `src/observe/observer/mod.rs:98-159` — `GaObserver` trait with 13 hooks, default no-op pattern
- `src/observe/observer/composite.rs:117-204` — `CompositeObserver` fan-out implementation for all hooks
- `src/observe/observer/log.rs:58-171` — `LogObserver` hook implementations reproducing log output
- `src/observe/observer/tracing_observer.rs:91-288` — `TracingObserver` span/event emission pattern
- `src/observe/observer/metrics_observer.rs:76-146` — `MetricsObserver` gauge/histogram/counter pattern
- `src/engines/ga/memetic.rs:135-217` — `refine_offspring` parallel collect + sequential reduce pattern
- `src/engines/ga/memetic.rs:233-312` — `local_search_step` entry point, early return when LS disabled
- `src/engines/ga/stats.rs:11-16` — `collect_generation_stats` wrapper
- `src/engines/ga/mod.rs:1692, 1867, 2009, 2796, 2971, 3113` — Generation loop integration points (two run loops)
- `src/operations/local_search/context.rs:29-69` — `LocalSearchContext::is_better` for delta sign logic
- `src/configuration.rs:336-356` — `LocalSearchConfiguration` struct
- `src/traits/operators.rs:405-417` — `ChromosomeLocalSearch` trait contract

### Secondary (MEDIUM confidence)
- `tests/engines/local_search.rs` — Existing local search engine tests
- `tests/operations/test_local_search.rs` — `LocalSearchContext` and operator contract tests

### Tertiary (LOW confidence)
- None — all critical claims verified against source code

---

## Metadata

**Confidence breakdown:**
- Standard stack: HIGH — All crates verified in `Cargo.toml`, no new dependencies
- Architecture: HIGH — Patterns directly extracted from existing codebase
- Pitfalls: HIGH — Based on locked decisions in CONTEXT.md and known codebase patterns

**Research date:** 2026-12-11
**Valid until:** 2027-01-11 (30 days — stable library, low churn in stats/observer modules)