---
phase: 87-pluggable-local-search-foundation
plan: 01
subsystem: engines
tags: [memetic, local-search, refactor, characterisation-test, rust]

requires:
  - phase: 45
    provides: "LocalSearch enum, LocalSearchConfiguration, memetic block in the Ga run loops"
provides:
  - "tests/test_local_search_baseline.rs: 8 seeded fingerprints of the enum HillClimbing path (4 strategies x 2 modes)"
  - "src/engines/ga/memetic.rs: pub(crate) fn apply_local_search, the single local-search call site for both run loops"
affects: [87-02, 87-03, 87-04, 87-05, 87-06, 87-07, 88, 89]

actuals:
  tokens: 6500
  tasks: 2
  commits: 3
plan_head_before: 0768d91b0f956a8656e7d0d4db8a4efcfb3301e5
plan_head_after: 8d0c7bae8a5d6072df1f0ed26e1c5b88080966cb

tech-stack:
  added: []
  patterns:
    - "Characterisation test committed before the refactor, in its own commit touching no src/ file"
    - "Step module under src/engines/ga/ (one-line //! header, use super::*;, pub(crate) fn)"

key-files:
  created:
    - tests/test_local_search_baseline.rs
    - src/engines/ga/memetic.rs
  modified:
    - src/engines/ga/mod.rs

key-decisions:
  - "Extraction moved verbatim: same statements, same cfg gates, same panic on missing fitness fn, same discarded operator result, same single make_rng() draw in the Probabilistic arm"
  - "Baseline is platform-pinned to macos-aarch64 like tests/test_f64_fingerprint.rs; other platforms print SKIPPED"

patterns-established:
  - "memetic::apply_local_search(&mut offspring_buf, &self.configuration, self.fitness_fn.as_ref(), i) is the one call site per run loop; Plan 03 replaces its body"

requirements-completed:
  - LS-06

coverage:
  - id: D1
    description: "Enum HillClimbing seeded behaviour pinned by 8 fingerprints captured on the unmodified tree, still matching after the extraction"
    requirement: LS-06
    verification:
      - kind: unit
        ref: "tests/test_local_search_baseline.rs#local_search_fingerprints_unchanged"
        status: pass
    human_judgment: false
  - id: D2
    description: "Both run loops reach local search through memetic::apply_local_search; the duplicated block no longer exists in mod.rs"
    requirement: LS-06
    verification:
      - kind: other
        ref: "grep -c search_method src/engines/ga/mod.rs == 0; grep -n memetic::apply_local_search lists run_with_callback and run_lexicase_with_callback"
        status: pass
      - kind: integration
        ref: "cargo test --test test_engines (529 passed, incl. lexicase and local_search filters)"
        status: pass
    human_judgment: false
  - id: D3
    description: "Baseline commit precedes every src/engines/ga/ edit and touches no src/ file"
    requirement: LS-06
    verification:
      - kind: other
        ref: "Task 1 ordering command (git merge-base --is-ancestor over git rev-list 0768d91..HEAD -- src/engines/ga/)"
        status: pass
    human_judgment: false

duration: 25min
completed: 2026-12-11
status: complete
---

# Phase 87 Plan 01: Extract Memetic Step Summary

**Eight pre-edit seeded fingerprints of the enum HillClimbing path, then the duplicated memetic block moved verbatim into `memetic::apply_local_search`, called once from each run loop**

## Performance

- **Duration:** about 25 min
- **Tasks:** 2
- **Files modified:** 3 (1 test created, 1 module created, `mod.rs` edited)

## Accomplishments

- Characterisation test `tests/test_local_search_baseline.rs`: one `#[test]`, own binary, one-thread rayon pool per case, captured on the unmodified `src/engines/ga` tree. Stable over 3 consecutive runs before commit.
- `src/engines/ga/memetic.rs` holds the local-search step once. `mod.rs` lost 208 duplicated lines and gained the module declaration and two 6-line calls.
- All 8 fingerprints match after the extraction; goldens, `test_engines` (529 passed), wasm32 check and `--no-default-features` check pass.

## Task Commits

1. **Baseline: pin local search behaviour before extraction** - `731692d` (test). Touches only `tests/test_local_search_baseline.rs`.
2. **Task 1: extract local search step from the standard loop** - `7175065` (refactor)
3. **Task 2: share the local search step with the lexicase loop** - `8d0c7ba` (refactor)

**Baseline commit SHA:** `731692d`. **Capture platform:** `macos-aarch64`. **Plan base:** `0768d91`.

**Plan metadata:** not committed. `.planning/` is gitignored; recorded as skipped_gitignored.

## Files Created/Modified

- `tests/test_local_search_baseline.rs` - 8-case fingerprint guard, `GA_LOCAL_SEARCH_CAPTURE=1` capture mode, `#![cfg(feature = "parallel")]`
- `src/engines/ga/memetic.rs` - `pub(crate) fn apply_local_search<U>(offspring, configuration, fitness_fn, generation)`
- `src/engines/ga/mod.rs` - `pub(crate) mod memetic;` plus two call sites; duplicate blocks deleted

## Decisions Made

None beyond the plan. Table of captured fingerprints is in the test file.

## Deviations from Plan

None - plan executed exactly as written.

The `cmp` of the two original blocks (`0768d91:src/engines/ga/mod.rs` lines 1635-1739 and 2874-2978) reported no difference before the lexicase block was removed. No import became unused, so nothing was moved or silenced.

## Issues Encountered

- `cargo check --target wasm32-unknown-unknown` fails with the default PATH: `/opt/homebrew/bin/cargo` (Homebrew Rust 1.100.1, no wasm32 std) shadows the rustup toolchain that has the target installed. The check passes with the rustup toolchain binaries (`PATH` and `RUSTC` pointing at `~/.rustup/toolchains/stable-aarch64-apple-darwin/bin`). Environment only, no repo change. CI is unaffected.
- The plan's Task 2 verify commands `cargo test --test test_engines lexicase` and `... local_search` were run as written, one filter per run (5 and 15 tests passed).
- `cargo check --no-default-features --lib` shows 8 pre-existing unused-variable warnings (selection, extension, island, gp); none in `src/engines/ga/`.

## Known Stubs

None.

## Threat Flags

None. No new network, auth or file-access surface.

## Next Phase Readiness

- Plan 03 replaces the body of `memetic::apply_local_search`; its signature carries `&GaConfiguration`, `Option<&Arc<FitnessFn<U::Gene>>>` and the absolute generation index.
- Lexicase coverage of the step rests on the byte-identical `cmp` only (no built-in chromosome fills `fitness_values`). Plans 04 and 05 add lexicase tests with a custom operator.
- Fingerprints are enforced only on macos-aarch64. Any later plan that intentionally changes seeded enum results (Plan 03, LS-09 and LS-08) must re-capture with `GA_LOCAL_SEARCH_CAPTURE=1` and record the reason in its CHANGELOG entry.

## Self-Check: PASSED

- `tests/test_local_search_baseline.rs`, `src/engines/ga/memetic.rs` present on disk.
- Commits `731692d`, `7175065`, `8d0c7ba` are ancestors of HEAD; `git rev-list --count 0768d91..HEAD` = 3.
- Acceptance greps: `fn local_search_fingerprints_unchanged` 1, `pub(crate) mod memetic;` 1, `memetic::apply_local_search` 2 calls, `search_method` 0, `self.notify(` 24 = 24 at `0768d91`.

---
*Phase: 87-pluggable-local-search-foundation*
*Completed: 2026-12-11*
