# GPU_INFRASTRUCTURE_RESEARCH

**Phase:** 0  
**Date:** 2026-11-14 (correction pass: 2026-11-14)  
**Method:** Official provider documentation and official SDK/API schemas preferred. Status marks are evidence-based, not implementation approval.  
**Corrections:** C-05 (consistent evidence labels; Kaggle vs Colab independent policy evaluation)

## 1. Evidence status legend (C-05 — use consistently)

| Label | Meaning |
|---|---|
| **VERIFIED** | Supported by an authoritative source or reproducible test |
| **CONDITIONAL** | Depends on provider policy, configuration, or eligibility |
| **UNVERIFIED** | Insufficient evidence |
| **BLOCKED** | Explicitly disallowed or technically unsupported |

**Feature-level marks** (used in tables for specific capabilities): verified / conditional / unsupported / unverified — same meanings as above (capitalized canonical form preferred in prose).

**Preserve these distinctions everywhere:**

1. Technically possible  
2. Officially documented  
3. Provider-policy permitted  
4. Tested  
5. Approved for KVX integration  

These are **not** interchangeable. A row marked CONDITIONAL for “status API exists” says nothing about permission to serve external inference.

## 2. Kaggle

### 2.1 Published limits (official docs)

| Item | Value | Source | Evidence |
|---|---|---|---|
| CPU/GPU session execution | **12 hours** (documented **maximum**, not a guarantee) | kaggle.com/docs/notebooks | VERIFIED (doc) |
| TPU session | **9 hours** | kaggle.com/docs/notebooks | VERIFIED (doc) |
| Weekly GPU quota | **~30 hours** “or sometimes higher” | kaggle.com/docs/efficient-gpu-usage | VERIFIED (doc) |
| Idle (interactive) | **20 minutes** (notebooks doc) **vs 60 minutes** (GPU tips) — docs disagree | both official pages | **UNVERIFIED** single value |
| Saved disk | 20 GB `/kaggle/working` | notebooks doc | VERIFIED (doc) |
| GPU hardware | Tesla P100 and/or T4 x2 (docs) | notebooks doc | VERIFIED (doc) |

### 2.2 Official programmatic surface (relevant)

| Capability | Evidence | Label for CCC |
|---|---|---|
| Kernel/session status | Kaggle SDK `ApiGetKernelSessionStatus` / `GET /api/v1/kernels/status` — status + failure message | **CONDITIONAL** (status axis only; availability/rate limits apply) |
| Session logs stream | SDK path `/api/v1/kernels/sessions/{id}/logs/stream` | CONDITIONAL (logs) |
| Cancel session | Official CLI/SDK cancel kernel session | CONDITIONAL (stop) |
| `session_timeout_seconds` on kernel push | SDK field; must be lower than global max | CONDITIONAL (estimate input) |
| Public `expires_at` remaining time | **Not found** in status response schema | **UNVERIFIED / absent** |
| GPU metrics API for live session | Not found as dedicated public API; in-session nvidia-smi feasible | CONDITIONAL (worker-side) |

### 2.3 Policy notes — Kaggle external inference (independent of Colab)

| Question | Label | Notes |
|---|---|---|
| Official docs describe how to run a persistent public inference API on free notebooks | **UNVERIFIED** | Not found as an officially blessed pattern |
| Kaggle ToS/AUP permit the intended KVX external serving topology | **UNVERIFIED** | Terms restrict abuse including “server farming” (per official terms; topology fit needs owner review) |
| Technically possible to bind a port / tunnel from a notebook | Technically possible ≠ permitted | Do not treat as approved |
| Tested under current policy | **Not tested** (Phase 0 forbids live sessions) | — |
| Approved for KVX integration | **No** | Owner approval required |

- KVX must not assume notebook execution rights equal a right to a persistent external inference service.  
- **External inference routing for Kaggle: UNVERIFIED → disabled by default** until policy evidence + owner approval.  
- Do not disguise background workloads, bypass usage restrictions, scrape private APIs, or use artificial keepalives (**BLOCKED** by KVX policy).

### 2.4 Kaggle CCC strategy

- Presence: worker heartbeats.  
- Provider axis: kernel status API when available.  
- Timeout: estimate from **labeled base timestamp** + documented 12h maximum → confidence `ESTIMATED` (max ≠ guarantee).  
- Never claim confirmed expiration without a new authoritative field.  
- Serving: Option C default (no external inference routing) until policy VERIFIED/owner-approved.

## 3. Google Colab

### 3.1 Published limits (official FAQ)

| Item | Value | Source | Evidence |
|---|---|---|---|
| Free notebook max run | **At most 12 hours**, depending on availability and usage patterns (documented **maximum**, not a guarantee) | research.google.com/colaboratory/faq.html | VERIFIED (doc) |
| Pro+ continuous execution | Up to **24 hours** with sufficient compute units | FAQ | VERIFIED (doc) |
| Idle timeout | Runtimes time out if idle — **number not published** | FAQ | **UNVERIFIED** (numeric) |
| Max VM lifetime | Enforced — **exact timestamp not published** | FAQ | **UNVERIFIED** (timestamp) |
| Dynamic limits | “Colab does not publish these limits”; fluctuate | FAQ | VERIFIED (doc statement) |
| Free GPU | T4 subject to quota/availability (not guaranteed model) | FAQ / related | VERIFIED (doc) |

### 3.2 Programmatic surface

| Capability | Evidence | Label for CCC |
|---|---|---|
| Public remaining-time / expires_at API | **Not found** | **UNVERIFIED / absent** |
| Public session status API for third-party dashboard | Not found as documented | **UNVERIFIED** |
| In-runtime metrics | nvidia-smi / proc inside runtime | CONDITIONAL |
| Outbound HTTPS from runtime | Generally works; abuse policy applies | CONDITIONAL |

### 3.3 Policy notes — Colab external inference (independent of Kaggle)

| Question | Label | Notes |
|---|---|---|
| Official FAQ documents persistent external inference serving on free Colab | **UNVERIFIED** | FAQ prioritizes interactive use; anti-abuse restrictions apply |
| Colab permits intended KVX external serving topology | **UNVERIFIED** | Must not be inferred from Kaggle results or vice versa |
| Idle termination numeric / exact lifetime | **UNVERIFIED** | Unpublished by Google |
| Tested under current policy | **Not tested** | Phase 0 forbids live sessions |
| Approved for KVX integration | **No** | Owner approval required |

- Closing browser on free tier stops execution soon after (FAQ — VERIFIED doc).  
- Do not use unofficial internal endpoints to scrape remaining time (**BLOCKED** by KVX policy).  
- **External inference routing for Colab: UNVERIFIED → disabled by default.**

### 3.4 Colab CCC strategy

- Presence: worker heartbeats primary.  
- Timeout: often `UNKNOWN`; optional labeled-base + 12h maximum as `ESTIMATED` with strong disclaimer (max not guarantee).  
- No confirmed expiration claim.

## 4. Generic Linux GPU

| Capability | Label | Notes |
|---|---|---|
| Full metrics | VERIFIED *if* operator agent installed (design assumption; not yet tested for KVX) | Still UNVERIFIED **for KVX** until implemented/tested |
| Heartbeats | Same as above | — |
| Operator-defined expiry | CONDITIONAL on host config | Owner host |
| External API serving | CONDITIONAL on owner network/security | Owner responsibility; not a notebook provider |

Easiest provider to instrument fully; still no GPU pooling with notebooks.

## 5. Cross-provider monitoring requirements

| Requirement | Kaggle | Colab | Generic |
|---|---|---|---|
| Isolated adapter | required | required | required |
| field_availability map | required | required | required |
| Outbound heartbeat | required | required | required |
| Timeout confidence UI | required | required (often UNKNOWN) | required |
| No private API scraping | required (**BLOCKED**) | required (**BLOCKED**) | n/a |
| No limit evasion / keepalive | required (**BLOCKED**) | required (**BLOCKED**) | required (**BLOCKED**) |
| External inference routing default | **Disabled** (UNVERIFIED policy) | **Disabled** (UNVERIFIED policy) | Owner-configured |

## 6. Research gaps (do not invent answers)

1. Whether Kaggle will expose authoritative session expiry in a public API (**UNVERIFIED**).  
2. Colab idle timeout numeric value (unpublished — **UNVERIFIED**).  
3. Whether free Colab/Kaggle permit a given external inference topology under current AUP (**UNVERIFIED** — owner policy + re-check terms; evaluate each provider independently).  
4. Stable Colab runtime identity for multi-session dashboards without scraping UI (**UNVERIFIED**).

## 7. References (official)

- https://www.kaggle.com/docs/notebooks  
- https://www.kaggle.com/docs/efficient-gpu-usage  
- https://www.kaggle.com/docs/api  
- Kaggle SDK / kaggle-cli repositories (kernel status, cancel session)  
- https://research.google.com/colaboratory/faq.html  

Secondary blog posts were used only to locate official pages, not as authority for limits.  
**Verification date for cited limits: 2026-11-14.** Re-verify before implementation.

## 8. Conclusion

| Feature | Kaggle | Colab |
|---|---|---|
| Central monitoring via worker | CONDITIONAL → feasible | CONDITIONAL → feasible |
| Provider status axis | CONDITIONAL | UNVERIFIED / limited |
| Confirmed expiration timestamp | UNVERIFIED / not found | UNVERIFIED / not found |
| Estimated expiration | Feasible (labeled base + max) | Feasible, weaker (often UNKNOWN) |
| External inference serving policy | **UNVERIFIED — routing disabled by default** | **UNVERIFIED — routing disabled by default** (independent evaluation) |
| Approved for KVX integration | **No** | **No** |

**No provider marked VERIFIED for authoritative expiration or for external inference serving policy in Phase 0.**
