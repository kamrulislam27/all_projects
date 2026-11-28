# Phase 0 Index

**Project:** KVX — Compute Control Center & Unified Session Monitoring  
**Status:** Draft for owner review — correction pass applied (C-01..C-13)  
**Date:** 2026-11-14  
**Implementation:** **Unauthorized** until explicit owner approval of Phase 0

## Purpose

Phase 0 establishes architecture and documentation only. No implementation, cloud resources, packages, or billing.

## Documents

| # | Document | Purpose |
|---|---|---|
| 1 | [KVX_COMPUTE_CONTROL_CENTER.md](./KVX_COMPUTE_CONTROL_CENTER.md) | **Core:** Compute Control Center architecture, session model, status system, timeouts, heartbeats, dashboard, gateway, providers |
| 2 | [PROJECT_VISION.md](./PROJECT_VISION.md) | Product vision and CCC alignment |
| 3 | [REQUIREMENTS.md](./REQUIREMENTS.md) | Functional and non-functional requirements |
| 4 | [SYSTEM_ARCHITECTURE.md](./SYSTEM_ARCHITECTURE.md) | Component architecture (Launcher + CCC + registries + gateway) |
| 5 | [ZERO_COST_ANALYSIS.md](./ZERO_COST_ANALYSIS.md) | $0 infrastructure options, free-tier limits, degraded mode |
| 6 | [FEASIBILITY_STUDY.md](./FEASIBILITY_STUDY.md) | Feasibility of centralized monitoring on free tier |
| 7 | [GPU_INFRASTRUCTURE_RESEARCH.md](./GPU_INFRASTRUCTURE_RESEARCH.md) | Kaggle/Colab/generic provider research and evidence status |
| 8 | [TECHNOLOGY_STACK_COMPARISON.md](./TECHNOLOGY_STACK_COMPARISON.md) | Stack comparison and recommended choices |
| 9 | [SECURITY_AND_PRIVACY.md](./SECURITY_AND_PRIVACY.md) | Security and privacy controls |
| 10 | [RISKS_AND_LIMITATIONS.md](./RISKS_AND_LIMITATIONS.md) | Risks, provider policy, monitoring limits |
| 11 | [DEVELOPMENT_ROADMAP.md](./DEVELOPMENT_ROADMAP.md) | Post-Phase-0 delivery roadmap |
| 12 | [PHASE_0_ACCEPTANCE_CRITERIA.md](./PHASE_0_ACCEPTANCE_CRITERIA.md) | What Phase 0 must deliver (`[x]` / `[ ]` / `[!]`) |
| 13 | [OPEN_QUESTIONS.md](./OPEN_QUESTIONS.md) | Unresolved questions for owner |
| 14 | [FINAL_PHASE_0_REVIEW_REPORT.md](./FINAL_PHASE_0_REVIEW_REPORT.md) | **Owner review packet** — sections A–G |

## Continuity files (repo root)

| File | Purpose |
|---|---|
| AGENTS.md | Agent operating instructions + slash commands |
| PROJECT_MEMORY.md | Checkpoint / resume / handoff state |
| ROADMAP.md | High-level project phases |
| TASKS.md | Active task list |
| CHANGELOG.md | Change history |

## Architecture anchors

- **KVX Launcher** (independent): starts/stops provider sessions, injects worker agent. Not removed by CCC.
- **KVX Compute Control Center** (new): centralized monitoring of all sessions.
- **KVX API Gateway**: routes only to healthy eligible deployments; stable client API.

## Related commands

Documented in AGENTS.md: `/checkpoint`, `/resume`, `/status`, `/plan`, `/handoff`.
