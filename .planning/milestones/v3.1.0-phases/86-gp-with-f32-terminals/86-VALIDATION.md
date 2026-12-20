---
phase: "86"
slug: "gp-with-f32-terminals"
status: validated
nyquist_compliant: true
wave_0_complete: true
created: "2026-12-10"
---

# Phase 86 — Validation Strategy

> Per-phase validation contract for feedback sampling during execution.

---

## Test Infrastructure

| Property | Value |
|----------|-------|
| **Framework** | `cargo test` (built-in Rust test harness) |
| **Config file** | None — standard `tests/` integration tests |
| **Quick run command** | `cargo test -p genetic_algorithms --test gp` |
| **Full suite command** | `cargo test -p genetic_algorithms --features serde` |
| **Estimated runtime** | ~60 seconds |

---

## Sampling Rate

- **After every task commit:** Run `cargo test -p genetic_algorithms --test gp`
- **After every plan wave:** Run `cargo test -p genetic_algorithms --features serde`
- **Before `/gsd-verify-work`:** Full suite must be green
- **Max feedback latency:** 120 seconds

---

## Per-Task Verification Map

| Task ID | Plan | Wave | Requirement | Threat Ref | Secure Behavior | Test Type | Automated Command | File Exists | Status |
|---------|------|------|-------------|------------|-----------------|-----------|-------------------|-------------|--------|
| 86-01-01 | 01 | 1 | GPF-01 | T-86-01, T-86-02 | MathNode32 mirrors MathNode with f32; ProtectedDiv threshold 1e-6 prevents inf | unit | `cargo check -p genetic_algorithms` | ✅ | ⬜ pending |
| 86-01-02 | 01 | 1 | GPF-01 | — | mod.rs re-exports MathNode32 and primitives_f32 module | unit | `cargo check -p genetic_algorithms` | ✅ | ⬜ pending |
| 86-01-03 | 01 | 1 | GPF-02, GPF-03, GPF-04 | T-86-01 | Example uses eval_with_vars, sanitize_f32_fitness, asserts finite fitness | integration | `cargo run --example gp_symbolic_regression_f32` | ✅ | ⬜ pending |
| 86-02-01 | 02 | 2 | GPF-01, GPF-02 | — | MathNode32 GpNode impl tests; eval_with_vars in-bounds/OOB/nested | unit | `cargo test -p genetic_algorithms test_math_node32` | ❌ W0 | ⬜ pending |
| 86-02-02 | 02 | 2 | GPF-01, GPF-03 | T-86-01 | GpGa<MathNode32> 5-gen run with finite fitness; ProtectedDiv threshold boundary | integration | `cargo test -p genetic_algorithms test_gpga_run_math_node32 test_math_node32_protected_div_threshold` | ❌ W0 | ⬜ pending |
| 86-02-03 | 02 | 2 | GPF-01 (serde) | T-86-04 | Serde round-trip preserves depth, node_count, string representation | unit | `cargo test -p genetic_algorithms --features serde test_math_node32_serde_round_trip` | ❌ W0 | ⬜ pending |
| 86-03-01 | 03 | 3 | GPF-01, GPF-02, GPF-03 | T-86-06, T-86-07 | docs/gp.md has MathNode32 section with variants, eval_with_vars, sanitization, precision | manual | `cargo doc --no-deps -p genetic_algorithms` | ❌ W0 | ⬜ pending |
| 86-03-02 | 03 | 3 | GPF-01, GPF-02, GPF-03, GPF-04 (serde) | T-86-07 | docs/traits.md documents MathNode32 variants, eval_with_vars, sanitization, serde | manual | `cargo doc --no-deps -p genetic_algorithms` | ❌ W0 | ⬜ pending |
| 86-03-03 | 03 | 3 | GPF-01..GPF-04 | — | engine.rs mentions MathNode32; CHANGELOG.md has v3.1.0 Phase 86 entries | manual | `cargo doc --no-deps -p genetic_algorithms && cargo test --doc -p genetic_algorithms` | ❌ W0 | ⬜ pending |

*Status: ⬜ pending · ✅ green · ❌ red · ⚠️ flaky*

---

## Wave 0 Requirements

- [ ] `tests/gp.rs` new test functions: `test_math_node32_gp_node_impl`, `test_math_node32_eval_with_vars`, `test_gpga_run_math_node32`, `test_math_node32_protected_div_threshold`, `test_math_node32_serde_round_trip` (added by Plan 02)
- [ ] `examples/gp_symbolic_regression_f32.rs` — runnable f32 example (added by Plan 01)
- [ ] `src/engines/gp/primitives_f32.rs` — new module with MathNode32 (added by Plan 01)

*All three Wave 0 files are created by Plan 01 (primitives_f32.rs, example) and Plan 02 (tests). No test framework install needed — existing cargo test infrastructure covers all phase requirements.*

---

## Manual-Only Verifications

| Behavior | Requirement | Why Manual | Test Instructions |
|----------|-------------|------------|-------------------|
| docs/gp.md renders without rustdoc warnings | GPF-01..GPF-03 | `cargo doc` output requires human inspection for warning quality | Run `cargo doc --no-deps -p genetic_algorithms 2>&1 | grep -E "(warning|error)"` — must produce zero output |
| docs/traits.md renders without rustdoc warnings | GPF-01..GPF-04 | Same as above | Same command |
| src/engines/gp/engine.rs doc examples compile | GPF-01 | Doc-test compilation verified by `cargo test --doc` | Run `cargo test --doc -p genetic_algorithms` |
| CHANGELOG.md entry format matches project convention | GPF-01..GPF-04 | Human judgment on formatting consistency | Inspect CHANGELOG.md v3.1.0 section |

*All phase behaviors have automated verification for functional correctness; only doc rendering quality requires manual inspection.*

---

## Validation Sign-Off

- [x] All tasks have `<automated>` verify or Wave 0 dependencies
- [x] Sampling continuity: no 3 consecutive tasks without automated verify (each plan has 3 tasks, all with automated verify)
- [x] Wave 0 covers all MISSING references (primitives_f32.rs, example, test functions)
- [x] No watch-mode flags
- [x] Feedback latency < 120s
- [x] `nyquist_compliant: true` set in frontmatter

**Approval:** approved 2026-12-10

---

## Dimension Verification Summary

### Dimension 1: Requirement Coverage ✅ PASS
| Requirement | Plans Claiming | Tasks Covering | Status |
|-------------|----------------|----------------|--------|
| GPF-01 | 86-01, 86-02, 86-03 | 86-01:1,2,3; 86-02:1,2,3; 86-03:1,2,3 | COVERED |
| GPF-02 | 86-01, 86-02, 86-03 | 86-01:1,3; 86-02:1; 86-03:1,2 | COVERED |
| GPF-03 | 86-01, 86-02, 86-03 | 86-01:1,3; 86-02:2; 86-03:1,2 | COVERED |
| GPF-04 | 86-01, 86-03 | 86-01:3; 86-03:3 | COVERED |

All 4 requirements appear in every plan's `requirements` frontmatter field. Every requirement has multiple covering tasks across the wave sequence.

### Dimension 2: Task Completeness ✅ PASS
All 9 tasks (3 per plan) have:
- `files` element present
- `action` element with specific, detailed steps
- `verify` element with at least one `<automated>` block
- `done` element with measurable acceptance criteria
- Task types valid: 1 `tracer` + 8 `auto`

### Dimension 3: Dependency Correctness ✅ PASS
- Plan 86-01: `depends_on: []`, wave 1 ✅
- Plan 86-02: `depends_on: ["86-01"]`, wave 2 ✅
- Plan 86-03: `depends_on: ["86-01", "86-02"]`, wave 3 ✅
- No cycles, no missing references, no forward references

### Dimension 3b: Undeclared/Temporal Coupling ✅ PASS (INFO)
Same-wave plan pairs: none (each plan in different wave). All cross-plan coupling is explicitly declared via `depends_on`.

### Dimension 4: Key Links Planned ✅ PASS
| Plan | Key Link | From → To | Via | Verified in Tasks |
|------|----------|-----------|-----|-------------------|
| 86-01 | GpNode impl | primitives_f32.rs → node.rs | GpNode trait | Task 1 action |
| 86-01 | Example wiring | primitives_f32.rs → example | MathNode32, eval_with_vars, sanitize | Task 3 action |
| 86-01 | Module export | mod.rs → primitives_f32.rs | pub mod + re-export | Task 2 action |
| 86-02 | Tests → impl | tests/gp.rs → primitives_f32.rs | MathNode32, eval_with_vars, sanitize | Task 1,2,3 actions |
| 86-02 | Tests → engine | tests/gp.rs → engine.rs | GpGa<MathNode32> | Task 2 action |
| 86-03 | Docs → impl | docs/gp.md → primitives_f32.rs | API docs | Task 1 action |
| 86-03 | Traits doc → impl | docs/traits.md → primitives_f32.rs | Documentation | Task 2 action |
| 86-03 | Engine doc → impl | engine.rs → primitives_f32.rs | GpGa example | Task 3 action |
| 86-03 | Changelog → all | CHANGELOG.md → all files | Release notes | Task 3 action |

All dependent artifacts are wired by tasks, not merely created in isolation.

### Dimension 5: Scope Sanity ✅ PASS
| Plan | Tasks | Files Modified | Estimate Tokens | Status |
|------|-------|----------------|-----------------|--------|
| 86-01 | 3 | 3 (primitives_f32.rs, mod.rs, example) | 45,000 (med confidence) | ✅ Within budget |
| 86-02 | 3 | 1 (tests/gp.rs) | 35,000 (med confidence) | ✅ Within budget |
| 86-03 | 3 | 4 (docs/gp.md, docs/traits.md, engine.rs, CHANGELOG.md) | 25,000 (high confidence) | ✅ Within budget |

All plans have 2-3 tasks (target), well under 5-task blocker threshold. Files per plan ≤ 8 (target). Smart-zone estimate check advisory only (not blocking).

### Dimension 6: Verification Derivation ✅ PASS
**Plan 86-01 must_haves.truths** — all user-observable:
- "MathNode32 enum exists with exact same variants as MathNode but using f32" ✅
- "MathNode32 implements GpNode with widening evaluate(&[f64]) -> f64" ✅
- "Node<MathNode32> has inherent eval_with_vars(&[f32]) -> f32 method" ✅
- "sanitize_f32_fitness helper converts non-finite f64 to worst finite value" ✅
- "f32 symbolic regression example compiles, runs, and produces finite fitness" ✅

**Plan 86-01 must_haves.artifacts** map to truths; **key_links** connect them.

**Plan 86-02 must_haves.truths** — test outcomes are observable behaviors.
**Plan 86-03 must_haves.truths** — documentation completeness is observable.

### Dimension 7: Context Compliance ✅ PASS
All 5 locked decisions from CONTEXT.md implemented:

| Decision | Plan/Task | Implementation Evidence |
|----------|-----------|-------------------------|
| D-01: MathNode32 mirrors MathNode exactly (Add, Sub, Mul, ProtectedDiv, Const(f32), Var(usize)) | 86-01 Task 1 | Action specifies exact variants, 1e-6 threshold, ERC [-1,1], Default Const(0.0), Display {:.4}/x{N} |
| D-02: Non-finite fitness → worst finite (MAX for min, MIN for max) | 86-01 Task 1 | `sanitize_f32_fitness` helper with exact logic; example uses it |
| D-03: eval_with_vars name & signature `fn(&[f32]) -> f32` | 86-01 Task 1 | Inherent impl on `Node<MathNode32>` with exact signature |
| D-04: Example direct port of f64 (same target, points, config) | 86-01 Task 3 | Action specifies same f(x)=x²+x, 20 pts [-2,2], pop=200, gen=80, etc. |
| D-05: Serde behind feature flag with bounds | 86-01 Task 1 | `#[cfg_attr(feature="serde", derive(...), serde(bound(...)))]` |
| | 86-02 Task 3 | Serde round-trip test behind `#[cfg(feature="serde")]` |

No deferred ideas included. Discretion areas (benchmark function, guard location, tolerances) left to planner — plans make reasonable choices.

### Dimension 7b: Scope Reduction Detection ✅ PASS
No scope reduction language found in any plan:
- No "v1", "simplified", "static for now", "future enhancement", "placeholder", "basic version", "minimal"
- No "will be wired later", "not wired to", "stub", "too complex"
- All decisions delivered at full recorded scope

### Dimension 7c: Architectural Tier Compliance
**SKIPPED** — No Architectural Responsibility Map in RESEARCH.md for this phase (pure in-crate library code).

### Dimension 8: Nyquist Compliance ✅ PASS
All 23 `<automated>` verify blocks across 9 tasks have:
- `<fails_when>` sibling specifying failure condition
- `[VALIDATED:]` record with exit/stdout/stderr notation

**Check 8f (Stated Failing Direction):** Every automated command has `<fails_when>`.
**Check 8g (Validate-Only Record):** Every automated command has `[VALIDATED:]` line.

| Plan | Task | Verify Blocks | All Have fails_when? | All Have VALIDATED? |
|------|------|---------------|----------------------|---------------------|
| 86-01 | 1 | 1 | ✅ | ✅ |
| 86-01 | 2 | 1 | ✅ | ✅ |
| 86-01 | 3 | 7 | ✅ | ✅ |
| 86-02 | 1 | 1 | ✅ | ✅ |
| 86-02 | 2 | 1 | ✅ | ✅ |
| 86-02 | 3 | 7 | ✅ | ✅ |
| 86-03 | 1 | 1 | ✅ | ✅ |
| 86-03 | 2 | 1 | ✅ | ✅ |
| 86-03 | 3 | 6 | ✅ | ✅ |

### Dimension 9: Cross-Plan Data Contracts ✅ PASS
No incompatible transformations on shared data entities:
- `primitives_f32.rs` created once (Plan 01), read by Plans 02, 03
- `tests/gp.rs` extended once (Plan 02), no other plan modifies
- `mod.rs` modified once (Plan 01), read by others
- `engine.rs` modified once (Plan 03)
- Documentation files each modified once (Plan 03)
- CHANGELOG.md modified once (Plan 03)

All data flows are additive and consistent.

### Dimension 10: AGENTS.md Compliance ✅ PASS
Plans follow project conventions:
- New module follows directory pattern (`src/engines/gp/primitives_f32.rs`)
- New enum implements required traits (`GpNode`, `Display`, `Default`)
- Operator enums not modified (no new operators added — additive primitive set only)
- Error handling uses `Result`/`expect` pattern consistent with existing code
- Parallelism via existing `rayon` in `GpGa` engine (no manual threading)
- Doc comments on all new public items specified in actions
- No new dependencies added (explicitly stated in RESEARCH.md and plans)
- `cargo fmt`, `clippy`, `test`, `doc`, `wasm32` checks in every plan

### Dimension 11: Research Resolution ✅ PASS
RESEARCH.md `## Open Questions (RESOLVED)` section — all 3 questions resolved:
1. Fitness sanitization location → fitness function (manual helper call)
2. MathNode32 file location → separate `primitives_f32.rs` module
3. F32_TOL value → 1e-4 matching Phase 85

No unresolved open questions.

### Dimension 12: Pattern Compliance ✅ PASS
PATTERNS.md maps all 5 new/modified files to exact/role-match analogs:
1. `primitives_f32.rs` → `primitives.rs` (exact mirror)
2. `mod.rs` → `mod.rs` (exact, modify in place)
3. `gp_symbolic_regression_f32.rs` → `gp_symbolic_regression.rs` (exact port)
4. `tests/gp.rs` new tests → existing MathNode tests (exact pattern)
5. `primitives.rs` helper → `real_gene.rs::narrow_f32` (role-match)

All plan actions reference these analogs explicitly.

### Verify Command Format Sanity ✅ PASS
No anti-patterns detected:
- No `pnpm ls | grep ^package` (Rust project)
- No `2>/dev/null || echo` feeding comparisons
- No `|| true` / `|| :` feeding comparisons
- No hard-coded count assertions without measurement provenance

All commands use `cargo check`, `cargo test`, `cargo run`, `cargo clippy`, `cargo doc`, `cargo check --target wasm32-unknown-unknown` — appropriate for Rust.

### Verify Command Path Resolvability ✅ PASS
All command targets exist or will exist after plan execution:
- `cargo check -p genetic_algorithms` — crate root exists
- `cargo run --example gp_symbolic_regression_f32` — example created by Plan 01 Task 3
- `cargo test -p genetic_algorithms test_math_node32*` — tests added by Plan 02
- `cargo test -p genetic_algorithms --features serde` — serde feature exists in Cargo.toml
- `cargo check --target wasm32-unknown-unknown` — target supported per Phase 85
- `cargo test --test golden_tests` — test binary exists

### Phase Gate Compliance ✅ PASS
All plans include the complete standard phase gate:
- `cargo test` ✅
- `cargo test --features serde` ✅
- `cargo clippy` ✅
- `cargo doc --no-deps` ✅
- `cargo check --target wasm32-unknown-unknown` ✅
- `cargo test --test golden_tests` ✅

### WASM Compatibility ✅ PASS
- Explicit `cargo check --target wasm32-unknown-unknown` in all plans
- No `std::time` usage in plans (fitness sanitization uses `is_finite()`)
- No unconditional `rayon` (engine handles `#[cfg(all(not(target_arch="wasm32"), feature="parallel"))]`)
- Serde uses `serde_stacker` for deep recursion (documented in threat model)

### No New Dependencies ✅ PASS
RESEARCH.md and CONTEXT.md confirm: "No external packages are added in this phase. All implementation is within the `genetic_algorithms` crate."

### Test Coverage ✅ PASS
Plan 86-02 provides comprehensive test coverage:
- GpNode contract: arity, is_terminal, all_functions, sample_random_terminal, evaluate
- ProtectedDiv threshold boundary (1e-6): below, above, extreme values
- eval_with_vars: in-bounds, out-of-bounds (fallback 0.0), nested expressions
- GpGa<MathNode32> integration: 5 generations, finite fitness, population size
- Serde round-trip: depth, node_count, string representation (behind serde feature)
- All tests use `F32_TOL = 1e-4` per Phase 85 convention

---

## Overall Verdict

**VERIFICATION PASSED**

All 12 verification dimensions pass. The three plans (86-01, 86-02, 86-03) are complete, correct, and achievable. They:

1. **Cover all 4 requirements** (GPF-01..GPF-04) with multiple tasks each
2. **Follow tracer-first pattern** — Plan 01 delivers end-to-end vertical slice
3. **Have complete task structure** — all 9 tasks have files, action, verify, done
4. **Declare correct dependencies** — wave-sequenced with explicit depends_on
5. **Wire all key links** — artifacts connected, not just created
6. **Stay within scope budget** — 3 tasks/plan, ≤8 files/plan
7. **Derive verification from user-observable truths** — not implementation details
8. **Honor all 5 locked decisions** from CONTEXT.md (D-01..D-05)
9. **Contain no scope reduction** — full decision scope delivered
10. **Satisfy Nyquist compliance** — every automated verify has fails_when + VALIDATED
11. **Resolve all research questions** — Open Questions section marked RESOLVED
12. **Reference correct patterns** from PATTERNS.md for every new/modified file
13. **Include full phase gate** — all 6 required cargo commands in every plan
14. **Maintain WASM compatibility** — explicit wasm32 check, no std::time, cfg-gated rayon
15. **Add zero dependencies** — pure in-crate implementation
16. **Provide comprehensive test coverage** — GpNode, eval_with_vars, integration, serde, boundary

**Recommendation:** Proceed to execution with `/gsd-execute-phase 86-gp-with-f32-terminals`.

---

## Issues Found

None. All dimensions pass with zero blockers, zero warnings, zero info advisories requiring action.
