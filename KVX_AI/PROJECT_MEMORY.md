# PROJECT_MEMORY.md — KVX

**Updated:** 2026-11-14

## Snapshot

| Field | Value |
|---|---|
| Phase | 0 — Architecture & documentation |
| Status | Correction pass C-01..C-13 complete; **awaiting owner review** |
| Architecture anchors | KVX Launcher (independent) + Compute Control Center + Gateway |
| Providers | Kaggle (conditional), Colab (conditional), Generic Linux (unverified) |
| Cost policy | $0 mandatory; billing off; optional paid documented-only |
| Implementation | **Not started** (by design; **unauthorized**) |
| Inference networking | Options A/B/C unresolved; default C (disabled routing) |
| Evidence labels | VERIFIED \| CONDITIONAL \| UNVERIFIED \| BLOCKED |

## Key decisions (Phase 0)

1. CCC is centralized monitoring plane; does not replace Launcher.  
2. Four status axes are never interchangeable.  
3. **Two-field status:** 10 lifecycle states + separate expiry_warning (C-07).  
4. Timeout confidence: CONFIRMED | ESTIMATED | UNKNOWN; no invented exact expiry; max ≠ guarantee.  
5. Worker connectivity is outbound-first (no required inbound port).  
6. Gateway routes only when healthy + fresh + `inference_routable`; fail closed (C-04).  
7. Dashboard pages A–G; all providers; in-dashboard notifications first.  
8. Cloudflare free tier target; degraded mode on quota exhaustion (C-06).  
9. Secrets: references ≠ secrets; KV not vault; revocation has max propagation window (C-01/C-03).  
10. Kaggle and Colab external inference serving evaluated **independently**; both UNVERIFIED → routing disabled by default (C-05).

## Checkpoints

### CP-2026-11-14-03 (Micro-update: Section G IDs + Q-01 alignment)

- **Done:** Final report §G lists all Q-01..Q-24 (Q-17/Q-24 explicit); Q-01 options=rec (**5**); acceptance §G aligned; all 24 approvals **PENDING**; links OK.
- **Blockers:** Owner approval gate unchanged.
- **Next:** Owner review per FINAL_PHASE_0_REVIEW_REPORT.md §G.
- **Implementation:** Still **unauthorized**.

### CP-2026-11-14-02 (Correction pass complete)

- **Done:** C-01..C-13 applied across phase0 suite; link verification; acceptance criteria rewritten with `[x]`/`[ ]`/`[!]`; OPEN_QUESTIONS restructured (Q-01..Q-17 preserved, Q-18..Q-24 added); FINAL_PHASE_0_REVIEW_REPORT.md written; continuity updated.
- **Blockers:** None technical; **owner approval gate** (Q-16/Q-24).
- **Next:** Owner reads final report → answers OPEN_QUESTIONS → Approve Phase 0 or request changes.
- **Files:** See CHANGELOG.md.

### CP-2026-11-14-01 (Phase 0 docs complete)

- **Done:** Full Phase 0 document set under `docs/phase0/`; continuity files created; provider research embedded; acceptance criteria defined.
- **Blockers:** None technical; **owner approval gate**.
- **Next:** Superseded by CP-2026-11-14-02 for correction work.

## Handoff

**Goal:** Deliver Phase 0 architecture docs for Compute Control Center without implementation.

**Done:**

- `docs/phase0/` 15 documents including FINAL_PHASE_0_REVIEW_REPORT.md  
- AGENTS.md, PROJECT_MEMORY.md, ROADMAP.md, TASKS.md, CHANGELOG.md  
- Corrections C-01..C-13 (secrets, networking, evidence labels, degraded mode, lifecycle/expiry, timestamps, zero-cost policy, acceptance marks)  
- Research: Kaggle 12h/9h TPU, ~30h weekly GPU quota, status API present, no expires_at found; Colab 12h free published, idle unpublished, no remaining-time API found; Cloudflare free quotas documented (verify dates 2026-11-14)  

**Not done (intentional):**

- Implementation, cloud resources, credentials, billing  
- Live verification of provider APIs  
- Owner policy decision on external inference topology (Q-02/Q-18)  
- Signature algorithm approval (Q-19); revocation window approval (Q-20)  

**Exact next action:**

1. Owner reads `docs/phase0/FINAL_PHASE_0_REVIEW_REPORT.md` (sections A–G).  
2. Owner answers OPEN_QUESTIONS.md (especially Q-02/Q-18, Q-16, Q-17, Q-24).  
3. If **Approve Phase 0**: authorize Phase 1 per DEVELOPMENT_ROADMAP.md (schema + heartbeat + sessions page; default networking option C).  
4. If **Request changes**: list C-ids/sections; agent edits docs only; re-run consistency check; STOP again.  

**Risks to carry forward:** D1 write budget; provider AUP; estimate honesty UI; free-tier probe limits; degraded-mode UX; no confirmed provider expiry APIs.

## Slash command state

| Command | Last result |
|---|---|
| /checkpoint | CP-2026-11-14-03 written |
| /status | Phase 0 docs + micro-update complete; gate = owner approval; 24/24 questions PENDING |
| /plan | Phase 1+ blocked on approval (Q-16/Q-24) |
| /handoff | Section above current |
| /resume | From CP-2026-11-14-02 if needed |
