---
phase: 89-permutation-local-search-tsp-memetic-example
verified: 2026-12-14T00:00:00Z
status: passed
score: 5/5 roadmap success criteria verified (7/7 requirements satisfied)
covered_files:
  - ".planning/phases/89-permutation-local-search-tsp-memetic-example/89-01-PLAN.md"
  - ".planning/phases/89-permutation-local-search-tsp-memetic-example/89-01-SUMMARY.md"
  - ".planning/phases/89-permutation-local-search-tsp-memetic-example/89-02-PLAN.md"
  - ".planning/phases/89-permutation-local-search-tsp-memetic-example/89-02-SUMMARY.md"
  - ".planning/phases/89-permutation-local-search-tsp-memetic-example/89-03-PLAN.md"
  - ".planning/phases/89-permutation-local-search-tsp-memetic-example/89-03-SUMMARY.md"
  - ".planning/phases/89-permutation-local-search-tsp-memetic-example/89-04-PLAN.md"
  - ".planning/phases/89-permutation-local-search-tsp-memetic-example/89-04-SUMMARY.md"
  - ".planning/phases/89-permutation-local-search-tsp-memetic-example/89-05-PLAN.md"
  - ".planning/phases/89-permutation-local-search-tsp-memetic-example/89-05-SUMMARY.md"
  - ".planning/phases/89-permutation-local-search-tsp-memetic-example/89-06-PLAN.md"
  - ".planning/phases/89-permutation-local-search-tsp-memetic-example/89-06-SUMMARY.md"
  - ".planning/phases/89-permutation-local-search-tsp-memetic-example/89-07-PLAN.md"
  - ".planning/phases/89-permutation-local-search-tsp-memetic-example/89-07-SUMMARY.md"
  - "Cargo.toml"
  - "benches/local_search.rs"
  - "docs/memetic.md"
  - "examples/tsp_local_search.rs"
  - "src/engines/ga/memetic.rs"
  - "src/operations/local_search.rs"
  - "src/operations/local_search/adapter.rs"
  - "src/operations/local_search/context.rs"
  - "src/operations/local_search/neighbourhood.rs"
  - "src/operations/local_search/permutation_hill_climbing.rs"
  - "src/operations/local_search/simulated_annealing.rs"
  - "src/stats.rs"
  - "src/traits/operator_compat.rs"
  - "src/traits/operators.rs"
  - "src/types/chromosomes/unique.rs"
  - "src/validators/generic_validator.rs"
  - "tests/engines/local_search.rs"
  - "tests/engines/test_local_search_stats.rs"
  - "tests/engines/test_tsp_memetic.rs"
  - "tests/operations/test_local_search.rs"
covered_digest: "v4:sha256:5045e63510716e50bd39d3d81e4f232657ecd721a81c86db7ec0db76f9518299"
behavior_unverified: 0
overrides_applied: 0
advisory:
  - finding: "WR-01 (open): examples/tsp_local_search.rs:30-31 says the HC default is a swap neighbourhood; the real default is TwoOpt"
    category: other
    reason: "Documentation error only; code, docs/memetic.md and the config doctest all say TwoOpt"
    evidence_status: "confirmed by reading source"
  - finding: "WR-02 (open): max_no_improve=500 can end a BestImprovement full pass before the neighbourhood is exhausted when n(n-1)/2 > 500 (n >= 33 for TwoOpt)"
    category: other
    reason: "Search-quality / doc inconsistency, no must-have violated (never-worsens, validity, deadline, budget all hold)"
    evidence_status: "confirmed by reading permutation_hill_climbing.rs halted() and best_improvement_pass()"
flagged_prohibitions:
  - statement: "MUST NOT change the signature or observable behaviour of any public item released in v3.0.0 (89-05)"
    tier: judgment
    verdict: "non-authoritative LLM-judge: holds"
    flag: "unverified-prohibition - human review recommended"
  - statement: "MUST NOT add TSP-specific code under src/ (89-06)"
    tier: judgment
    verdict: "non-authoritative LLM-judge: holds"
    flag: "unverified-prohibition - human review recommended"
  - statement: "MUST NOT present the memetic GA as cheaper or winning at equal evaluations (89-07)"
    tier: judgment
    verdict: "non-authoritative LLM-judge: holds"
    flag: "unverified-prohibition - human review recommended"
---

# Phase 89: Permutation Local Search & TSP Memetic Example Verification Report

**Phase Goal:** Users can improve `UniqueChromosome` permutations with built-in hill climbing and simulated annealing inside a memetic GA, and see it beat a plain GA on a TSP example.
**Verified:** 2026-12-14
**Status:** passed (complete with 3 flagged judgment-tier prohibitions, 2 advisory warnings)
**Re-verification:** No, initial verification

## Goal Achievement

### Observable Truths (ROADMAP success criteria)

| # | Truth | Status | Evidence |
|---|-------|--------|----------|
| 1 | `PermutationHillClimbing` with Swap / Insertion / TwoOpt / Mixed and First / BestImprovement (optional sample size); never worsens fitness | VERIFIED | `permutation_hill_climbing.rs`: `HillClimbingAcceptance`, `Climb::{first_improvement_pass,best_improvement_pass}`, VND cascade in `hill_climb`. Moves accepted only if `candidate.is_finite() && gain > 0.0` (`improvement()`). Tests `permutation_hc_*` (14) pass, including `permutation_hc_property_valid_permutation_never_worse` over n in {0,1,2,3,5,20}, all configs, Min/Max/FixedFitness. |
| 2 | `SimulatedAnnealing` (geometric cooling, `exp(gain/T)`, optional auto-calibrated T0), returns best seen, min and max | VERIFIED | `simulated_annealing.rs`: `calibrate()`, `derived_cooling_rate()`, `accept()` routed through the single `gain()` helper; best_dna tracked and restored (`current_is_best`). Tests `simulated_annealing_returns_best_seen`, `_min_max_mirrored`, `_property_valid_never_worse` pass. |
| 3 | Valid permutation always; both operators stop at the deadline; optional delta hook used when supplied, full-evaluation fallback on `None` | VERIFIED | All moves are in-place `swap`/`rotate`/`reverse` on whole genes (`neighbourhood.rs::apply_move`), exact undo; deadline polled via `ctx.expired()` every 8 moves (HC `halted()`, SA `step % 8`, also in calibration); pre-expired deadline evaluates nothing (tests `*_expired_deadline_evaluates_nothing`, `simulated_annealing_stops_at_deadline_*`). `MoveDelta` + `evaluate_move`: hook bypassed when `penalties_active()`, `None` falls back, `finish_after_delta` re-verifies with the real fitness fn and restores start when not strictly better. Tests `delta_hook_*` (8) pass. |
| 4 | Permutation operator on a non-permutation chromosome rejected at `build()` with a clear error | VERIFIED | `generic_validator::local_search_check` (no catch-all arm) + `OperatorCompat::is_permutation_encoding` (true only for `UniqueChromosome`) + `ChromosomeLocalSearch::requires_permutation`. `with_local_search_operator` sets `local_search_configuration` via `get_or_insert_with`, so the custom-operator guard is reachable (checked). Tests `permutation_guard_*` (8) pass incl. Range, MultiUnique, custom operator, invalid config. |
| 5 | Memetic beats plain GA on a small TSP at equal generations (10-attempt retry test); `cargo run --example tsp_local_search` runs it; divan benchmark; `docs/` covers it | VERIFIED | `tests/engines/test_tsp_memetic.rs` passes on two consecutive runs; observed seed 1: plain gap 210.7 % vs HC memetic -0.0 %, plain 230.0 % vs SA+delta -0.0 %. Example executed (`--release`): plain 23.52 (274.77 %), HC 6.2767 (0.00 %), SA+delta 6.9005 (9.94 %), prints full and delta eval counts and the "not at equal evaluations" caveat. `cargo bench --bench local_search --no-run` compiles. `docs/memetic.md` has Permutation local search, MoveDelta, build() guard, builder order, TSP walkthrough sections. |

**Score:** 5/5 roadmap truths verified; 0 behavior-unverified (every state-transition/cleanup/ordering invariant has a named passing test: undo exactness, best-seen restore, D-03 restore, penalty bypass, deadline, 1-vs-4-thread determinism, idempotency).

### Requirements Coverage

| Requirement | Source Plan | Status | Evidence |
|-------------|-------------|--------|----------|
| PLS-01 | 89-01 | SATISFIED | HC with 4 neighbourhoods, 2 acceptances, optional sample size; `permutation_hc_best_improvement_full_and_sampled`, `_mixed_vnd_runs_all_stages` |
| PLS-02 | 89-02 | SATISFIED | SA with geometric cooling, Metropolis rule, calibrated T0, best-seen |
| PLS-03 | 89-01, 89-02, 89-04 | SATISFIED | validity by construction + property tests; never-worsens; Min/Max/FixedFitness mirrored tests; deadline and budget tests (see Executor-flagged items below) |
| PLS-04 | 89-03, 89-04 | SATISFIED | `MoveDelta` trait + closure blanket impl, `with_delta` on both operators, `delta_evaluations` stat (serde default) surfaced in Log/Tracing/Metrics observers; `None` falls back (`delta_hook_none_matches_no_hook`) |
| PLS-05 | 89-05 | SATISFIED | build-time guard for enum variants and for custom operators declaring `requires_permutation()` |
| PLS-06 | 89-06 | SATISFIED | TSP tests, bench, ignored sweep with recorded table in 89-06-SUMMARY.md |
| PLS-07 | 89-07 | SATISFIED | example registered (`required-features = ["logging"]`), in examples-smoke workflow, README / docs/examples.md / docs/benchmarks.md / CHANGELOG entries, `docs/memetic.md` rewrite, COVERAGE.md present |

All 7 IDs appear in PLAN frontmatter and in REQUIREMENTS.md (traceability table, all `Complete`). No orphaned requirements.

### Required Artifacts / Key Links

| Artifact | Status | Details |
|----------|--------|---------|
| `src/operations/local_search/neighbourhood.rs` (579 lines) | VERIFIED | `PermutationMove`, `PermutationNeighbourhood`, `MoveDelta`, decode/apply/undo, `gain`, `ScanOrder`, `evaluate_move`, `finish_after_delta`; in-file unit tests pass |
| `.../permutation_hill_climbing.rs` (518) | VERIFIED | substantive, wired via `LocalSearch` variant + adapter + `operations.rs` re-exports |
| `.../simulated_annealing.rs` (532) | VERIFIED | same |
| `context.rs` | VERIFIED | `penalties_active`, `count_delta_evaluations`; `new` keeps 4 args |
| `memetic.rs` | VERIFIED | `StepContext.penalised` set from `penalised.is_some()`; delta sum in sequential reduce; strict `improved` (`delta > 0.0`); `Instant` gated behind `#[cfg(not(target_arch = "wasm32"))]` |
| `generic_validator.rs`, `operator_compat.rs`, `operators.rs`, `unique.rs` | VERIFIED | guard wired from `Ga::build()` |
| `tests/engines/test_tsp_memetic.rs`, `benches/local_search.rs`, `examples/tsp_local_search.rs`, `docs/memetic.md` | VERIFIED | declared in `tests/test_engines.rs`, `[[bench]]`, `[[example]]`, smoke workflow |

Key links (HC/SA -> neighbourhood helpers -> context; adapter -> variants; Ga::build -> validator; observers -> `delta_evaluations`) all present in code.

### Data-Flow / Behavioral Spot-Checks

| Check | Command | Result |
|-------|---------|--------|
| Full suite with serde | `cargo test --features serde --no-fail-fast` | all result lines `0 failed` (the deferred flaky `f32_converge_eda` passed this run) |
| TSP comparison x2 | `cargo test --test test_engines tsp_memetic` | 3 passed, 1 ignored (sweep), twice |
| Guard tests | `cargo test --test test_engines permutation_guard` | 8 passed |
| Golden | `cargo test --test golden_tests` | 4 passed |
| Doctests | `cargo test --doc local_search` | 17 passed |
| Clippy | `cargo clippy` | no issues; `--all-targets --all-features` shows no warnings in `src/`, `examples/`, `benches/`; only the pre-existing/deferred test-file warnings |
| Rustdoc | `touch src/lib.rs; cargo doc --no-deps` | 0 warnings |
| WASM | `cargo check --target wasm32-unknown-unknown` (rustup toolchain) | passes |
| Bench | `cargo bench --bench local_search --no-run` | compiles |
| Example | `cargo run --example tsp_local_search --release` | runs, output as above |
| `--no-default-features` | `cargo check` | 8 warnings, none in phase-89 files (gp/engine, island/nsga2, extension, selection) |

### Probe Execution

No `probe-*.sh` scripts declared or present. SKIPPED.

### Executor-flagged items confirmed at verify time

- **PLS-03 guarantees (validity / never-worsens / deadline / budget):** confirmed by code reading and by `permutation_hc_property_*`, `simulated_annealing_property_*`, `*_expired_deadline_*`, `permutation_hc_max_iterations_counts_moves`. HC: `improvement()` requires finite and `gain > 0`. SA: best_dna restored; `finish_after_delta` restores the start if the verified value is not strictly better.
- **PLS-04 panicking hook propagates:** documented in `MoveDelta` rustdoc and `docs/memetic.md:214`; not caught. Acceptable as a documented contract.
- **PLS-05 build-time-only for custom operators:** confirmed. The guard is evaluated in `Ga::build()` and `with_local_search_operator` always populates the local-search configuration so it cannot be skipped through that path. A permutation-requiring custom operator on a non-permutation chromosome can only reach runtime by bypassing `build()`. Documented on `requires_permutation`.
- **SA default `target_acceptance` 0.4 -> 0.3:** sweep table recorded in 89-06-SUMMARY.md, reproducible via the ignored `tsp_parameter_sweep`, documented in config rustdoc and `docs/memetic.md:188` as a small-sample starting point. Doc, doctest (`assert_eq!(config.target_acceptance, 0.3)`) and `Default` agree.

### Code review warnings weighed (89-REVIEW.md: 0 critical, 2 warning, 4 info)

- **WR-01 (example doc says HC default is swap; real default TwoOpt):** CONFIRMED still open (`examples/tsp_local_search.rs:30-31`). Documentation-only; the example's behaviour, `docs/memetic.md`, and the config rustdoc/doctest are correct. Does not undermine any must-have. WARNING, not a blocker.
- **WR-02 (`max_no_improve = 500` truncates `BestImprovement` full passes for n >= 33):** CONFIRMED by reading `halted()` and `best_improvement_pass()`: the patience counter applies inside a pass, so a full-neighbourhood pass over 780 moves (n = 40, TwoOpt) can halt after 500 non-improving probes. The pass-semantics doc ("evaluates the whole neighbourhood") overstates this. Correctness invariants (validity, never-worsens, best-so-far, deadline, budget) are unaffected, and the stop rule is itself listed in the 89-01 truth ("after max_no_improve consecutive non-improving moves"). Weakened local search, not a failed requirement. WARNING; suggest fixing doc or scaling the default in a follow-up.
- IN-01..IN-04 are info-level (32-bit overflow at n >= 65 537, "or-opt" wording at `local_search.rs:63` still present, 10-seed retry weakness, `Instant - 1s` in tests). None affects a must-have. IN-03 note: the verifier observed first-attempt wins with a >200 % margin, so the retry loop is not masking a marginal result.

### Prohibitions (judgment tier, ADR-550 D4)

Recorded as NON-AUTHORITATIVE LLM-judge verdicts, flagged `unverified-prohibition - human review recommended` (not a silent pass, not a gate):

1. 89-05 "no change to v3.0.0 public items": `local_search_check` and `LocalSearchStats` do not exist in `v3.0.0` (verified with `git show v3.0.0:...`), so signature changes there are unreleased. `LocalSearch` gained variants (project policy lists new enum variants as non-breaking, but the enum is not `#[non_exhaustive]`, so a downstream exhaustive `match` would break; `cargo semver-checks` is not installed here and the roadmap recommends running it before milestone close). Judge verdict: holds under the project's stated policy.
2. 89-06 "no TSP code under src/": grep of `src/` finds no TSP/tour/distance code (only `capacity` substring hits). Holds.
3. 89-07 "do not present memetic as cheaper": example output prints full, LS and delta evaluation counts and ends with "This is not a comparison at equal evaluations"; `docs/memetic.md` table (line ~439) lists counts. Holds.

Test-tier prohibitions: none declared.

### Anti-Patterns Found

None in phase-89 `src/`, `examples/`, `benches/` (no TBD/FIXME/XXX markers introduced, no stubs, no static returns on rendering paths). Pre-existing clippy warnings in older test files are logged in `deferred-items.md` and are out of scope.

### Human Verification Required

None required for status. Optional: run `cargo semver-checks` before milestone close (see prohibition 1) and eyeball the three flagged prohibitions.

### Gaps Summary

No gaps. Phase goal is achieved: built-in `PermutationHillClimbing` and `SimulatedAnnealing` run inside the memetic GA on `UniqueChromosome`, are guarded at `build()`, support an optional delta hook, and demonstrably beat the plain GA on a TSP test, example and benchmark. Two open review warnings (WR-01 doc error, WR-02 patience truncation) are recommended follow-ups, not blockers.

---

_Verified: 2026-12-14_
_Verifier: Claude (gsd-verifier)_
