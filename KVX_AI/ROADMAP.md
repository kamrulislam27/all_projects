# ROADMAP.md — KVX

High-level phases (details: `docs/phase0/DEVELOPMENT_ROADMAP.md`).

| Phase | Name | Status |
|---|---|---|
| 0 | Architecture & documentation (Compute Control Center) + correction pass C-01..C-13 | **Ready for owner review** — see `docs/phase0/FINAL_PHASE_0_REVIEW_REPORT.md` |
| 1 | Skeleton control plane (D1, heartbeats, status, sessions UI) | Not started (blocked on approval) |
| 2 | Provider adapters (generic, Kaggle, Colab) | Not started |
| 3 | Gateway routing + notifications | Not started (inference networking default option C until Q-18 decided) |
| 4 | Hardening + live UX + usage meters | Not started |
| 5 | Optional expansions | Parked |

## Gate

Phase 1+ requires **explicit owner approval** of Phase 0 (`docs/phase0/FINAL_PHASE_0_REVIEW_REPORT.md` + `PHASE_0_ACCEPTANCE_CRITERIA.md`). **Implementation is currently unauthorized.**

## Never (unless owner reverses)

- Limit evasion / keep-alive abuse  
- Paid mandatory monitoring  
- GPU pooling across providers  
- Removing KVX Launcher  
