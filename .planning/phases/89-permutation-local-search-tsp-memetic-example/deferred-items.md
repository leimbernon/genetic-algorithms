# Deferred items (phase 89)

## From 89-02

- `engines::test_f32_engines::f32_converge_eda` failed once in a full `cargo test --features serde` run and passed when rerun in isolation. It is an EDA f32 convergence test unrelated to local search, probably sensitive to the global RNG seed shared across tests in one binary. Not touched by phase 89.

## From 89-07

- `cargo clippy --all-targets --all-features` still reports warnings in test files that predate phase 89 (none in `src/`, `examples/`, `benches/` or any phase 89 file): `tests/operations/test_f32_bounds.rs` and `test_f32_coverage.rs` (redundant `i32` casts, `clone` on a `Copy` type, needless range loops), `tests/observe/observer/test_local_search.rs` and `tests/observe/test_checkpoint_f32.rs` (unused imports), `tests/engines/test_local_search_stats.rs` (redundant import, unused `rand::Rng`, never-used `call_count`, function call inside `expect`; added in 527c0a1 / 7b61021), and the manifest warning `unused dependency serde_stacker`. Out of scope for phase 89; fixing them would also churn files unrelated to permutation local search.
- 89-07 fixed one pre-existing hard error in the same gate: `tests/observe/visualization/test_visualization.rs` lacked `local_search` in two `GenerationStats` literals (E0063 under `--all-features`).
