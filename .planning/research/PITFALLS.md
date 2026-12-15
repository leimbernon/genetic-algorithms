# Domain Pitfalls

**Domain:** Adding f32 genes, pluggable local search, local-search stats and permutation local search to an existing, published Rust GA library (`genetic_algorithms` v3.0.0 to v3.1.0, additive-only, WASM-safe, observer-preserving)
**Researched:** 2026-12-10
**Overall confidence:** HIGH for findings tied to code I read (file and line cited). MEDIUM where marked "verify" (third-party crate behaviour recalled from knowledge, not re-tested).

Phase labels used below (the roadmap may rename them): **P-F32** (#293), **P-LS-TRAIT** (#294), **P-LS-STATS** (#295), **P-LS-PERM** (#296).

---

## Findings About the Existing Code That Shape Every Pitfall

These were verified by reading the repo. They are the root causes of the "integration" pitfalls below.

1. **`rng.rs` is process-global, not thread-local.** `SEED: AtomicI64` and `COUNTER: AtomicU64` are statics, and the module doc says "thread-local". `make_rng()` does `COUNTER.fetch_add`, so the stream a caller gets depends on call order. Under rayon that order is racy. There is no public accessor for the current seed. The existing determinism test (`tests/test_rng.rs::make_rng_with_seed_is_deterministic`) is `#[ignore]` because of this global state.
2. **`set_seed` silently disables seeding for seeds >= 2^63.** It stores `s as i64`, and negative means "no seed".
3. **The local-search block is duplicated.** One copy is in `run_with_callback` (`src/engines/ga/mod.rs` ~L1636) and one in `run_lexicase_with_callback` (~L2875). `on_generation_end` is also called from two places (~L2056, ~L3295). Any change must be made twice.
4. **The engine discards local-search errors.** The call is `let _ = search_method.improve(...)`. A misconfigured operator is a silent no-op.
5. **Local search runs after the constraint penalty is added to offspring fitness (~L1628) and before the merge.** The `fitness_fn` handed to the operator returns the raw, unpenalised fitness.
6. **The existing `HillClimbing` is minimisation-only.** It hardcodes `new_fitness < current_fitness` and ignores `ProblemSolving`. It also uses `make_rng()` per call, and it uses an `unsafe` pointer cast after an `Any` downcast to `Range<f64>`.
7. **`GenerationStats` is a plain `pub struct`.** It has all-public fields, no `#[non_exhaustive]` and no `Default`. It is constructed with struct literals in 4 places in the repo: `src/stats.rs` (x2), `engines/permutate/engine.rs:118`, `engines/hill_climb/engine.rs:147`, and `tests/observe/visualization/test_visualization.rs:16,35`. Downstream users can do the same.
8. **`LocalSearchConfiguration` is a plain pub-field struct.** `LocalSearch` is a `Copy + PartialEq + serde` enum with no `#[non_exhaustive]`. `factory_with_config(op, HillClimbingConfig) -> HillClimbingConfig` has a signature that cannot express a second variant.
9. **`GpNode::evaluate(&self, args: &[f64]) -> f64` hardwires f64.** `Node<MathNode>::eval_with_vars(&[f64])`, `MathNode::Const(f64)` and `GpChromosome` fitness plumbing all follow from it.
10. **f32 is already half-wired.** `GaussianConvertible` has an f32 impl, and `ValueMutable for Range<f32>` exists. `RealGene` is implemented only for `Range<f64>` and `MultiRangeGenotype<f64>`. Existing `HillClimbing` rejects `Range<f32>`.
11. **Observer fan-out is explicit.** `CompositeObserver` re-implements every hook by hand (`observe/observer/composite.rs`).
12. **Golden tests exist** (`tests/golden/*.txt`, run with `--seed 42`). They pin the exact RNG consumption sequence of 4 examples.
13. **Tests under `tests/<dir>/` only run if a harness file declares them** (`tests/test_operations.rs`, `tests/test_engines.rs` use `mod ...;`).
14. **MSRV is 1.81.** `Option::is_none_or` and `slice::is_sorted` are 1.82, so avoid them.
15. **CI feature matrix includes `--no-default-features`** (no rayon) and a wasm32 check.

---

## Critical Pitfalls

Mistakes that cause rewrites, semver breaks or silently wrong science.

### Pitfall 1: Per-candidate RNG derived from `make_rng()` (non-deterministic under rayon)
**Phase:** P-LS-TRAIT
**What goes wrong:** The easy implementation is `let mut rng = crate::rng::make_rng();` inside the `par_iter_mut` closure, which is what the existing `HillClimbing` does. `COUNTER.fetch_add` order then depends on thread scheduling. The issue's acceptance criterion (two seeded runs give identical results with `RAYON_NUM_THREADS=1`) may pass by luck at 1 thread and then fail at 2 or more.
**Why it happens:** The `make_rng` docs promise a "unique but reproducible stream per call site", but that only holds when call order is deterministic.
**Consequences:**
- Seeded memetic runs diverge between machines or thread counts.
- Flaky determinism tests.
- Users cannot reproduce bug reports.
**Prevention:**
- Add `pub(crate) fn current_seed() -> Option<u64>` to `rng.rs`.
- Derive each call's RNG as `SmallRng::seed_from_u64(splitmix64_mix(seed, generation as u64, cand_pos as u64))`. Key it on the candidate's stable position in the `candidates` Vec. Never key on `rayon::current_thread_index()`, and never consume `COUNTER`.
- Use a real mixer (splitmix64 or a 3-way hash), not `seed + gen + idx`. Additive derivation collides: (gen=1, idx=0) equals (gen=0, idx=1).
- When unseeded (`current_seed() == None`), use `SmallRng::from_os_rng()`.
- The determinism guarantee must say it excludes runs where `deadline` actually fires, because timing is non-deterministic.
- Keep the 1-thread acceptance test, and add a 4-thread test (`rayon::ThreadPoolBuilder::new().num_threads(4).build()?.install(...)`) asserting identical results. This is achievable for local search only if the offspring order feeding it is deterministic. See Pitfall 15 for why a whole-run 4-thread equality test is not.
**Detection:** The test passes at `RAYON_NUM_THREADS=1` but fails at 4. Two runs differ only when the local-search stochastic operator is on.

### Pitfall 2: Seeded-determinism tests race on the global seed and flake the whole suite
**Phase:** P-LS-TRAIT, P-LS-PERM
**What goes wrong:** `set_seed` mutates process-wide statics. `cargo test` runs tests in parallel threads within one binary. A new test that calls `set_seed(Some(..))` shifts `COUNTER` under every other test in the same binary that calls `make_rng()`. Both the new test and unrelated ones become flaky. The repo's own answer was `#[ignore]`, which means the test never runs in CI.
**Prevention:**
- Put the determinism test in its own integration-test binary (a new top-level `tests/test_local_search_determinism.rs`) so it shares no process with other tests.
- Alternatively, guard it with a `static LOCK: Mutex<()>` taken by every test in the file that touches the seed.
- Prefer testing the derivation function directly, as a pure function `derive_ls_rng(seed, gen, pos)`. It needs no global state.
- Do not mark the determinism test `#[ignore]`. CI would never run it.
- Existing tests that call `set_seed(Some(..))` (`test_list.rs`, `test_multi_range.rs`) already have this hazard. Don't add to it.
**Detection:** Intermittent failures in tests that don't mention local search. Failures vanish with `--test-threads=1`.

### Pitfall 3: Adding a field to `GenerationStats` (and to `LocalSearchConfiguration`) breaks downstream struct literals
**Phase:** P-LS-STATS (and P-LS-PERM for `LocalSearchConfiguration`)
**What goes wrong:** `local_search: Option<LocalSearchStats>` added to `GenerationStats` is a compile error for any user crate that builds `GenerationStats { .. }` without `..` (the repo's own `test_visualization.rs` does). The same applies to adding `permutation_hill_climbing: ..` or `annealing: ..` fields to `LocalSearchConfiguration` next to `hill_climbing`.
**Why it happens:** Both types have all-public fields and no `#[non_exhaustive]`. Making them `#[non_exhaustive]` now is itself a breaking change.
**Consequences:** It violates the "no breaking changes" constraint in a minor release. There is precedent: `cache_hits` and `true_fitness_calls` were added the same way.
**Prevention:**
- Decide explicitly, and record it in PROJECT.md Key Decisions. Recommended: accept the precedent for `GenerationStats` (struct literals of a stats output type are rare). Add `impl Default for GenerationStats`, so users can write `..Default::default()` from 3.1 on. Add a loud `CHANGELOG` / `MIGRATION.md` note. Update every in-repo literal (4 places above) in the same commit.
- For `LocalSearchConfiguration`, do not add one field per new operator. Make the new variants carry their own config: `LocalSearch::PermutationHillClimbing(PermutationHcConfig)` and `LocalSearch::SimulatedAnnealing(SaConfig)`. This avoids touching the struct, and the struct is already `Clone, PartialEq`, not `Copy`.
- Add `cargo semver-checks check-release` to CI or the milestone checklist. It would catch both cases mechanically.
- Serde: every new `GenerationStats` field needs `#[cfg_attr(feature = "serde", serde(default))]`, like its neighbours, so old checkpoints deserialize.
**Detection:** `cargo test` fails first in `tests/observe/visualization`. `cargo semver-checks` reports `constructible_struct_adds_field`.

### Pitfall 4: New `LocalSearch` enum variants are not Copy-safe, not serde-safe and break `factory_with_config`
**Phase:** P-LS-PERM
**What goes wrong:**
- `LocalSearch` derives `Copy, PartialEq` and serde. A variant that carries a `Vec`, `Arc`, `String` or `f64` inside a type that must be `Eq`/`Hash` will break the derive, or break the `Copy` that `search_method = ls_config.method` relies on in the engine.
- `factory_with_config(op: LocalSearch, config: HillClimbingConfig) -> HillClimbingConfig` can't return anything meaningful for the new variants. Extending it to `match op { .. }` forces a panic arm or a signature change.
- User code with an exhaustive `match` on `LocalSearch` breaks. The project policy accepts "new enum variants", but call it out.
**Prevention:**
- Keep variant payloads small `Copy` structs (`usize`, `f64`, `Option<usize>`, fieldless enums for `neighbourhood` and `acceptance`).
- Leave `factory_with_config` untouched. Add a new `factory_permutation(...)` or `impl From<PermutationHillClimbingConfig> for LocalSearch`.
- Add `#[non_exhaustive]` to the new config structs and the new enums (`Neighbourhood`, `Acceptance`) from day one. They are new types, so this is free.
**Detection:** `cargo build` errors in `configuration.rs` Default or in the `LocalSearchOperator for LocalSearch` match.

### Pitfall 5: Operator set but nothing happens (config precedence and silent error swallowing)
**Phase:** P-LS-TRAIT, P-LS-PERM
**What goes wrong:**
- The engine only enters the local-search block under `if let Some(ls_config) = self.configuration.local_search_configuration`. `with_local_search_operator(op)` that only stores `self.local_search_op = Some(op)` and leaves the config `None` is a silent no-op. This is the same trap in reverse if both `with_local_search(enum)` and `with_local_search_operator(arc)` are set and precedence is undefined.
- `let _ = search_method.improve(..)` swallows `Err`. `HillClimbing` on a non-`Range<f64>` chromosome returns `Err(LocalSearchError)` every call, and the run looks fine with a pointless memetic phase. The new permutation variants applied to a `RangeChromosome` have the same problem.
**Prevention:**
- `with_local_search_operator` must `get_or_insert_with(LocalSearchConfiguration::default)`, exactly as `with_local_search` does at `mod.rs:1234`.
- Define precedence in the doc and in a test: user operator wins over the enum `method`.
- Put the `Arc<dyn ChromosomeLocalSearch<U>>` on the `Ga` struct, not in `GaConfiguration`. `GaConfiguration` is `Clone + PartialEq` with serde and cannot hold a trait object.
- Do not keep `let _ =`. Aggregate errors per generation: count them and keep the first one. Emit it via `log_warn!(target: "ga_events", ..)` and the observer, or fail the run with `GaError::LocalSearchError`. Choose and document one.
- Validate compatibility at `Ga::build()`. The `OperatorCompat` mechanism exists (`valid_crossovers` / `valid_mutations`). Extend it, additively with a default `None`, with a `valid_local_searches()` so `PermutationHillClimbing` on `Range` fails at build, not silently at generation 1.
**Detection:** A memetic run has identical results to a non-memetic run with the same seed. `applied > 0` but `improvements == 0` forever.

### Pitfall 6: Local search uses a different fitness than the engine selected on (constraint penalty, cache, surrogate)
**Phase:** P-LS-TRAIT
**What goes wrong:**
- Offspring fitness has the constraint penalty added (`c.set_fitness(c.fitness() + coeff * total_viol)`) before local search runs. The operator compares `fitness_fn(neighbour)` (unpenalised) against `individual.fitness()` (penalised). The comparison is apples to oranges, so moves get accepted or rejected wrongly. When the operator then `set_fitness(raw)`, the penalty is erased, so infeasible individuals look feasible to survivor selection.
- `self.fitness_fn` may be wrapped by the LRU cache (`wrap_with_cache`, `Arc<Mutex<..>>`). Thousands of local-search evaluations then serialise on one mutex under rayon, evict useful entries, and inflate `cache_hits` / `cache_misses` in the same generation's stats. `hash_dna` allocates a `String` per gene via `format!("{:?}")`, which is very slow in a hot loop.
- The surrogate path (`true_fitness_calls`) likewise would not count local-search evaluations.
**Prevention:**
- Decide and document which fitness local search sees. Recommended: give the operator the same effective objective the engine uses. At minimum, in the penalty case, re-apply the penalty to the operator's result in the engine (the engine knows the violation), or skip local search when a constraint config is active and say so.
- Pass the raw, uncached fitness function to local search (the unwrapped `Arc` captured before `wrap_with_cache`), and count its evaluations separately in `LocalSearchStats.evaluations`.
- Add a test: constraint penalty plus local search, asserting an infeasible individual stays worse than a feasible one after local search.
**Detection:** `cache_misses` jumps by a large multiple when local search is enabled. The best individual violates constraints.

### Pitfall 7: Operator mutates DNA but leaves fitness stale ("the engine does not re-evaluate")
**Phase:** P-LS-TRAIT, P-LS-PERM
**What goes wrong:** The contract says the operator sets fitness and the engine never re-evaluates. An operator that moves genes through `dna_mut()` and returns `Ok(n)` without `set_fitness` leaves DNA and fitness inconsistent. Selection then runs on lies. In Lamarckian mode this is permanent.
**Why it happens:** User operators are written against the trait doc, and the failure is invisible. A half-finished neighbour (error mid-move) is also left in the individual.
**Prevention:**
- Work on a scratch copy and commit only on accept. Never leave the individual in a trial state, because `?` on an error path would otherwise return with a mutated DNA.
- On `Err`, the engine snapshots (DNA, fitness) before the call and restores on `Err`. This costs one clone per candidate, which the parallel path already pays.
- Ship a public test helper, or at least a documented recipe, `assert_fitness_consistent(&individual, &fitness_fn)`. In the engine under `#[cfg(debug_assertions)]`, re-evaluate once per candidate and `debug_assert!` equality within a tolerance.
- Doc comment: "if you return `Ok(0)` you must leave DNA and fitness unchanged".
**Detection:** The debug assertion fires. `best_fitness` in stats disagrees with `fitness_fn(best.dna())`.

### Pitfall 8: Baldwinian restore bugs
**Phase:** P-LS-TRAIT
**What goes wrong:**
- Restore must happen on every path, including `Err` and deadline-skipped candidates. Today the restore loop runs for all candidates, but with a snapshot-on-Err design (Pitfall 7) it is easy to restore DNA and also clobber the improved fitness, or to keep the improved fitness on a candidate whose DNA was rolled back.
- `set_dna` on types with derived state (`Range` with `strategy_params` for self-adaptive mutation, `ListChromosome`, GP) may not reset that state. Local search that changed `strategy_params` leaks into a "restored" individual.
- Order matters: `set_dna` first, then `set_fitness`. A `set_dna` that resets fitness to default (some chromosome types do) will lose the improved fitness if the order is reversed.
- For the stats: Baldwinian `improved` and `best_delta` must be computed from the improved fitness, not from the post-restore DNA re-evaluated.
**Prevention:**
- Capture `(orig_dna, orig_fitness, orig_strategy_params)` before, `improved_fitness` after, then restore. Prefer cloning the whole chromosome (`let original = individual.clone()`) and restoring all but fitness.
- Tests per mode, for each chromosome type used in tests (`Range<f64>`, `UniqueChromosome<i32>`): after Baldwinian, `dna == original_dna`, `fitness == improved_fitness`, and `fitness_fn(dna)` may legitimately differ.
- Test that Lamarckian keeps `fitness == fitness_fn(dna)`, and that Baldwinian restore holds when the operator returned `Err`.
**Detection:** Baldwinian population drifts toward the local-search genotype (DNA mutated). Or fitness resets to 0.0 after restore.

### Pitfall 9: New `on_local_search` hook silently dropped by `CompositeObserver` (and its siblings)
**Phase:** P-LS-STATS
**What goes wrong:** A default no-op method on `GaObserver` compiles everywhere. `CompositeObserver` implements each hook explicitly to fan out. A hook added to the trait but not to `composite.rs` is silently swallowed whenever users compose observers. `AllObserver`, `LogObserver`, `TracingObserver` and `MetricsObserver` have the same shape.
**Prevention:**
- Add the hook to the base `GaObserver<U>` trait, not to a sub-trait (Island/NSGA-II sub-traits exist). Otherwise `Ga` cannot call it through `Arc<dyn GaObserver<U>>`.
- Update, in one change: `composite.rs` (forward to all children), `log.rs` (emit), `tracing_observer.rs` (`tracing::event!` with a literal target), `metrics_observer.rs` (see Pitfall 17).
- Test with a recording observer wrapped in a `CompositeObserver`, asserting it receives the call. The test must fail if the forward is missing.
- Hook arguments should be borrowed, e.g. `on_local_search(&self, generation: usize, stats: &LocalSearchStats)`, so there is no allocation.
**Detection:** The recording observer sees `on_local_search` when attached directly but not through `CompositeObserver`.

### Pitfall 10: `Instant` / deadline on wasm32 and `Duration` overflow
**Phase:** P-LS-TRAIT, P-LS-STATS
**What goes wrong:**
- The deadline is `start_time + max_duration_secs`. `Duration::from_secs_f64` panics on negative, NaN or overflowing input. `Instant + Duration` panics on overflow. Users do pass huge or `f64::INFINITY` "no limit" values.
- `Instant::now()` panics at runtime on `wasm32-unknown-unknown` (the type compiles). `start_time` itself is already `#[cfg(not(wasm))]`-gated in `run`. Any new unconditional `Instant::now()` for `elapsed` (stats) or per-call deadline checks will compile and then panic in a browser.
- A `LocalSearchContext::deadline: Option<Instant>` is fine as a type on wasm, but it must always be `None` there.
**Prevention:**
- Compute: `deadline = Duration::try_from_secs_f64(secs).ok().and_then(|d| start.checked_add(d))`. Both are MSRV-safe (1.66 and older).
- Put every `Instant::now()` for local search behind `#[cfg(not(target_arch = "wasm32"))]`. Provide `LocalSearchContext::expired(&self) -> bool`, gated internally, returning `false` on wasm. Operators call it instead of touching `Instant`.
- Avoid `Instant::now()` entirely when `deadline` is `None` and no observer or stats consumer needs the time. `elapsed` is `Duration::ZERO` on wasm.
- Run `cargo check --target wasm32-unknown-unknown` and also with `--no-default-features`.
**Detection:** `wasm-check.yml` fails, or the wasm smoke test panics with "time not implemented on this platform".

### Pitfall 11: Deadline overrun (check only between calls)
**Phase:** P-LS-TRAIT, P-LS-PERM
**What goes wrong:**
- The engine checks the deadline before starting each call (per the issue), but one call can still run for a whole generation. A permutation `BestImprovement` over a full swap neighbourhood of `n = 200` is about 20k full evaluations per pass.
- The existing time-limit check runs only at generation end, so the engine can overshoot by one generation even without local search. Local search makes the overshoot longer.
- Under rayon, a task that has already started does not stop. N threads can each overrun.
- The built-in operators must poll `ctx.expired()` themselves, inside their iteration loops. Poll every K evaluations, not on every one, to keep `Instant::now()` off the hot path.
**Prevention:**
- Engine: skip candidates when `ctx.deadline` has passed. In the parallel closure the check must be inside the closure per candidate, not once before `par_iter`.
- Built-ins: poll in the inner loop (every 16 to 64 evaluations). Always return the best state found so far, never an `Err`, on expiry.
- Bound the neighbourhood: `BestImprovement` takes a `sample_size` cap (as the issue says). Default it to something finite for `n` above about 50.
- Document that the guarantee is "no new call starts after the deadline", and that a user operator must poll `ctx.expired()` for tighter bounds.
- Test with a deliberately slow operator (sleep 50 ms) and a 100 ms deadline. Assert total wall time is below a generous bound and that skipped candidates are counted.
**Detection:** `max_duration_secs` runs overshoot by seconds when the memetic mode is on.

---

## Moderate Pitfalls

### Pitfall 12: f32 bounds, rounding and conversion through f64
**Phase:** P-F32
**What goes wrong:**
- Most real-valued operators compute in f64 and convert back with `as f32` (`GaussianConvertible::from_f64`). This is safe at the bounds as long as the f64 value was clamped to `[lo as f64, hi as f64]` first. `lo`/`hi` are exact f32 values, and round-to-nearest is monotone, so the result stays within `[lo, hi]`. The bug is any path that clamps after the cast, or that clamps against f64 bounds that did not originate from the f32 gene's own bounds (e.g. a user-supplied `0.1_f64` config constant against f32 genes). `0.1_f64 as f32` is not equal to `0.1_f32 as f64`, so the value can land outside an f64-expressed bound.
- `f64 as f32` overflows to infinity (it does not saturate), and NaN passes straight through. CMA-ES, DE with large `F`, Cauchy and Levy mutations can produce huge f64 values. Clamp before the cast, and reject non-finite values.
- The `rand` ranges: `random_range(lo..hi)` panics on an empty range (`lo == hi`) or NaN bounds. Fixed genes (`lo == hi`) occur in practice. Do not copy f64 sampling code that uses `random_range(f64::EPSILON..1.0)` and swap in `f32::EPSILON` for Box-Muller. A tiny `u1` makes `ln(u1)` very large in f32.
- `real_value()` followed by `with_real_value()` is an exact round-trip for f32. Test it.
**Prevention:**
- A single conversion helper that does `clamp` in f64, then `as f32`, then `debug_assert!(lo <= v && v <= hi && v.is_finite())`. Use it everywhere.
- A property-style test per operator, run on `Range<f32>` and `MultiRange<f32>`: 1,000 iterations, assert every gene is finite and within bounds, including bounds like `(-0.0, 1e-30)`, `(f32::MIN/2, f32::MAX/2)` and a degenerate `(c, c)`.
- Use this MSRV-safe style for any new helper, and avoid `is_none_or`.
**Detection:** Gene values outside `[lo, hi]` by 1 ulp. `inf` or `NaN` appearing in `dna()` after an operator.

### Pitfall 13: Do not make engine internals f32 (CMA-ES, PSO, EDA, DE control parameters)
**Phase:** P-F32
**What goes wrong:** A mechanical "generify everything to `T: Float`" turns the CMA-ES covariance matrix, eigen-decomposition, step-size sigma, PSO velocities and EDA Gaussian parameters into f32. CMA-ES in f32 loses positive-definiteness quickly, and NaNs appear in the covariance. JADE/L-SHADE adaptation memory degrades too.
**Prevention:**
- The `RealGene` contract already says: gene values go through `f64`. Keep it. Implement `RealGene for Range<f32>` and `MultiRangeGenotype<f32>` only, convert at the engine boundary, and keep all internal state f64. State this explicitly in STACK.md and the phase plan.
- Fitness stays f64 (project decision). Never introduce an f32 fitness path.
- Reuse the existing `RealGene::bounds() -> Option<(f64, f64)>` contract. Return exact `lo as f64`/`hi as f64` for f32.
**Detection:** CMA-ES convergence tests on f32 stall at about 1e-6, or panic in the eigen routine.

### Pitfall 14: f32 numerical tolerances break convergence assertions and stopping criteria
**Phase:** P-F32
**What goes wrong:**
- Tests copied from f64 versions (`< 1e-10`, `FixedFitness` target 0.0 with tiny thresholds, `convergence_threshold`) will never be satisfied. f32 has about 7 significant digits, so a sphere sum near 1e-7 is the floor.
- Summing many f32 gene values in a user fitness function accumulates error. If the example sums in f32 and widens at the end, the result is noisy. Widen to f64 before accumulating, and document that.
- Stagnation detection (`best_fitness_so_far` compared with `==` or tiny epsilon) behaves differently because f32-quantised genes revisit identical fitness values more often.
**Prevention:**
- f32 test thresholds are about 1e-4 relative (state it per test). Name them `F32_TOL`.
- Examples and docs: show widening to f64 inside the fitness function.
- Do not change existing f64 numerics or defaults, to stay non-breaking.
**Detection:** f32 convergence tests fail only at the strict tolerance, with a fitness of about 1e-7.

### Pitfall 15: Generification changes RNG consumption and breaks golden tests
**Phase:** P-F32
**What goes wrong:** Rewriting `Range<f64>` operators generically can change the number or order of RNG draws, for example by sampling an f32 and widening, or by changing `random_range` type. The four `tests/golden/*.txt` expectations (`rastrigin`, `nsga2_zdt1`, `cma_es_rastrigin`, `pso_rastrigin`, all `--seed 42`) then fail. They run an example via `cargo run --release`, so the failure shows up late and looks unrelated.
**Prevention:**
- Add f32 as new impls or monomorphisations next to the f64 code, rather than rewriting f64 code paths.
- Run `cargo test --test golden_tests` after every operator touched in the phase, not only at the end.
- If a golden value must change, do it deliberately: regenerate, review the diff, and record the reason in the commit.
- Related: `set_seed` plus rayon is deterministic only with `RAYON_NUM_THREADS=1` (the rastrigin example pins this). Don't write f32 tests asserting equality of full-run outputs at more than 1 thread.
**Detection:** `golden_tests.rs` failures after a "pure refactor".

### Pitfall 16: GP f32 is a trait-level problem, not a type alias
**Phase:** P-F32 (needs phase research)
**What goes wrong:**
- `GpNode::evaluate(&self, args: &[f64]) -> f64` is the public trait. Changing it to a generic or associated type is a breaking change for every downstream `impl GpNode`. Associated-type defaults are unstable, so `type Value = f64` cannot be added non-breakingly. A blanket `impl<N: GpNode> NewTrait for N` conflicts (coherence) with a user impl of the new trait for the same type.
- A default method `evaluate_f32(&self, &[f32]) -> f32` that converts to a `Vec<f64>`, calls `evaluate`, then converts back, allocates per node and is slow in GP's hottest loop.
- f32 overflows to inf and NaN far sooner than f64 (max 3.4e38). A `Mul` chain in a deep tree is enough. NaN fitness then reaches survivor and selection code that sorts with `partial_cmp(..).unwrap_or(Equal)`, which silently scrambles order, and `is_better` (`candidate < current`) is false for NaN.
- `ProtectedDiv`'s `1e-10` threshold is fine for f32, but note that denominators below about 1e-7 give giant quotients.
**Prevention:**
- Preferred non-breaking design: keep `GpNode` as is. Add f32-native primitive set(s) (for example `MathNodeF32` with `Const(f32)` and `Var(usize)`) that implement the existing trait with a widening `evaluate`, plus an inherent f32-native `eval_with_vars_f32(&[f32]) -> f32` for fitness functions. Note the honest limit: the engine boundary stays f64.
- Alternatively introduce a new `GpScalar`-generic trait and engine entry point alongside the old one. Pick one in the phase's research step before planning, since it determines the API.
- Sanitise GP fitness before it reaches the engine: map non-finite results to the worst finite value for the problem direction. Test with a tree designed to overflow.
- Do not make `GpChromosome<N>` generic over the scalar type. It is already parameterised by `N`.
**Detection:** `Const(f32)` users still have to cast in `evaluate`. GP f32 runs return `NaN` best fitness.

### Pitfall 17: Serde of f32 and checkpoints
**Phase:** P-F32, P-LS-STATS
**What goes wrong:**
- `serde_json` writes non-finite floats as `null`, and deserialising `null` into `f32` or `f64` fails. A `best_delta` initialised to `f64::NEG_INFINITY` ("max so far") and never updated, because there were no improvements, makes the checkpoint unloadable. The same applies to any new stat.
- Do not route f32 through f64 for serialisation (`value as f64` into a `Serialize` impl). `0.1_f32` then serialises as `0.10000000149011612`. Derive on the f32 field directly.
- (Verify) Deserialising an f64-written checkpoint into f32 genes is accepted silently and lossy, and overflow may give inf rather than an error. Add a round-trip test: `Range<f32>` to JSON to `Range<f32>`, bit-equal, including `f32::MIN_POSITIVE` and `-0.0`.
- `LocalSearchStats` contains `Duration` (serde supports it natively) and is nested in `Option`, so it needs `serde(default)` on the `GenerationStats` field (Pitfall 3).
**Prevention:**
- Initialise `best_delta` to `0.0` ("no gain"). Never store infinities in stats.
- Checkpoint round-trip tests for f32 genes and for stats with `local_search: Some(..)` and `None`.
- Test loading a checkpoint JSON captured from v3.0.0 (no `local_search` key) into v3.1.0.
**Detection:** `serde_json::from_str` error "invalid type: null, expected f64" when loading a checkpoint.

### Pitfall 18: Simulated annealing sign errors (minimise vs maximise) and `FixedFitness`
**Phase:** P-LS-PERM
**What goes wrong:**
- The classic bug: `accept if exp(-(new - cur)/T) > u` is correct only for minimisation. Under maximisation, a worse move has `new < cur`, so `delta < 0` and `exp(-delta/T) > 1` always accepts. SA then does a random walk uphill-hostile.
- `LocalSearchContext` as written in the issue carries no `ProblemSolving`. Built-ins cannot tell the direction unless the user passes it twice (operator config and GA config), which mismatches. The existing `HillClimbing` already has this bug (Findings 6).
- `FixedFitness` mode (a target value, treated as minimisation-like in `generation.rs`) has to map to a direction too.
- `exp(-delta / T)` with `T` tending to 0 gives `0/0` or `-inf`. NaN fitness from the user fn gives NaN comparisons that always reject, so the search can stall without an error.
- SA returns the final state, which can be worse than the starting point. This conflicts with "never worse" if tests only exercise hill climbing.
**Prevention:**
- Add `problem_solving: ProblemSolving` to `LocalSearchContext`. Mark the struct `#[non_exhaustive]` (it is a new type, so free), so later fields are additive.
- One helper, used by all operators and tested exhaustively: `fn gain(cur: f64, cand: f64, ps) -> f64` returning positive when `cand` is better. Hill climbing accepts `gain > 0`. SA computes `loss = -gain` and accepts when `loss <= 0 || u < (-loss / T).exp()`.
- SA tracks the best state seen and returns it (restoring the best, not the last). Document "SA never returns worse than input".
- Config validation: `initial_temperature > 0`, `0 < cooling_rate < 1`, finite. Clamp `T` to a minimum, such as `f64::MIN_POSITIVE`, before dividing.
- Reject, and count as non-improving, any candidate with non-finite fitness.
- Tests: the same permutation problem solved as min and as max (negated objective) must give mirrored results. Run with `Minimization`, `Maximization` and `FixedFitness`.
- Fix or flag the existing `HillClimbing` minimise-only behaviour. Changing it is a behaviour change for maximisation users, so note it in the CHANGELOG. Whether to change it is a roadmap decision.
**Detection:** Under `Maximization`, SA or HC result fitness decreases. `improved == 0` always on max problems.

### Pitfall 19: Permutation validity (identity lives in `id`, not `value`)
**Phase:** P-LS-PERM
**What goes wrong:**
- `UniqueGenotype<T> { id: i32, value: T }`. Permutation uniqueness is tracked via gene ids, as the recent order-crossover fix validates. A move that swaps only `.value` fields while leaving `.id` in place, or that clones one gene over another, breaks the permutation. Move whole genes: `dna_mut().swap(i, j)`, `reverse()` on a sub-slice, `rotate_left/right`.
- `random_range(0..n)` panics when `n == 0`. `swap` needs `n >= 2`, `2-opt` needs `n >= 3` (otherwise i/j distinct logic loops forever), `insertion` needs `n >= 2`. Sampling `j` until `j != i` can spin on `n == 1`. Sample from `0..n-1` and shift.
- 2-opt (segment reversal) on a circular tour: reversing `(i, j)` and `(j+1.., i-1)` are equivalent. This is harmless for correctness but means the neighbourhood is double-counted. Do not rely on it for the neighbourhood size.
- `MultiUniqueChromosome` has multiple permutation groups. The new operators target `UniqueChromosome` only (issue scope). Fail at build via compat (Pitfall 5), and do not run swaps across groups.
- `Mixed` neighbourhood: pick a move type uniformly, then draw its indices. Pre-sizing arrays with `with_capacity` per project convention.
- Full-evaluation cost: `fitness_fn` takes the whole `&[Gene]`, so there is no incremental delta. `Best` over `O(n^2)` neighbours is `O(n^2)` full evaluations per pass.
**Prevention:**
- Apply moves to a scratch `Vec<Gene>` (clone once per call, then mutate and undo in place), and commit only on accept.
- A permutation-invariant check as a test helper (`sorted ids == sorted original ids`), asserted after every operator call in the 1000-iteration tests, for all four neighbourhoods and tiny `n` (0, 1, 2, 3).
- Early-return `Ok(0)` for `n < 2` (and `< 3` for 2-opt).
- Cap work: `max_iterations` counts evaluations (or both), and `sample_size` defaults to a finite number.
**Detection:** A duplicate id appears in `dna()` after local search. Panic "cannot sample empty range".

### Pitfall 20: Object-safety and trait-bound traps in `ChromosomeLocalSearch<U>`
**Phase:** P-LS-TRAIT
**What goes wrong:**
- The existing `LocalSearchOperator::improve<U>` is generic over `U`, so it cannot be a trait object (the issue notes the docs and code disagree). The new trait must have no generic methods and no `Self: Sized` returns. `improve(&self, &mut U, &(dyn Fn(&[U::Gene]) -> f64 + Sync), &mut LocalSearchContext<'_>)` is fine.
- `Ga<U>` stores `Arc<dyn ChromosomeLocalSearch<U>>`. It needs `+ Send + Sync` as a supertrait (the issue has it), and the engine's `Arc<FitnessFn>` coerces to `&(dyn Fn + Sync)` (dropping `Send` on a reference is fine).
- `LocalSearchContext<'a>` holding `&'a mut SmallRng` is not `Send` across threads only if it captures non-Send data. It is created inside each rayon closure, so don't create the context outside and move it in.
- The blanket adapter ("existing `LocalSearch` enum keeps working") cannot be `impl<T: LocalSearchOperator> ChromosomeLocalSearch<U> for T` if a user type could also implement both traits (coherence overlap). Implement the adapter for the concrete `LocalSearch` enum and for `HillClimbingConfig` only.
- Adapting the old enum onto the new context path changes its RNG source from `make_rng()` to `ctx.rng`. That is correct (it fixes determinism), but it changes seeded results for existing memetic users. Note it in the CHANGELOG.
- `U: 'static` bounds: the old trait needs `'static + Clone` for `Any` downcasts. The new trait must not require `Clone`, or user chromosomes without it are excluded.
**Prevention:**
- Add a compile-time test `fn _assert_object_safe(_: &dyn ChromosomeLocalSearch<UniqueChromosome<i32>>) {}` and a `Send + Sync` assertion on `Arc<dyn ...>`.
- Prefer replacing the `unsafe` pointer-cast in `HillClimbing` with the `RealGene` path (`with_real_value`) when extending it to f32. Do not copy the unsafe block for f32.

### Pitfall 21: Local-search stats accounting errors
**Phase:** P-LS-STATS
**What goes wrong:**
- `applied` must count the candidates that actually ran, not `candidates.len()`: exclude deadline-skipped candidates and, for `Err` returns, decide whether they count.
- `improved` needs fitness before and after, compared with the problem direction. In Baldwinian mode, compare the pre-call fitness with the fitness the operator set (before restore).
- `improvements` is the operator's returned count. A buggy user operator can return a count that disagrees with real fitness change. Don't derive one from the other.
- `evaluations` can only be counted by wrapping `fitness_fn`. Use a per-call `AtomicUsize` (uncontended, `Relaxed`) inside a counting closure, and sum sequentially after the parallel section. Do not use one shared atomic or a `Mutex` across rayon tasks. Do not hold shared `f64` accumulators.
- `elapsed` is wall-clock of the whole local-search phase measured by the engine, not the sum of per-call times. Per-call sums exceed wall-clock under rayon.
- `best_delta`: the issue says "sign follows ProblemSolving". That is ambiguous. Pick one rule (recommended: always positive for a gain, mirroring the `gain()` helper in Pitfall 18), document it, and test under both directions.
- Stats are built at the end of the generation but local search runs mid-generation, so the result must be carried in a local variable across the loop body to where `GenerationStats` is assembled (in both run loops).
- `Some` vs `None`: `None` when local search is not configured. When configured but skipped this generation (`EveryNGenerations`, an empty offspring buffer), pick `Some(zeros)` or `None` and document it. Plotting and metrics code downstream will otherwise misread gaps.
**Prevention:**
- Collect a per-candidate `PerCall { improved: bool, delta: f64, improvements: usize, evals: usize, ran: bool }` via `par_iter_mut().map(..).collect::<Vec<_>>()`, then fold sequentially. This gives deterministic aggregates and avoids shared state.
- Tests with a deterministic operator (for example one that always improves fitness by exactly 1.0 on every 2nd candidate) for `applied`, `improved`, `improvements`, `best_delta` and `evaluations`. Run under both `Minimization` and `Maximization`, and both modes.
**Detection:** `improved > applied`. `elapsed` greater than the generation's wall time. `evaluations == 0` with an operator that evaluates.

### Pitfall 22: Observer zero-overhead and hook placement
**Phase:** P-LS-STATS
**What goes wrong:**
- Building `LocalSearchStats` is not free (counters, `Instant`). The existing pattern computes timing only when `self.observer.is_some()`. Here the stats also feed `GenerationStats`, so they must be built when local search is on, but never when it is off.
- Allocating the per-candidate `Vec<PerCall>` or boxing the stats for the hook when no observer is attached.
- Moving or reordering existing hook calls. CLAUDE.md says observer notification points must be preserved. Insert `on_local_search` between mutation/evaluation and survivor selection. Do not reorder `on_fitness_evaluation_complete`, `on_survivor_selection_complete` and `on_generation_end`.
- Notify in both run loops (Findings 3).
**Prevention:**
- Gate everything on `self.configuration.local_search_configuration.is_some()` (a branch) and the observer on `self.observer.is_some()`.
- Keep the local-search block physically unchanged when `local_search_configuration` is `None`. Verify with a benchmark: `benches/ga_run.rs` with and without the feature, expecting a delta within noise. The issue requires "no measurable overhead when disabled".
- A test in `tests/test_observe.rs` asserting the full ordered sequence of hook calls for a non-memetic run is identical before and after the change (record it first).

### Pitfall 23: New test files not wired into any test harness
**Phase:** all
**What goes wrong:** The issues ask for `tests/operations/test_local_search.rs`. Cargo only auto-discovers top-level `tests/*.rs`. Files under `tests/operations/` run only if `tests/test_operations.rs` declares `mod test_local_search;` (likewise `tests/test_engines.rs`, where the existing local-search tests live in `tests/engines/local_search.rs`). A new file that isn't declared compiles to nothing and "passes".
**Prevention:**
- Add the `mod` line in the same commit as the file. After adding, confirm `cargo test -- --list | grep local_search` shows the new tests.
- Decide the location once. The existing local-search integration tests are in `tests/engines/local_search.rs`. Put operator-level permutation tests where the issue says, but don't leave the two halves unlinked.

---

## Minor Pitfalls

### Pitfall 24: Flaky stochastic tests despite the 10-iteration retry loop
**Phase:** P-LS-PERM, P-LS-STATS
**What goes wrong:** "Memetic beats plain GA on a small TSP at equal generations" is a statistical claim. A retry loop of 10 hides a real regression only if each trial's pass probability is well above 50%. If the true pass rate is 60%, `1 - 0.4^10` passes anyway, and a genuinely broken operator at 30% also passes `1 - 0.7^10 = 97%`, so the test proves nothing.
**Prevention:**
- Make the effect large (instance and budget where memetic wins about 95% or more), then retry.
- Prefer deterministic assertions wherever possible: validity, never-worse for first/best improvement, a fixed-seed single-thread equality, and counter checks with deterministic operators. Reserve retry loops for the one comparative claim.
- Use a fixed seed per attempt (`attempt as u64`) so failures are reproducible, and print the seed in the assertion message.
- Never `unwrap()` the stochastic result of a retried block, and don't share the seed global between retries.
- Keep wall-clock-dependent assertions (deadline tests) loose, for example 5x margins, to avoid CI-machine flakes.

### Pitfall 25: Probabilistic application strategy still uses `make_rng()` once per generation
**Phase:** P-LS-TRAIT
**What goes wrong:** `Probabilistic { probability }` selection draws from the global-counter `make_rng()` (single call, sequential, so deterministic order). It is fine, but it consumes a counter value, so enabling local search shifts the RNG streams seen by later operators in the same run. This is not a bug. It means seeded results with local search on and off differ in unrelated operators.
**Prevention:** If derived per-generation, use the same splitmix derivation with a distinct domain tag. Otherwise leave as is and note it. Don't "fix" it incidentally.

### Pitfall 26: Documentation and examples drift
**Phase:** P-LS-TRAIT
**What goes wrong:** The module doc at `src/engines/ga/mod.rs:61` describes `Option<Arc<dyn LocalSearchOperator<U>>>`. Fix it, but also check `docs/memetic.md`, `docs/configuration.md`, `docs/engines.md`, `docs/error.md` and `README` examples (the repo requires zero rustdoc warnings and doctests that compile). Rust doctests on new public API with `no_run` still need to compile.
**Prevention:** `cargo doc --no-deps` and `cargo test --doc` in the phase checklist. Add the new examples to `Cargo.toml` `[[example]]` entries (with `required-features` where relevant) and to the README Examples table.

### Pitfall 27: MSRV 1.81 and feature-matrix regressions
**Phase:** all
**What goes wrong:** Use of 1.82+ APIs (`Option::is_none_or`, `slice::is_sorted`) in new code. Code that compiles only with `parallel` (rayon types referenced outside the cfg gate). Observer code that compiles only with default features.
**Prevention:** Run the CI matrix locally before PR: `cargo test --no-default-features`, `--features serde`, `--all-features`, `cargo check --target wasm32-unknown-unknown`, plus a rayon-call-site guard check (CI greps for `#[cfg]` in the preceding lines of a `par_iter`). Use the canonical combined gate `#[cfg(all(not(target_arch = "wasm32"), feature = "parallel"))]` from CLAUDE.md for the new parallel local-search path, and keep the sequential fallback.

---

## Phase-Specific Warnings

| Phase Topic | Likely Pitfall | Mitigation |
|-------------|---------------|------------|
| f32: `RealGene` impls, DE/Scatter/PSO/CMA-ES | Internals made f32 (13); clamp-after-cast, inf/NaN (12) | f64 internals, convert at boundary; one clamp-cast helper; bounds property tests |
| f32: Range / MultiRange operators (SBX, blend, polynomial, Gaussian, Cauchy, Levy, uniform) | Golden/RNG-order changes (15); empty-range panic on `lo == hi` (12) | Add impls beside f64 code; run `golden_tests` after each operator |
| f32: GpGa | Trait-level f64 lock-in (16); NaN/inf fitness poisoning sorts | Spike first; new primitive set plus inherent f32 eval; sanitise non-finite fitness |
| f32: tests and examples | f64 tolerances (14) | `F32_TOL`; widen to f64 in example fitness |
| f32: serde and checkpoints | null for non-finite (17); lossy f64-to-f32 load | Round-trip tests; no f64 detour for serialisation |
| Local-search trait and `with_local_search_operator` | Non-deterministic RNG (1); global seed race (2); config precedence and silent no-op (5); stale fitness (7) | Keyed splitmix RNG plus `current_seed()`; isolated test binary; `get_or_insert_with`; snapshot/restore on Err |
| Local search: engine integration | Penalty and cache mismatch (6); Baldwinian restore (8); deadline and `Instant` (10, 11); two run loops (Findings 3) | Raw fitness fn and penalty decision; full-chromosome snapshot; `try_from_secs_f64` and cfg-gated helper; edit both loops and test both |
| Local search: adapter for existing enum | Coherence overlap (20); behaviour change for seeded users | Concrete impls only; CHANGELOG note |
| Local-search stats and observer hook | Struct-literal break (3); Composite swallowing (9); NaN/inf in stats (17); accounting (21); overhead (22) | `Default` plus MIGRATION note plus `cargo semver-checks`; update composite/log/tracing/metrics together; `best_delta` starts at 0.0; per-call fold; benchmark |
| Permutation HC / SA | Sign errors (18); invalid permutation (19); overrun (11); enum Copy and `factory_with_config` (4) | `gain()` helper and `ctx.problem_solving`; whole-gene moves and a validity helper; poll `ctx.expired()` plus sample cap; payload-carrying variants |
| Tests overall | Un-wired test files (23); flaky retry loops (24) | `--list` check; large-effect comparisons and fixed per-attempt seeds |

## Research Flags for the Roadmap

- **P-F32 (GP part):** needs a short design spike before planning. The `GpNode` trait cannot be changed non-breakingly (Pitfall 16).
- **P-LS-TRAIT:** needs a decision on the penalty/cache fitness semantics (Pitfall 6) and the error policy (Pitfall 5) before the plan is written.
- **P-LS-STATS:** needs a semver decision on `GenerationStats` (Pitfall 3).
- **P-LS-PERM:** standard patterns. Local search and SA are well known, so no external research is needed. Depends on `ctx.problem_solving` from P-LS-TRAIT, so it must come after it.
- **P-F32 (non-GP operators and engines):** standard patterns, since f32 already partly exists (`GaussianConvertible`, `ValueMutable for Range<f32>`).

Suggested ordering from the pitfalls: P-F32 is independent and can run in parallel. P-LS-TRAIT comes before P-LS-STATS (the stats count its calls) and before P-LS-PERM (needs the context and `problem_solving`). Adding `current_seed()` and the keyed RNG derivation is the first task of P-LS-TRAIT.

## Sources

All HIGH confidence, read directly from the repository at v3.0.0 (working tree on `main`):

- `src/rng.rs` (global `SEED`/`COUNTER`, `make_rng`, `set_seed`); `tests/test_rng.rs` (`#[ignore]` determinism test)
- `src/engines/ga/mod.rs` (local-search block ~L1636 and ~L2875, `with_local_search` ~L1234, time-limit checks ~L2174 and ~L3413, observer dispatch)
- `src/operations/local_search.rs` (HillClimbing: minimise-only, `make_rng`, `unsafe` cast); `src/traits/operators.rs` (`LocalSearchOperator`); `src/configuration.rs` (`LocalSearchConfiguration`)
- `src/stats.rs`, `src/engines/{permutate,hill_climb}/engine.rs`, `tests/observe/visualization/test_visualization.rs` (struct-literal construction sites of `GenerationStats`)
- `src/observe/observer/composite.rs` (explicit fan-out)
- `src/traits/real_gene.rs`, `src/operations/mutation/{gaussian,value}.rs` (existing partial f32), `src/types/genotypes/unique.rs` (`UniqueGenotype { id, value }`)
- `src/engines/gp/{node,primitives,engine}.rs` (`GpNode::evaluate(&[f64])`, `is_better`)
- `src/fitness/cache.rs` (`hash_dna` via `format!("{:?}")`), `tests/golden_tests.rs`, `.github/workflows/feature-matrix.yml`, `Cargo.toml` (MSRV 1.81)
- GitHub issues #293, #294, #295, #296 (`gh issue view`)

MEDIUM (recalled, flagged "verify" in the text): `serde_json` handling of non-finite and out-of-range f32 on deserialisation; `rand` 0.9 `random_range` panicking on empty ranges.
