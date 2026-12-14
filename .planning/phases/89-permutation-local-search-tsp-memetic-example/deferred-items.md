# Deferred items (phase 89)

## From 89-02

- `engines::test_f32_engines::f32_converge_eda` failed once in a full `cargo test --features serde` run and passed when rerun in isolation. It is an EDA f32 convergence test unrelated to local search, probably sensitive to the global RNG seed shared across tests in one binary. Not touched by phase 89.
