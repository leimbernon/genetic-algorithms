# Phase 87: Pluggable Local Search Foundation - Discussion Log

> **Audit trail only.** Do not use as input to planning, research, or execution agents.
> Decisions are captured in CONTEXT.md — this log preserves the alternatives considered.

**Date:** 2026-12-11
**Phase:** 87-pluggable-local-search-foundation
**Areas discussed:** Fitness under constraints, Custom operator contract, HillClimbing type support, Custom operator example

---

## Fitness under constraints

### What should the fitness function handed to an operator return?

| Option | Description | Selected |
|--------|-------------|----------|
| Penalised fitness | Engine adds the penalty on every call; refines locked decision 1 | ✓ |
| Raw, with raw baseline | Literal reading of locked decision 1; penalty re-applied afterwards | |
| Raw, plus engine check | As above, but revert if the penalised fitness got worse | |

### Penalties are added even under Maximization. How should Phase 87 handle this?

| Option | Description | Selected |
|--------|-------------|----------|
| Fix the sign everywhere | One shared helper; CHANGELOG "fixed" | ✓ |
| Reject at build() | ConfigurationError for Maximization + penalty + local search | |
| Keep as is, log an issue | Document the limitation | |

### How should local search behave with FeasibilityRules?

| Option | Description | Selected |
|--------|-------------|----------|
| Penalty only, defer the rest | Document it and open a separate issue | ✓ |
| Reject at build() | ConfigurationError for the combination | |
| Fix FeasibilityRules here | Apply the rules to offspring and inside local search | |

---

## Custom operator contract

### What if an operator returns Ok with worse fitness?

| Option | Description | Selected |
|--------|-------------|----------|
| Revert to the original | Local search never worsens an offspring | ✓ |
| Trust the operator | Keep whatever it returns | |
| Trust, but log a warning | Keep it and emit a ga_events warning | |

### How should stale fitness be caught?

| Option | Description | Selected |
|--------|-------------|----------|
| Debug-only check | `debug_assert!` after one re-evaluation in debug builds | ✓ |
| Always re-evaluate | One extra evaluation per candidate | |
| Document only | Trust the implementer | |

---

## HillClimbing type support

### Which types should it support?

| Option | Description | Selected |
|--------|-------------|----------|
| Range<f64> and Range<f32> | Safe downcast on the engine path | ✓ |
| Range<f64> only | Strictly the requirements | |
| f64, f32 and MultiRange | Widest coverage | |

### When should an unsupported type be reported?

| Option | Description | Selected |
|--------|-------------|----------|
| At build() | ConfigurationError before any evaluation | ✓ |
| On the first call | LocalSearchError during the run | |

---

## Custom operator example

### Which problem?

| Option | Description | Selected |
|--------|-------------|----------|
| N-Queens | Min-conflicts swap operator; known optimum | ✓ |
| Small TSP with 2-opt | Overlaps with Phase 89 | |
| Extend job_scheduling.rs | No new file, but mixes two lessons | |

### What should it show?

| Option | Description | Selected |
|--------|-------------|----------|
| Plain GA vs memetic GA | Same seed and generations, results side by side | ✓ |
| Memetic run only | Shortest code, API only | |

---

## Claude's Discretion

- Test file layout and the `Probabilistic` RNG source, following the roadmap's recommendations
- Handling of non-finite results, debug-check tolerance, example parameters

## Deferred Ideas

- Apply `FeasibilityRules` to offspring every generation (GitHub #297)
- `HillClimbing` on `MultiRange` chromosomes
