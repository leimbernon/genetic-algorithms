---
phase: 89
review: 89-REVIEW.md
critical: 0
warning: 2
info: 4
---

# Phase 89 — Review Disposition

| ID | Severity | Summary | Disposition |
|----|----------|---------|-------------|
| WR-01 | warning | Example doc says HC default neighbourhood is swap; actual default is TwoOpt | open |
| WR-02 | warning | `max_no_improve` (500) cuts full BestImprovement passes short for n ≥ 33 (TwoOpt) | open |
| IN-01 | info | `move_count` unchecked `n*(n-1)` overflows 32-bit usize at very large n | open |
| IN-02 | info | Docs mention "or-opt", not implemented | open |
| IN-03 | info | TSP "beats plain" tests accept any of 10 seeds; init uses unseeded global RNG | open |
| IN-04 | info | `Instant::now() - 1s` in tests can panic on just-booted host | open |
