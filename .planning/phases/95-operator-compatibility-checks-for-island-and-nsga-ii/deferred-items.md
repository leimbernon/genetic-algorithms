# Phase 95 deferred items

Out-of-scope discoveries logged by the executor. Not fixed here.

## Intermittent failure in `test_constraints` (found during 95-01)

- **Test:** `tests/test_constraints.rs` `baldwinian::adaptive_prices_the_refined_objective_on_the_own_violation`
- **Symptom:** `assertion left == right failed; left: Some("generation 0: fitness 23.2..., expected 16.4...")`
- **Seen:** 2 times on `milestone/v3.2.0` after the 95-01 commits (once inside a full `cargo test`, once in a loop of single-suite runs).
- **Not reproduced:** 25 consecutive runs of the same suite on the 95-01 branch, and 25 of 25 on the base commit 4ddae1f. The full `cargo test` and `cargo test --features serde` pass on the final 95-01 HEAD.
- **Why out of scope:** the test drives `Ga` with a `Range` chromosome, baldwinian local search and constraints. Plan 95-01 edits none of that (`git diff 4ddae1f -- src/engines/ga` is empty) and does not touch the test file.
- **Suggested follow-up:** a seed or global-RNG ordering check in that test, outside phase 95.
