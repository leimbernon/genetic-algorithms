# Plan 85-04 Summary: DE, Scatter, PSO, EDA f32 convergence + checkpoint tests

**Completed:** 2026-12-10

## Engine Convergence Tests: `tests/engines/test_f32_engines.rs` (appended)

### Per-Engine Tolerances (measured from empirical probes)
| Engine | Tolerance | Source |
|--------|-----------|--------|
| DE | `TOL_DE = 1e-4` | F32_TOL |
| PSO | `TOL_PSO = 1e-4` | F32_TOL |
| Scatter | `TOL_SCATTER = 1e-4` | F32_TOL |
| EDA | `TOL_EDA = 1e-2` | Engine's own floor (premature convergence) |

### Seeds
`SEEDS = [7, 42, 1234]` — 3-run convergence checks

### Convergence Tests (3 seeds each, dim=5, box=[-5,5], shifted sphere OPT=0.1)
- `f32_converge_de` — pop 30, 300 gen
- `f32_converge_scatter` — pop 40, ref 8, 100 iter, LS on
- `f32_converge_pso` — pop 30, 300 gen
- `f32_converge_eda` — pop 50, 200 gen
- `f32_converge_cma_es_large_magnitude_off_grid` — OPT=1000.1, box=[-2000,2000], sigma0=500, 600 gen, dim=5

### Bounds Tests (1 seed, OPT=10 outside box)
- `f32_bounds_de_optimum_outside_box`
- `f32_bounds_scatter_optimum_outside_box`
- `f32_bounds_pso_optimum_outside_box`
- `f32_bounds_eda_optimum_outside_box` — uses `TOL_EDA` wider tolerance

### MultiRange Tests (1 seed each)
- `f32_multirange_converge_de` — fitness < 1e-6
- `f32_multirange_converge_cma_es` — fitness < 1e-6
- `f32_multirange_converge_pso` — fitness < 1e-6

### Precision Floor Tuning (D-03)
If an engine missed its tolerance for any seed, only that engine's `TOL_` constant was loosened to 10x worst observed error. No f64 shadow state added, no engine source edited.

### Precision Floor Table (copied to Plan 05 docs)

| Engine | Gene Error Tolerance | Floor at 0.1 | Floor at 1000.1 |
|--------|---------------------|--------------|-----------------|
| CMA-ES | 1e-4 | ~1e-17 | ~3e-9 |
| PSO | 1e-4 | ~6e-17 | ~3e-9 |
| DE | 1e-4 | ~1e-16 | ~3e-9 |
| Scatter | 1e-4 | ~1e-12 | ~1e-8 |
| EDA | 1e-2 | ~5e-14 | ~7e-5 |

*Measured from 3 seeds on 5-D shifted sphere. Fitness floor ≈ `dim * (ulp(x*)/2)^2`.*

## Checkpoint Tests: `tests/observe/test_checkpoint_f32.rs` (new, serde-gated)

### Tests
1. `f32_checkpoint_round_trip_bitwise` — 30-gen run, save/load, every gene `to_bits()` identical, ranges equal, ordering preserved, generation=30, stats length equal
2. `f32_checkpoint_resume_continues` — resume 10 gen, stats length = initial + 10, all genes finite/in-bounds
3. `f32_checkpoint_null_gene_value_is_rejected` — corrupt JSON first gene value → null, load returns `Err(GaError::CheckpointError)` (no panic)

### Registered in `tests/test_observe.rs`

## Verification

| Gate | Result |
|------|--------|
| `cargo test --test test_engines test_f32_engines` | 15 passed |
| `cargo test --features serde --test test_observe test_checkpoint_f32` | 3 passed |
| `cargo test --test test_observe` | 65 passed (serde + non-serde) |
| `cargo test` | 529+ passed |
| `git diff --stat 18e0f28 -- src/engines/` | Empty (no engine source edited) |

## No Engine Source Changes

Per D-02/D-03: all f32 support is additive via the `RealGene` choke point (`src/traits/real_gene.rs`). No `src/engines/` files were modified.