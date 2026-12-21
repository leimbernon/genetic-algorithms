---
phase: 91
review: 91-REVIEW.md
titles: json
findings:
  - id: CR-01
    severity: critical
    disposition: fixed
    title: "Adaptive re-pricing corrupts fitness learned by Baldwinian local search"
  - id: CR-02
    severity: critical
    disposition: fixed
    title: "A NaN violation under the feasibility rules gives infinite fitness, which panics selection and makes checkpoints unloadable"
  - id: WR-01
    severity: warning
    disposition: fixed
    title: "After a resume or second run, an infeasible stored best reports its raw objective"
  - id: WR-02
    severity: warning
    disposition: fixed
    title: "A second run still penalises twice when the chromosome evaluates itself"
  - id: WR-03
    severity: warning
    disposition: fixed
    title: "Rounding in the re-pricing counts as progress and delays the stagnation stop"
  - id: WR-04
    severity: warning
    disposition: fixed
    title: "Infeasible individuals tie when the worst feasible fitness is large"
  - id: WR-05
    severity: warning
    disposition: fixed
    title: "A resume on an engine that has already run keeps the old Adaptive coefficient"
  - id: WR-06
    severity: warning
    disposition: fixed
    title: "Several parts of the fix can be removed without any test failing"
  - id: IN-01
    severity: info
    disposition: fixed
    title: "Under the rules a feasible individual with NaN fitness becomes the best and cannot be replaced"
  - id: IN-02
    severity: info
    disposition: fixed
    title: "The guide states the coefficient bounds too strongly"
open: 0
total: 10
recorded: 2026-12-21T17:15:25.000Z
---

# Phase 91: Code Review Disposition

| Finding | Severity | Disposition | Source |
|---------|----------|-------------|--------|
| CR-01 | critical | fixed | 91-REVIEW-FIX.md |
| CR-02 | critical | fixed | 91-REVIEW-FIX.md |
| WR-01 | warning | fixed | 91-REVIEW-FIX.md |
| WR-02 | warning | fixed | 91-REVIEW-FIX.md |
| WR-03 | warning | fixed | 91-REVIEW-FIX.md |
| WR-04 | warning | fixed | 91-REVIEW-FIX.md |
| WR-05 | warning | fixed | 91-REVIEW-FIX.md |
| WR-06 | warning | fixed | 91-REVIEW-FIX.md |
| IN-01 | info | fixed | 91-REVIEW-FIX.md |
| IN-02 | info | fixed | 91-REVIEW-FIX.md |

Dispositions: `open` (recorded, not yet triaged), `fixed`, `skipped`, `deferred`.
Set `deferred` by hand and put the reason in the Source cell; both are preserved. A `|` in the reason is kept as prose and escaped on the next run.
Re-running the gate keeps every row it can. A row the current review no longer reports is kept and its Source cell flagged, so a finding does not leave this record silently. ONE exception: when a finding id is REUSED by a different finding, the earlier decision cannot keep a row — the id is taken — and it is dropped. A RECORDED decision (anything but `open`) is named on the console when that happens; a row still at `open` is replaced silently, because `open` records no decision to lose.
