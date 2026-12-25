# Phase 89: Permutation Local Search & TSP Memetic Example - Discussion Log

> **Audit trail only.** Do not use as input to planning, research, or execution agents.
> Decisions are captured in CONTEXT.md — this log preserves the alternatives considered.

**Date:** 2026-12-14
**Phase:** 89-Permutation Local Search & TSP Memetic Example
**Areas discussed:** Delta hook contract, build() guard reach, Search budget and defaults, TSP example and benchmark

---

## Delta hook contract

| Question | Options | Selected |
|----------|---------|----------|
| Delta return value | Fitness change / Improvement / New fitness | Fitness change |
| Penalties active | Ignore the hook / Reject at build() / User's responsibility | Ignore the hook |
| Drift | Re-evaluate once / Trust the deltas | Re-evaluate once |
| Counting | Separate field / Not counted / Fold into evaluations | Separate field (`delta_evaluations`) |

## build() guard reach

| Question | Options | Selected |
|----------|---------|----------|
| Guard scope | Trait method / Enum variants only | Trait method (`requires_permutation`) |
| Permutation types | Unique + opt-in / UniqueChromosome only | Unique + opt-in (`is_permutation_encoding`) |

## Search budget and defaults

| Question | Options | Selected |
|----------|---------|----------|
| HC budget | Moves evaluated / Improvement steps / Full passes | Moves evaluated |
| HC default | TwoOpt + First / Mixed + First / Swap + First | TwoOpt + First |
| SA cooling | Derived, rate optional / Explicit rate only | Derived, rate optional |
| SA T0 χ₀ | Tune in benchmark (start 0.4) / Fixed 0.3 / Fixed 0.5 | Tune in benchmark |

## TSP example and benchmark

| Question | Options | Selected |
|----------|---------|----------|
| Examples | One, closes #153 / Two examples | One (`tsp_local_search`) |
| Instance | Cities on a circle / berlin52 / 20 hand-placed | Cities on a circle |
| Variants | GA / HC / SA+delta, or GA vs HC only | GA / HC / SA+delta |
| Fairness | Generations + report evals / Also equal evaluations / Generations only | Generations + report evals |

## Claude's Discretion

Hook trait shape, remaining config names/defaults, instance size, test layout, bench file name.

## Deferred Ideas

None.

## Notes

Two possible Phase 88 defects in `src/engines/ga/memetic.rs` were noted during scouting: `improved` counts unchanged candidates (line 250), and `Instant::now()` is not wasm-gated (line 153). Recorded in CONTEXT.md code_context.
