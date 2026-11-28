# FEASIBILITY_STUDY

**Phase:** 0  
**Date:** 2026-11-14

## 1. Question

Can KVX provide centralized, accurate monitoring of Kaggle and Colab sessions at $0 mandatory cost, without preventing expiration and without policy workarounds?

## 2. Summary verdict

| Area | Verdict | Notes |
|---|---|---|
| Central dashboard of all sessions | **Feasible** | Worker heartbeats + registration; no provider API required for presence |
| Distinguish four status axes | **Feasible** | Design required; provider axis partial |
| Remaining-time countdown | **Feasible with honesty** | Estimates common; confirmed rare |
| Exact provider expiration | **Not feasible today** | No public authoritative expiry timestamp found for Kaggle/Colab status APIs |
| API health / gateway eligibility | **Feasible** | Standard HTTP health from control plane |
| Outbound-only workers | **Feasible** | HTTPS push/poll; no inbound port required |
| $0 Cloudflare hosting | **Feasible with limits** | Write discipline required (see ZERO_COST_ANALYSIS.md) |
| Persistent always-on inference | **Not a Phase 0 goal** | Policy + 12h class limits; owner accepts temporary sessions |

## 3. Feasibility by capability

### 3.1 Which sessions are running / stopped / initializing
- **How:** Worker heartbeat + launcher registration + graceful stop + optional provider status API.  
- **Kaggle:** Official kernel status API helps (queued/running/complete/failure).  
- **Colab:** No equivalent public remaining-time/status API found for expiration; rely on worker presence primarily.  
- **Risk:** Worker dies without provider signal → UNRESPONSIVE then OFFLINE by policy.

### 3.2 Approaching timeout / remaining time
- **Confirmed expiry:** Not available from public provider APIs researched.  
- **Estimated expiry:** `started_at + documented_cap` (Kaggle 12h CPU/GPU; Colab “at most 12h” free) with confidence `estimated`.  
- **Idle risk:** Kaggle docs disagree 20 vs 60 min; Colab idle numeric unpublished → notes/unknown, not fake exact.  
- **Verdict:** High-value monitoring **if** UI enforces confidence badges.

### 3.3 Models per session / API responding
- **How:** Worker reports model/runtime; Monitoring probes `/health` and optional inference.  
- **Verdict:** Fully feasible independent of provider.

### 3.4 Worker connected / last report
- **How:** Heartbeat protocol §6 CCC doc.  
- **Verdict:** Feasible; core of presence model.

### 3.5 Deployments available for API
- **How:** Deployment Registry + eligibility algorithm.  
- **Verdict:** Feasible; Gateway must consult CCC health.

## 4. Provider feasibility matrix

| Capability | Kaggle | Colab | Generic Linux |
|---|---|---|---|
| Start session via official/semi-supported path | Conditional (Kaggle API kernels) | Conditional (manual/runtime; no free official start API equivalent) | Verified if operator controlled |
| Session status API | Conditional (kernel status) | Unverified / limited | Operator-defined |
| Documented max session length | 12h (9h TPU) published | 12h free published (not a guarantee) | Operator-defined |
| Exact expires_at API | Not found | Not found | Optional if host provides |
| GPU metrics from inside session | Feasible (nvidia-smi) | Feasasible (nvidia-smi) | Feasible |
| Outbound network for heartbeats | Conditional (internet must be enabled; policy) | Conditional (egress generally works; abuse policy) | Feasible |
| Persistent external inference service | Policy-risk / conditional | Policy-risk / conditional | Feasible if owner host |
| Combine GPU with other provider | Not applicable — forbidden by KVX design | Same | Same |

## 5. Technical feasibility (control plane)

| Concern | Assessment |
|---|---|
| Unified data model | Feasible with field_availability map |
| Status rollup | Feasible; needs clear priority rules (implemented in design) |
| Timeout engine | Feasible; confidence column mandatory |
| Heartbeat scale (dozens of workers) | Feasible on free tier with upserts |
| Live dashboard | WS/SSE on Workers possible; DO optional |
| Security | Standard token + signature model feasible |
| Launcher + CCC split | Feasible; shared registries only |

## 6. Economic feasibility

- Target: $0 mandatory.  
- Cloudflare free tier sufficient for small fleets with write budget.  
- Overages fail closed if billing off.  
- No paid monitor required for Phase 0–1.

## 7. Policy feasibility

| Topic | Assessment |
|---|---|
| Temporary sessions accepted | Aligned with owner requirements |
| No limit evasion | Explicit non-goal |
| Notebook ≠ guaranteed public server | Documented; integrations conditional |
| Kaggle AUP “server farming” risk | Must re-verify before any always-on public API design |
| Colab anti-abuse / idle | Sessions may end; do not disguise workloads |

**Phase 0 does not grant policy approval.** Integrations stay `conditional`/`unverified` until evidence + owner sign-off.

## 8. What is NOT feasible (explicit)

1. Guaranteed exact Colab/Kaggle expiration timestamps from public APIs (as of research date).  
2. Preventing provider session end.  
3. Pooling Kaggle + Colab GPUs.  
4. Silent gateway substitution of unavailable models.  
5. Claiming “verified” provider integration without tests/evidence.

## 9. Recommended Phase 1 pilot (documentation only now)

When implementation is approved later:

1. Generic Linux adapter first (full metrics).  
2. Kaggle adapter: status + 12h estimate + heartbeats.  
3. Colab adapter: heartbeats + 12h estimate with strong disclaimers.  
4. Dashboard pages B/C/E first (sessions, detail, deployments).  
5. Measure free-tier write usage before adding DO realtime.

## 10. Conclusion

Centralized visibility and accurate **status reporting** are feasible now as architecture. Exact provider timeout confirmation is not; the design compensates with confidence levels rather than fiction.
