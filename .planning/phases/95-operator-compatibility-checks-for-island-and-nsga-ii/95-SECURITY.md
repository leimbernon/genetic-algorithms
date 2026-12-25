---
phase: "95"
slug: "operator-compatibility-checks-for-island-and-nsga-ii"
status: verified
threats_open: 0
asvs_level: 1
created: "2026-12-24"
---

# Phase 95 — Security

Library with no network, file or authentication surface. Grep-depth (L1) check against the plan-time threat models.

## Trust Boundaries

| Boundary | Description | Data Crossing |
|----------|-------------|---------------|
| user configuration to engine | operator choices, including defaults the user never set | none sensitive |
| library trait to downstream crates | a change to `LinearChromosome` reaches every custom chromosome | none sensitive |
| docs to users | users choose operators from these texts | none sensitive |

## Threat Register

| Threat ID | Category | Component | Severity | Disposition | Mitigation / evidence | Status |
|-----------|----------|-----------|----------|-------------|-----------------------|--------|
| T-95-01 | Tampering | `validate()` accepts operators that corrupt permutations | medium | mitigate | `U::check_operators` at the end of `validate()` in the three engines; 16 `operator_compat_*` tests | closed |
| T-95-02 | Denial of Service | custom chromosomes that stop compiling | medium | mitigate | default body, no new bound; `check_operators_custom_chromosome_without_operator_compat_builds_on_the_three_engines` | closed |
| T-95-03 | Repudiation | a custom type with only `OperatorCompat` looks protected | low | mitigate | `check_operators_does_not_see_a_type_with_only_operator_compat`, and the docs of T-95-04 | closed |
| T-95-04 | Repudiation | docs that imply every chromosome or engine is checked | medium | mitigate | the limit is in the rustdoc of both traits, docs/traits.md and MIGRATION.md; the unchecked engines are in docs/multi_objective.md | closed |
| T-95-05 | Tampering | operator lists in the docs differ from the code | low | mitigate | compared with `valid_crossovers` and `valid_mutations` in 95-02 and in the code review | closed |
| T-95-06 | Repudiation | a pin edited to hide a changed result | medium | mitigate | no diff in the pin and golden files since daba8a6 | closed |
| T-95-SC | Tampering | dependency installs | high | mitigate | no diff in Cargo.toml or Cargo.lock | closed |

## Accepted Risks Log

None.

## Security Audit Trail

| Audit Date | Threats Total | Closed | Open | Run By |
|------------|---------------|--------|------|--------|
| 2026-12-24 | 7 | 7 | 0 | orchestrator (L1 grep) |
