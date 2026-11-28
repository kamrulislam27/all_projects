# DEVELOPMENT_ROADMAP

**Phase:** 0 document  
**Date:** 2026-11-14  
**Note:** Planning only. Implementation starts only after owner approval of Phase 0.

## Phase 0 — Architecture & documentation (CURRENT)

- [x] Compute Control Center architecture doc  
- [x] Session model, status system, timeout confidence, heartbeat protocol  
- [x] Dashboard pages A–G specification  
- [x] Provider research (Kaggle / Colab / generic) with evidence marks  
- [x] Zero-cost analysis  
- [x] Security, risks, feasibility, requirements, architecture  
- [x] Roadmap, acceptance criteria, open questions  
- [x] Continuity files (AGENTS, PROJECT_MEMORY, ROADMAP, TASKS, CHANGELOG)  
- [ ] **Owner review and explicit approval** ← gate  

**Exit criteria:** PHASE_0_ACCEPTANCE_CRITERIA.md all met + owner sign-off.

## Phase 1 — Skeleton control plane (after approval)

Priority order:

1. D1 schema: sessions, workers, deployments, events, alerts  
2. Worker registration + signed heartbeat endpoint  
3. CCC status rollup + timeout engine (confidence enforced)  
4. Dashboard: Compute Sessions + Session Details (read-only live)  
5. Overview cards  
6. Launcher stub registers sessions (keep Launcher independent)  
7. API health probe + deployment eligibility flag  

**Not in Phase 1:** provider policy “verification” claims, DO realtime unless metrics demand.

## Phase 2 — Provider adapters

1. `provider/generic_linux` (full metrics baseline)  
2. `provider/kaggle` — status API + 12h estimate + heartbeats  
3. `provider/colab` — heartbeats + estimate disclaimers  
4. Evidence tests; update marks in GPU_INFRASTRUCTURE_RESEARCH.md  
5. Session timeline events observed vs inferred  

## Phase 3 — Gateway + notifications

1. Gateway reads eligibility; automatic + manual routing rules  
2. Stable client API contract tests  
3. Notification thresholds 60/30/15, heartbeat, API, offline  
4. In-dashboard Notifications page  
5. Monitoring and Logs page  

## Phase 4 — Hardening + live UX

1. SSE (or DO) live updates  
2. Credential rotation UI  
3. Free-tier usage meters (80% warnings)  
4. Optional browser notifications (documented)  
5. Load test heartbeat budgets  

## Phase 5 — Optional expansions (owner decision)

- Additional providers  
- Multi-user roles  
- Email/webhook channels if zero-cost compatible  
- Long-term event retention strategy  

## Explicit non-goals (all phases unless owner reverses)

- Evading provider limits  
- Paid mandatory monitoring  
- Pooling provider GPUs  
- Inbound ports on notebooks as requirement  

## Continuity

Update ROADMAP.md and TASKS.md when phases start. Use `/checkpoint` after significant progress; `/handoff` when switching agents/sessions.
