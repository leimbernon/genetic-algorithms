---
phase: "96"
slug: "clippy-gate-without-default-features"
status: verified
threats_open: 0
asvs_level: 1
created: "2026-12-24"
---

# Phase 96 — Security

CI checks and a macro that produces no code at run time. Grep-depth (L1) check against the plan-time threat models.

## Trust Boundaries

| Boundary | Description | Data Crossing |
|----------|-------------|---------------|
| pull request to CI | the workflows run code from a PR with a GitHub token | the job token |
| docs to contributors | contributors decide which checks to run from these texts | none sensitive |

## Threat Register

| Threat ID | Category | Component | Severity | Disposition | Mitigation / evidence | Status |
|-----------|----------|-----------|----------|-------------|-----------------------|--------|
| T-96-01 | Tampering | a lint job that is green without linting | medium | mitigate | the workflow has the exact command with `-D warnings`; no `continue-on-error`, no added `allow` or `expect` attribute | closed |
| T-96-02 | Elevation of privilege | `clippy_no_default` inheriting `security-events: write` | low | mitigate | job-level `permissions` with `contents: read` only | closed |
| T-96-03 | Tampering | the report-only rule spreading to other metrics | medium | mitigate | `REPORT_ONLY` holds `test_suite_s` alone; fixture cases require exit 1 for the other four | closed |
| T-96-04 | Denial of service | disabled log calls that evaluate expensive arguments | low | mitigate | `if false` in every arm; `arguments_are_accepted_in_every_form_and_never_evaluated` passes | closed |
| T-96-05 | Repudiation | docs or SUMMARY that claim a green CI run nobody has seen | medium | mitigate | 96-02-SUMMARY.md records the PR #302 check as open | closed |
| T-96-06 | Repudiation | a pin edited to hide a changed seeded result | medium | mitigate | no diff in `tests/` since 7bd8e5a | closed |
| T-96-SC | Tampering | dependency installs | high | mitigate | no diff in Cargo.toml or Cargo.lock; the new job uses the actions of the existing job | closed |

## Accepted Risks Log

None.

## Security Audit Trail

| Audit Date | Threats Total | Closed | Open | Run By |
|------------|---------------|--------|------|--------|
| 2026-12-24 | 7 | 7 | 0 | orchestrator (L1 grep) |
