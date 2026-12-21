---
phase: 90-msrv-raise-to-1-95
plan: 03
subsystem: docs
tags: [changelog, readme, msrv, documentation]
requires: ["90-01", "90-02"]
provides:
  - "CHANGELOG 3.2.0 Unreleased section with the MSRV 1.95 call-out block"
  - "README user-facing MSRV line plus policy sentence; Prerequisites >= 1.95"
  - "No 1.81 reference left in README, CONTRIBUTING, docs/ or Cargo.toml"
  - "docs/gp.md tells users to add serde_stacker to their own dependencies"
affects: []
tech-stack:
  added: []
  patterns: []
key-files:
  created: []
  modified:
    - CHANGELOG.md
    - README.md
    - CONTRIBUTING.md
    - docs/getting-started.md
    - docs/TESTING.md
    - docs/DEVELOPMENT.md
    - docs/gp.md
key-decisions:
  - "CHANGELOG block also mentions the stable-clippy lint fixes and rust-clippy.yml move from 90-02 (optional bullet in the plan)"
  - "Historical CHANGELOG entries and README 3.0.0 version strings left untouched (out of scope)"
requirements-completed: [MSRV-03]
duration: 10min
completed: 2026-12-21
status: complete
actuals:
  tokens: 1500
  tasks: 2
  commits: 2
plan_head_before: ff4f1468f40cc100f7cc392b3c4fd8a63fb4bf98
plan_head_after: 1c5f19dcfb1c5a4001b5c15ce458230b74baa45a
commits: 2
---

# Phase 90 Plan 03: MSRV announcement in CHANGELOG, README and docs Summary

**CHANGELOG opens with a `## [3.2.0] - Unreleased` MSRV block (1.81.0 to 1.95, stay on 3.1.x, msrv.yml, serde_stacker no longer bundled), README states the MSRV and its policy, and every stale 1.81 reference is now 1.95.**

## Tasks

| Task | Name | Commit |
|------|------|--------|
| 1 | CHANGELOG 3.2.0 MSRV entry and README MSRV lines | 9fc1424 |
| 2 | Replace stale 1.81 references; serde_stacker note in docs/gp.md | 1c5f19d |

## What changed

- CHANGELOG.md: new `## [3.2.0] - Unreleased` section, first block `### Changed — MSRV raised to 1.95 (GitHub #299, Phase 90)` with the four D-09 statements plus a bullet on the stable clippy job and the `is_multiple_of` lint fixes (90-02).
- README.md: "Minimum supported Rust version: 1.95." and the policy sentence after the first install snippet; Prerequisites now Rust `>= 1.95`; serde feature comment reworded so it no longer claims bundled stack-safe serialization. No badge added.
- CONTRIBUTING.md, docs/getting-started.md (3 places), docs/TESTING.md, docs/DEVELOPMENT.md: 1.81.0 replaced with 1.95.
- docs/gp.md: serde_stacker advice now says the `serde` feature does not pull it in; add it to your own `[dependencies]`.

## Verification

Both Task 1 and the Task 2 automated verify commands exit 0. `grep -c '1\.81'` across README, CONTRIBUTING, docs files and Cargo.toml is 0. Only docs files were touched; no source, manifest or workflow file.

## Deviations from Plan

None - plan executed exactly as written.

## Known Stubs

None.

## Threat Flags

None.

## Self-Check: PASSED

- Commits 9fc1424 and 1c5f19d are ancestors of HEAD; all seven modified files exist.
