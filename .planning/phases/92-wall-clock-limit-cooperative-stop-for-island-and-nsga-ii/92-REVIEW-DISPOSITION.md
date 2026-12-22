---
phase: 92
review: 92-REVIEW.md
titles: json
findings:
  - id: WR-01
    severity: warning
    disposition: fixed
    title: "The NSGA-II engines now honour a `max_duration_secs` they used to ignore, and the migration notes call this \"opt-in, no change needed\""
  - id: IN-01
    severity: info
    disposition: fixed
    title: "The rustdoc of `IslandGa::termination_cause()` leaves out `CallbackRequested`"
  - id: IN-02
    severity: info
    disposition: fixed
    title: "\"Overshoots the limit by at most one generation\" leaves out initialisation and the final front build"
  - id: IN-03
    severity: info
    disposition: fixed
    title: "`island_error_run_fires_no_end_hook` cannot catch a broken reset"
  - id: IN-04
    severity: info
    disposition: fixed
    title: "The `LogObserver` hook tests assert nothing"
  - id: IN-05
    severity: info
    disposition: fixed
    title: "`island_nsga2_run_honours_the_time_limit` takes its bound from a different run"
  - id: IN-06
    severity: info
    disposition: fixed
    title: "`pub mod run_outcome` adds a second, permanent public path"
open: 0
total: 7
recorded: 2026-12-22T10:45:29.000Z
---

# Phase 92: Code Review Disposition

| Finding | Severity | Disposition | Source |
|---------|----------|-------------|--------|
| WR-01 | warning | fixed | 92-REVIEW-FIX.md |
| IN-01 | info | fixed | 92-REVIEW-FIX.md |
| IN-02 | info | fixed | 92-REVIEW-FIX.md |
| IN-03 | info | fixed | 92-REVIEW-FIX.md |
| IN-04 | info | fixed | 92-REVIEW-FIX.md |
| IN-05 | info | fixed | 92-REVIEW-FIX.md |
| IN-06 | info | fixed | 92-REVIEW-FIX.md |

The five pre-existing defects listed at the end of 92-REVIEW.md were out of scope for this fix run and are not tracked here.

Dispositions: `open` (recorded, not yet triaged), `fixed`, `skipped`, `deferred`.
Set `deferred` by hand and put the reason in the Source cell; both are preserved. A `|` in the reason is kept as prose and escaped on the next run.
Re-running the gate keeps every row it can. A row the current review no longer reports is kept and its Source cell flagged, so a finding does not leave this record silently. ONE exception: when a finding id is REUSED by a different finding, the earlier decision cannot keep a row — the id is taken — and it is dropped. A RECORDED decision (anything but `open`) is named on the console when that happens; a row still at `open` is replaced silently, because `open` records no decision to lose.
