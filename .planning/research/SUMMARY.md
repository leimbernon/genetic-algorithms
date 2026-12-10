# Project Research Summary

**Project:** genetic_algorithms (Rust crate), milestone v3.1.0: f32 Support & Pluggable Local Search
**Domain:** Rust evolutionary-computation library (additive minor release on a published 42K-LOC crate)
**Researched:** 2026-12-10
**Confidence:** HIGH on integration points (read from source), MEDIUM on external-library comparisons and SA tuning defaults

## Executive Summary

v3.1.0 delivers four GitHub issues (#293 f32 genes, #294 pluggable local search, #295 local-search stats/observer, #296 permutation HC + SA with a TSP example). All four are in-crate trait and type work. **No new dependencies are needed** and none should be added. Stay on rand 0.9, metrics 0.24 and MSRV 1.81. Do not add `num-traits` or `web-time`. Adding them would leak third-party types into the public API or change `Instant` between targets, and both are semver-hostile in a minor release. The constraints are strict: additive-only, WASM-safe (gated `Instant`, combined rayon gate), observer hooks preserved, fitness stays f64.

The two tracks are independent. The **f32 track** is mostly done already. The `*Convertible` traits and `try_type!(f32)` dispatch exist. The real gaps are `RealGene` impls for `Range<f32>` / `MultiRangeGenotype<f32>` (blocking DE, Scatter, CMA-ES, PSO, EDA), a verification sweep of the remaining operators, and GP. GP is locked to f64 by the public `GpNode::evaluate(&[f64]) -> f64`, so the additive route is a new `MathNode32` primitive set that widens at the trait boundary. The **local-search track** has a strict dependency chain: extract the memetic step (currently copy-pasted in two run loops) into `engines/ga/memetic.rs`, then add the object-safe `ChromosomeLocalSearch<U>` trait, `LocalSearchContext` and a pure keyed per-call RNG. After that comes stats/observer, then permutation operators. The existing `LocalSearch` enum stays working through concrete adapters, never a blanket impl.

The main risks are silent-correctness bugs in existing local-search code that new work would inherit. `HillClimbing` is minimisation-only and ignores `ProblemSolving`. `LocalSearchConfiguration.hill_climbing` is never read. Errors are swallowed with `let _ =`. `make_rng()` is order-dependent under rayon. Constraint penalties are applied before local search, but the operator's fitness function is raw. Most of these need an explicit decision before plans are written (see **Open Decisions**). The rest is mechanical: update every observer fan-out (Composite, Log, Tracing, Metrics) when adding the hook, wire new test files into their harnesses, keep f32 engine internals in f64, and run golden tests after every f32 operator change.

## Key Findings

### Recommended Stack

Zero Cargo dependency changes. The only manifest edits are the `version = "3.1.0"` bump (first commit on the milestone branch, per CLAUDE.md), a `[[bench]] local_search` entry (`harness = false`, divan 0.1.21) and an `[[example]] tsp_local_search` entry (`required-features = ["logging"]`). Full detail: `.planning/research/STACK.md`.

**Core technologies (all existing):**
- `rand 0.9.5` / `SmallRng`: concrete RNG inside `LocalSearchContext`. It keeps the trait object-safe and reuses the crate's `make_rng()` convention. Do NOT move to 0.10, because rand types are public API.
- `std::time::Instant` (`Option<Instant>` deadline): the type compiles on wasm32. Gate only `now()` / `elapsed()` with `#[cfg(not(target_arch = "wasm32"))]`. Provide `ctx.expired()` / `deadline_passed()` so operators never write cfgs.
- Existing `*Convertible` widening pattern: the f32 path. `RealGene` keeps its f64 signature and gets new f32 impls (coherent, non-breaking).
- `rayon` (optional `parallel`): reuse the combined `all(not(wasm32), feature = "parallel")` gate with a sequential twin.
- `metrics 0.24` / `tracing 0.1` / `serde`: add a method and a `#[serde(default)]` field only.

### Expected Features

Full detail: `.planning/research/FEATURES.md` (T1-T24 table stakes, D1-D13 differentiators, A1-A12 anti-features).

**Must have (table stakes):**
- `RealGene` for `Range<f32>` / `MultiRangeGenotype<f32>`, an operator x f32 coverage matrix test, bounds-safe results, and per-engine f32 convergence tests (T1-T4)
- GP with f32 terminals through an additive route plus an example (T5, the literal origin of #293)
- Object-safe `ChromosomeLocalSearch<U>`, `Ga::with_local_search_operator`, `LocalSearchContext` (rng, generation, deadline, **problem_solving**), compatibility with the existing application strategies and Lamarckian/Baldwinian modes, and an enum adapter (T6-T13)
- Deterministic per-call RNG that is identical for any thread count (T8)
- `LocalSearchStats` on `GenerationStats`, `on_local_search`, evaluation counting for custom operators, tracing and metrics (T14-T18)
- `PermutationHillClimbing` (Swap/Insertion/TwoOpt/Mixed, First/Best) and `SimulatedAnnealing` (geometric cooling, best-so-far), validity tests, TSP example, divan bench, docs (T19-T24)

**Should have (differentiators):**
- D1: optional delta-evaluation hook for permutation LS. Without it TSP/QAP memetic is impractical beyond n~30.
- D4/D5: scale-free SA T0 calibration plus budget-derived cooling
- D2/D3: context helpers (`is_better`, `expired`) and operator-reported evaluation counts
- D6: `Mixed` defined as a VND cascade for HC and a random move type for SA
- D9: determinism for any thread count

**Defer (v3.1.x or v4+):**
- Or-opt, `sample_size` tuning and derived stat helpers (v3.1.x)
- f32 `HillClimbing` generalisation beyond what the safe downcast delivers, and MultiUnique-aware permutation LS (v3.1.x)
- Generic GP value type, f32 fitness, adaptive/meta-Lamarckian LS, LS in Island/DE/Cellular engines, standalone SA with reheating (v4+)

### Architecture Approach

Extract-then-extend. The memetic block moves verbatim into `src/engines/ga/memetic.rs`. Then `memetic::apply_local_search` is layered with the context, an indexed parallel collect plus sequential reduce (deterministic stats, no shared atomics) and per-candidate clones that remove the old DNA save/restore. The operator `Arc<dyn ChromosomeLocalSearch<U>>` lives on the `Ga` struct, never in `GaConfiguration` (it is `Clone + PartialEq + serde`, and checkpoint resume would drop it). The RNG comes from a pure `rng::make_rng_stream(seed, generation, index)` using a splitmix mixer keyed on offspring index. It never touches the global `COUNTER`. Full detail: `.planning/research/ARCHITECTURE.md`.

**Major components:**
1. `ChromosomeLocalSearch<U>` + `LocalSearchContext` (`#[non_exhaustive]`, `new(..)`) — object-safe extension point; adapters for `LocalSearch` enum, `HillClimbingConfig` and a `LegacyLocalSearch<T>` newtype
2. `engines/ga/memetic.rs` — candidate selection, parallel/sequential run, Baldwin/Lamarck merge, stats reduction; called from both run loops
3. `LocalSearchStats` + `GenerationStats.local_search: Option<_>` (`serde(default)`) + `GaObserver::on_local_search` forwarded in Composite/Log/Tracing/Metrics
4. `src/operations/local_search/{context,adapter,neighbourhood,permutation_hill_climbing,simulated_annealing}.rs` — keep `local_search.rs` as the parent file (non-`mod.rs` layout; adding `mod.rs` causes E0761). New enum variants carry small `Copy` configs.
5. Permutation operators generic over `U: LinearChromosome`, using reorder-only in-place moves (`swap`, `rotate`, `reverse`). Validity holds by construction. `OperatorCompat::is_permutation_encoding()` guards misuse at `Ga::build()`.
6. `RealGene` f32 impls via macro, plus `MathNode32` (widening `evaluate`, inherent f32 `eval_with_vars`)

### Critical Pitfalls

Full detail: `.planning/research/PITFALLS.md` (27 pitfalls).

1. **Non-deterministic per-candidate RNG** (`make_rng()` inside rayon) — use the pure keyed splitmix derivation. Test the derivation as a pure function, put determinism tests in an isolated test binary (the global seed races other tests), and add a 4-thread test.
2. **Silent local-search failures** (swallowed errors, operator set but config `None`, stale fitness after a half-applied move) — `with_local_search_operator` must `get_or_insert_with(LocalSearchConfiguration::default)`. Define precedence (user operator wins). Stop using `let _ =`. Snapshot and restore on `Err`. Guard at build time.
3. **Wrong fitness seen by LS** (constraint penalty applied before LS but `fitness_fn` is raw; LRU cache mutex contention and hash cost; surrogate counts) — decide semantics explicitly. Pass the uncached raw function. Count evaluations separately.
4. **Min/max sign bugs** (existing HC is minimise-only; SA `exp(-delta/T)` always accepts worse moves under maximisation) — put `problem_solving` in the context, use a single tested `gain()` helper, and have SA return best-so-far.
5. **Additive-API breakage and dropped hooks** — `GenerationStats` struct literals (4 in-repo sites) need `local_search: None` and a new `Default`. Add `#[serde(default)]`. `CompositeObserver` must forward the new hook. Use a blanket adapter nowhere. New enum variants must be `Copy` payloads. Add `cargo semver-checks`.
6. **f32 traps** — clamp in f64 before `as f32` and reject non-finite values. Keep CMA/PSO/EDA/DE internal state in f64. Use f32 test tolerances (`F32_TOL`, about 1e-4 relative). Add f32 impls beside f64 code so golden-test RNG order is untouched. Sanitise GP non-finite fitness.
7. **Hygiene** — the memetic block is duplicated in two run loops (extract first). New test files under `tests/<dir>/` must be declared in the harness (`test_operations.rs`, `test_engines.rs`). Avoid MSRV-1.82 APIs (`is_none_or`, `is_sorted`). Run the feature matrix (`--no-default-features`, `serde`, wasm32 check).

## Implications for Roadmap

Suggested 5 phases. Phases 1-2 (f32) are independent of 3-5 (local search) and can run in parallel with them. Every phase gate: `cargo test`, `cargo test --features serde`, `cargo clippy`, zero rustdoc warnings, `cargo check --target wasm32-unknown-unknown`, and `cargo test --test golden_tests`. The first commit on the milestone branch bumps `Cargo.toml` to 3.1.0.

### Phase 1: f32 for real-valued operators and engines (#293)
**Rationale:** Smallest, highest external value (the reporter is waiting), and independent of the local-search track. Most plumbing already exists.
**Delivers:** `RealGene` impls for `Range<f32>` and `MultiRangeGenotype<f32>` (macro), operator x gene-type coverage matrix, bounds-safety tests, f32 convergence tests for DE/Scatter/CMA-ES/PSO/EDA/Ga, checkpoint round-trip for f32, docs update (`real_gene.rs` module doc, `docs/traits.md`).
**Addresses:** T1-T4.
**Avoids:** engine internals going f32 (keep f64 state); clamp-after-cast and inf/NaN; golden-test RNG drift (add impls beside f64, run golden tests after each operator); f64 tolerances in f32 tests.

### Phase 2: GP f32 via additive `MathNode32` (#293)
**Rationale:** Literal origin of #293. The pure addition does not touch the `GpNode` trait, but a short design spike must pin scope first.
**Delivers:** `MathNode32` (`Const(f32)`, widening `evaluate`, inherent f32 `eval_with_vars`), `examples/gp_symbolic_regression_f32.rs`, tests, docs, non-finite fitness sanitisation.
**Addresses:** T5, D11.
**Avoids:** a breaking `GpNode` change, per-node allocation in a f32 default method, NaN fitness scrambling sorts.

### Phase 3: Local-search foundation (#294)
**Rationale:** Everything else in the LS track depends on this. Behaviour-preserving extraction goes first so later changes are made once, not twice.
**Delivers:** (a) extraction commit (`memetic.rs`), confirmed against existing LS and golden tests; (b) `rng::make_rng_stream` plus a `current_seed`-style accessor; (c) `ChromosomeLocalSearch`, `LocalSearchContext` (with `problem_solving`, `expired()`), concrete adapters, `Ga::with_local_search_operator`, deadline plumbing (`try_from_secs_f64` / `checked_add`, cfg-gated); (d) fixes to existing HC per the decisions below; (e) module doc fix at `src/engines/ga/mod.rs:61`.
**Addresses:** T6-T13, D2, D9.
**Avoids:** pitfalls on RNG determinism, silent no-op and swallowed errors, penalty/cache mismatch, Baldwinian restore, coherence-overlap blanket impls, deadline overflow on wasm.

### Phase 4: LS stats and observer (#295)
**Rationale:** Needs the single memetic call site and per-candidate outcomes from Phase 3.
**Delivers:** `LocalSearchStats` (plus `Default`, serde), `GenerationStats.local_search` (`serde(default)`), `impl Default for GenerationStats`, update of the 4 in-repo literals, `on_local_search` plus forwarding in Composite/Log/Tracing/Metrics, evaluation-counting wrapper, optional `ctx.count_evaluations`, a v3.0.0-checkpoint load test, and CHANGELOG/MIGRATION notes.
**Addresses:** T14-T18, D3, D10.
**Avoids:** dropped hook in `CompositeObserver`, infinities in serialised stats, shared atomics in the hot path, overhead when LS is off (benchmark with and without).

### Phase 5: Permutation local search, TSP example, benchmark (#296, #153)
**Rationale:** Consumes the context, RNG and problem_solving from Phase 3 and the stats from Phase 4. Standard patterns, but it carries the most tests.
**Delivers:** `Neighbourhood` (in-place apply and undo), `PermutationHillClimbing` (First/Best, optional `sample_size`), `SimulatedAnnealing` (calibrated T0, budget-derived cooling, best-so-far), `LocalSearch` enum variants with `Copy` payloads, `OperatorCompat::is_permutation_encoding()` build guard, optional delta-evaluation hook (structs, not enum variants), `examples/tsp_local_search` (the stack file names it `tsp_local_search`, the architecture file `tsp_memetic`; pick one), `benches/local_search` (divan), a `docs/memetic.md` rewrite, and validity/min-max/deadline tests wired into the harness.
**Addresses:** T19-T24, D1, D4-D6.
**Avoids:** SA sign errors, invalid permutations (swap whole genes, handle n<2/3), deadline overrun (poll `ctx.expired()`, cap neighbourhood), flaky retry-loop tests, un-wired test files.

### Phase Ordering Rationale

- f32 (1-2) and LS (3-5) share no files, so they can proceed in parallel. Within LS the chain is strictly 3 -> 4 -> 5. Building #296 on `make_rng()` before #294 forces a rewrite, and instrumenting stats before extraction means editing two loops.
- Extract-then-extend makes the riskiest refactor reviewable on its own.
- Decisions flagged below must be settled before Phase 3 planning, because they change the trait contract and the tests.

### Research Flags

Needs deeper research or a design spike during planning (`/gsd-plan-phase --research-phase <N>`):
- **Phase 1:** MEDIUM risk. CMA-ES/PSO/Scatter re-read state from f32-quantised genes, so convergence tolerances need empirical tuning. Consider an f64 shadow state as a follow-up.
- **Phase 2:** short design spike. Does the user need f32 evaluation (speed/memory) or only f32 constants and terminals? This decides `MathNode32` versus a parallel trait.
- **Phase 3:** needs the Open Decisions resolved first (error policy, penalty semantics, HC fixes, `problem_solving` in context).
- **Phase 4:** needs the `best_delta` sign, stats on skipped generations, and the `GenerationStats` semver call settled.

Standard patterns (skip research-phase):
- **Phase 5:** SA and neighbourhood moves are well known. Only the benchmark-driven tuning of chi0/alpha is empirical.

## Confidence Assessment

| Area | Confidence | Notes |
|------|------------|-------|
| Stack | HIGH | Verified against Cargo.toml/lock, vendored rand 0.9.5 source and the crates.io API. One MEDIUM item: that `Instant::now()` is the only panicking wasm `Instant` operation (already relied on by repo CI). |
| Features | MEDIUM | Codebase coupling and SA/argmin/ParadisEO facts are HIGH. DEAP/Jenetics/ECJ/pymoo behaviour and the exact SA chi0 are MEDIUM/LOW. |
| Architecture | HIGH (integration) / MEDIUM (compile-level) | Integration points read from source. Coherence and coercion claims were reasoned, not compiled. Spike each phase with about 10 lines first. |
| Pitfalls | HIGH | Tied to code with file and line references. A few third-party behaviours (serde_json non-finite f32 handling, rand empty-range panic) are flagged "verify". |

**Overall confidence:** HIGH for scope, ordering and stack. MEDIUM for numerical tuning (f32 engine tolerances, SA defaults).

### Gaps to Address

- **GP f32 scope and f32 engine precision floor:** settle by the Phase 2 spike and Phase 1 empirical tests.
- **SA defaults (chi0 about 0.3-0.5, alpha):** literature-range guesses only. Tune against the Phase 5 benchmark.
- **Compile-level claims** (`RealGene` coherence, adapter impls, object safety): verify with a short spike. Add `_assert_object_safe` and `Send + Sync` compile tests.
- **Semver tooling:** add `cargo semver-checks` to the milestone checklist (`GenerationStats` literals, enum variants).
- **Seeded-run portability:** `SmallRng` differs between wasm32 and native. Document it in `LocalSearchContext` rustdoc.
- **Naming and layout:** TSP example name and test file locations (`tests/operations/test_local_search.rs` versus the existing `tests/engines/local_search.rs`). Decide once.

## Open Decisions

These must be resolved (ideally during requirements definition) before Phase 3/4 plans are written. Each lists the research recommendation.

1. **`best_delta` sign convention.** Issue text says "sign follows ProblemSolving", which is ambiguous. *Recommendation:* positive means improvement for both Min and Max (computed by a single `gain()` helper), initialised to `0.0`, never infinities. Pin it with tests under both directions and in Baldwinian mode (measure before the restore).
2. **Stats on skipped generations.** When LS is configured but skipped (`EveryNGenerations`, empty buffer), is `local_search` `Some(zeroed)` or `None`? *Recommendation:* `Some(default)` whenever LS is configured (gap-free series), `None` only when LS is off. Fire `on_local_search` only when `applied > 0`.
3. **Error propagation policy.** Today errors are swallowed (`let _ =`). *Recommendation:* strict propagation (first error by index) for operators supplied through `with_local_search_operator`, and silent-skip for the legacy enum path to avoid breaking users. Always snapshot and restore on `Err`. Replace the `.expect()` on the fitness function with `GaError::ConfigurationError`. Alternative: count failures in stats instead of failing.
4. **Constraint-penalty semantics for LS.** Offspring fitness is penalised before LS, but the operator's `fitness_fn` is raw, so comparisons are apples to oranges and the penalty can be dropped. *Options:* (a) LS sees penalised fitness (engine re-applies the penalty to the operator's result), (b) run LS before the penalty block (changes existing order), (c) skip or warn when `constraint_fns` is set and document it. Research does not pick one. Decide before writing #294 tests. Also pass the uncached raw fitness function to avoid cache contention and `hash_dna` cost.
5. **Fixing legacy `HillClimbing`'s minimise-only behaviour (and unread `hill_climbing` config).** Fixing it honours `ProblemSolving::Maximization` and `LocalSearchConfiguration.hill_climbing`, which is a behaviour change for existing users. *Recommendation:* fix it in the engine path via the new context-aware adapter, keep the old `LocalSearchOperator` impl byte-for-byte for direct callers, and add an explicit CHANGELOG "fixed" entry and tests. Note that seeded results for existing memetic users will also change (RNG source moves from `make_rng()` to `ctx.rng`).
6. **`problem_solving` in `LocalSearchContext`.** Deviates from the #294 text, which lists only rng/generation/deadline. *Recommendation:* add it (both research files agree), mark the context `#[non_exhaustive]` with `new(..)`, and expose `is_better` / `expired` helpers. Without it built-ins cannot respect min/max.
7. **GP f32 scope.** *Recommendation:* additive `MathNode32` that widens at the unchanged `GpNode::evaluate(&[f64]) -> f64` boundary, with an inherent f32 `eval_with_vars`. Fitness stays f64. A fully generic GP value type is deferred to v4. Confirm with the user whether f32-native evaluation (speed/memory) is required, because that would need a parallel trait and engine generics (MEDIUM-HIGH effort).

Smaller items to settle alongside: whether to add `Default` for `GenerationStats` and accept the struct-literal break (research recommends yes, with a loud note, following the `cache_hits` precedent); whether `Probabilistic` selection keeps `make_rng()` (recommended, so seeded golden tests do not shift); and whether the context also carries the candidate index or baseline fitness (open, optional).

## Sources

### Primary (HIGH confidence)
- Repository source at v3.0.0: `src/rng.rs`, `src/engines/ga/mod.rs` (two memetic blocks, `with_local_search`, stats assembly), `src/operations/local_search.rs`, `src/traits/{real_gene,operators,operator_compat}.rs`, `src/stats.rs`, `src/observe/observer/*`, `src/engines/gp/{node,primitives}.rs`, `src/engines/{cma,de,pso,scatter,eda}/engine.rs`, `Cargo.toml`/`Cargo.lock`, CI workflows (`wasm-check.yml`, `feature-matrix.yml`)
- Vendored rand 0.9.5 source and the crates.io API (versions fetched 2026-12-10)
- GitHub issues #293-#296 (`gh issue view`)
- argmin `ArgminFloat` and `SimulatedAnnealing` docs; ParadisEO `moSA.h` and cooling-schedule source; OR-Tools routing options; moptipy temperature schedules

### Secondary (MEDIUM confidence)
- jMetal operators docs; memeticga (VNS memetic GA); Krasnogor and Smith memetic taxonomy; Ong and Keane meta-Lamarckian; Lamarckian/Baldwinian guidance (arXiv 1112.4323)
- SA initial-temperature literature (Ben-Ameur 2004); TSP local-search notes (Stuetzle slides, Babin et al.)

### Tertiary (LOW confidence, needs validation)
- Jenetics/ECJ/pymoo having no first-class memetic hook; ECJ per-thread RNG reproducibility; exact SA chi0 for a memetic loop; `serde_json` non-finite f32 handling and `rand` empty-range panic (flagged "verify")

Detailed files: `.planning/research/STACK.md`, `FEATURES.md`, `ARCHITECTURE.md`, `PITFALLS.md`.

---
*Research completed: 2026-12-10*
*Ready for roadmap: yes (after Open Decisions 1-7 are settled or explicitly deferred to phase planning)*
