# OPEN_QUESTIONS

**Date:** 2026-11-14 (correction pass: 2026-11-14)  
**Owner decision or further research required.**  
**Rule:** No Phase 0 document invents answers to these.

**Columns:** Status (`OPEN` / `RESEARCH` / `BLOCKED` / `DECIDED`) · Options · Working recommendation (not a decision) · Owner approval (`PENDING` / `APPROVED` / `REJECTED`).

**Required-unresolved (must stay open until owner acts):** concurrent sessions · Kaggle/Colab inference policy · timeout authority · event retention · browser notifications · provider expiry APIs · session identity · networking method · SSE vs DO · heartbeat persistence · token/API-key design · Launcher registration · billing ever · initial scope · signature algorithm · revocation window · Phase 1 slice.

## A. Product / policy

| ID | Question | Status | Options | Recommendation (not a decision) | Owner approval |
|---|---|---|---|---|---|
| Q-01 | Target concurrent session count (5 / 10 / 20 / 50)? | OPEN | **5** · 10 · 20 · 50 · other | Start at **5** (fits free-tier write budget; raise later if needed) | PENDING |
| Q-02 | Owner policy on external inference endpoints on Kaggle/Colab given AUP risk? | OPEN | Allow · Deny · Case-by-case | **Deny until VERIFIED policy evidence** (routing disabled by default) | PENDING |
| Q-03 | Should EXPIRING_SOON hard-block gateway routing at 15m or warn only? | OPEN | Hard block · Warn only · Configurable | Configurable; default warn + short TTL eligibility | PENDING |
| Q-04 | Event retention days on D1 free tier? | OPEN | 7 · 14 · 30 · other | 14 days initially | PENDING |
| Q-05 | Browser notification permission UX wanted in a later phase? | OPEN | Yes · No · Later | Later phase; not Phase 0/1 | PENDING |

## B. Provider research

| ID | Question | Status | Options | Recommendation | Owner approval |
|---|---|---|---|---|---|
| Q-06 | Will Kaggle expose authoritative `expires_at` in a public API? | RESEARCH | Wait · Approximate only | Not found (2026-11-14); keep estimates labeled | PENDING |
| Q-07 | Colab idle timeout numeric value? | RESEARCH | Unpublished | Unpublished by Google; display UNKNOWN | PENDING |
| Q-08 | Stable Colab runtime identity without UI scraping? | RESEARCH | Official API · Worker self-id · None | Prefer official API if it appears; else worker-generated id | PENDING |
| Q-09 | Does current Kaggle/Colab ToS allow the intended KVX topology? | RESEARCH | Re-verify terms before production | Evaluate Kaggle and Colab **independently**; both UNVERIFIED for serving | PENDING |

## C. Architecture

| ID | Question | Status | Options | Recommendation | Owner approval |
|---|---|---|---|---|---|
| Q-10 | SSE-only vs Durable Objects for live dashboard? | OPEN | SSE only · DO + SSE · Poll fallback | Decide after Phase 1 metrics; start SSE | PENDING |
| Q-11 | Heartbeat: pure upsert vs upsert + capped ring? | OPEN | Upsert only · Upsert + ring | Upsert + small ring (N≈20–50) | PENDING |
| Q-12 | Gateway client auth model (API key vs JWT)? | OPEN | API key · JWT · mTLS | API key first (simpler); separate from dashboard auth | PENDING |
| Q-13 | How does Launcher register sessions if Launcher runs outside Cloudflare? | OPEN | Direct Workers API · Local file · Pull | Direct Workers API with registration token | PENDING |
| Q-18 | Inference networking method (C-04)? **Critical architecture decision** | OPEN | **A** provider-reachable endpoint · **B** worker-initiated outbound tunnel · **C** no external inference routing | **C by default** until A/B owner-approved + policy VERIFIED | PENDING |
| Q-19 | Heartbeat signature algorithm? | OPEN | Ed25519 · HMAC-SHA256 | Ed25519 proposed (public verify); HMAC fallback; **not approved** | PENDING |
| Q-20 | Revocation max propagation window? | OPEN | ≤5s · ≤30s · ≤60s | Candidate ≤60s; must be documented, not claimed instantaneous | PENDING |
| Q-21 | Session identity model (stable id across reconnects)? | OPEN | Provider id · Worker uuid · Composite | Composite: provider_session_id + worker_id when available | PENDING |
| Q-22 | Client token design for gateway (API key vs signed JWT vs both)? | OPEN | See Q-12 | Align with Q-12 decision | PENDING |

## D. Zero-cost / billing

| ID | Question | Status | Options | Recommendation | Owner approval |
|---|---|---|---|---|---|
| Q-14 | Confirm Cloudflare account keeps billing disabled permanently for this project? | OPEN | Yes permanently · Case-by-case | **Yes — permanently disabled** unless separate written approval | PENDING |
| Q-15 | Acceptable probe interval if free-tier pressure appears? | OPEN | 30s · 60s · 120s · adaptive | Adaptive with documented floors; never silent unlimited | PENDING |
| Q-23 | Is any optional paid upgrade ever acceptable? | OPEN | Never · Document-only · Owner may approve later | Document-only in Phase 0; never a dependency | PENDING |

## E. Process / scope

| ID | Question | Status | Options | Recommendation | Owner approval |
|---|---|---|---|---|---|
| Q-16 | Ready for owner approval of Phase 0? | OPEN | Approve · Revise · Reject | Owner reviews FINAL_PHASE_0_REVIEW_REPORT.md | PENDING |
| Q-17 | Which Phase 1 slice first: generic Linux vs Kaggle-only pilot? | OPEN | Generic Linux · Kaggle · Both thin | Generic Linux first (full metrics, no provider policy risk) | PENDING |
| Q-24 | Initial Phase 1 scope boundary (docs-only vs first slice)? | OPEN | Approve Phase 0 docs only · Authorize Phase 1 | **Phase 0 docs only until explicit authorization** | PENDING |

## Status summary

| Status | Count | Notes |
|---|---|---|
| OPEN | majority | Owner decisions required |
| RESEARCH | Q-06..Q-09 | Cannot invent answers; re-verify over time |
| DECIDED | none yet | No owner decisions recorded |
| Owner approvals | **all PENDING** | Implementation remains **unauthorized** |
