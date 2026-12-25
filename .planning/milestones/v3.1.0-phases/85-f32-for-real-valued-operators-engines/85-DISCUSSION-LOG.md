# Phase 85: f32 for Real-Valued Operators & Engines - Discussion Log

> **Audit trail only.** Do not use as input to planning, research, or execution agents.
> Decisions are captured in CONTEXT.md — this log preserves the alternatives considered.

**Date:** 2026-12-10
**Phase:** 85-f32-for-real-valued-operators-engines
**Areas discussed:** Non-finite handling, Engine precision floor, Coverage test scope, Multi-range bounds

---

## Non-finite handling

| Option | Description | Selected |
|--------|-------------|----------|
| Keep old gene value | Discard the bad value and keep the previous valid value; nothing panics or aborts | ✓ |
| Clamp to nearest bound | +inf becomes hi, -inf becomes lo; NaN needs a fallback | |
| Return GaError | Strictest; the run stops on the first non-finite gene | |

**User's choice:** Keep old gene value

## Engine precision floor

| Option | Description | Selected |
|--------|-------------|----------|
| Loosen per engine + document | Tune tolerance empirically, record the floor in rustdoc; f64 shadow state is a follow-up | ✓ |
| Add f64 shadow state now | Engines keep an f64 copy of the genes; bigger change | |
| You decide | Planner and executor decide | |

**User's choice:** Loosen per engine + document

## Coverage test scope

| Option | Description | Selected |
|--------|-------------|----------|
| f32 + f64 only | Fits #293 scope | ✓ |
| f32, f64 + i32/i64 | Also integer Range types | |

**User's choice:** f32 + f64 only

## Multi-range bounds

| Option | Description | Selected |
|--------|-------------|----------|
| Mirror f64: first entry | Consistent with f64; limitation documented | ✓ |
| Envelope of all entries | min lo / max hi; f32 would differ from f64 | |

**User's choice:** Mirror f64: first entry

## Claude's Discretion

- Mechanism for catching a missing operator in the coverage test
- Per-engine tolerance values, f32 benchmark choice, location of the non-finite guard

## Deferred Ideas

- f64 shadow state for f32 engines (future milestone, if needed)
- Integer Range types in the coverage matrix
