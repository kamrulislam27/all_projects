# RISKS_AND_LIMITATIONS

**Phase:** 0  
**Date:** 2026-11-14 (correction pass: 2026-11-14)  
**Corrections:** C-05 (policy evidence labels), C-06 (quota degraded mode)

## 1. Provider and policy risks (C-05)

Evidence labels: **VERIFIED | CONDITIONAL | UNVERIFIED | BLOCKED**.  
Distinctions preserved: *technically possible ≠ officially documented ≠ policy-permitted ≠ tested ≠ approved for KVX*.  
Kaggle and Colab external inference serving are evaluated **independently**.

| ID | Risk | Evidence status | Impact | Mitigation |
|---|---|---|---|---|
| R-01 | Kaggle AUP treats persistent “server farming” / unrelated activity as abuse | **UNVERIFIED** for KVX serving topology (terms exist; topology not confirmed permitted) | Session ban; integration blocked | Routing **disabled by default**; owner policy review; no evasion tactics |
| R-01b | Kaggle external inference serving permitted | **UNVERIFIED** | Cannot claim approved integration | Separate evaluation from Colab; no serving until VERIFIED/policy-approved |
| R-01c | Colab external inference serving permitted | **UNVERIFIED** (independent of Kaggle) | Unexpected termination if abused | Routing **disabled by default**; no keepalive/disguise |
| R-02 | Colab idle/anti-abuse termination | Documented that idle/abuse restrictions exist (numeric idle **UNVERIFIED**) | Unexpected OFFLINE | Heartbeats; estimates labeled; accept temporary sessions |
| R-03 | Notebook execution ≠ right to public persistent API | **CONDITIONAL** — policy-dependent | Service discontinuity | Document; gateway tolerates churn; Option C default when unsure |
| R-04 | Provider limits change without notice | Documented by providers (dynamic limits) | Wrong estimates | Confidence labels; recalculation; disclaimers |
| R-05 | Kaggle idle timeout docs disagree (20 vs 60 min) | **UNVERIFIED** single value (two official pages conflict) | Incorrect idle prediction | Risk note only; not confirmed expiry |
| R-05b | Private API scraping / keepalive / limit bypass | **BLOCKED** by KVX policy (and often by provider ToS) | Account/action risk | Forbidden in AGENTS.md and requirements |

## 2. Monitoring accuracy risks

| ID | Risk | Impact | Mitigation |
|---|---|---|---|
| R-06 | Estimating shown as exact | Owner trust failure | Hard UI rules: badges; UNKNOWN; no invented timestamps; max ≠ guarantee |
| R-07 | Status axes conflated (session vs API) | Wrong routing / false “healthy” | Separate fields; gateway eligibility algorithm |
| R-07b | Expiry warning conflated with lifecycle state | Misleading status history | Two-field model (lifecycle + expiry_warning) |
| R-07c | Heartbeat success treated as inference health/routability | Silent wrong “available” | Separate monitoring_ok vs inference_routable; probes required |
| R-08 | Clock skew on workers | Bad remaining time | Server receive time for expiry math; skew budget for accept/reject |
| R-09 | Worker zombie after VM death | Stale RUNNING | Heartbeat expiration → UNRESPONSIVE → OFFLINE policy |
| R-10 | Provider API partial data | Incomplete rows | field_availability map; never zero-fill |
| R-10b | First heartbeat mistaken for provider session start | Wrong timeout estimate | Separate timestamp fields; label estimate base (C-09) |

## 3. Free-tier / cost risks (incl. C-06)

| ID | Risk | Impact | Mitigation |
|---|---|---|---|
| R-11 | D1 write exhaustion (naive heartbeats) | **Control-plane degraded until UTC reset** | Upsert; event-on-change; ring buffers; usage alerts; **degraded mode** (CCC §12.4) |
| R-12 | Workers request exhaustion (1027) | API/heartbeat failures; false unresponsive appearance | Coalesce; SSE; budgets; distinguish control-plane failure from worker failure |
| R-13 | Cron limit (5) | Missed sweeps | Batch jobs in one trigger |
| R-14 | Accidental billing enable | Charges | Never enable billing; account checklist; NFR-08 |
| R-15 | Third-party “free” monitor becomes paid | Hidden cost | Forbidden as mandatory dependency |
| R-15b | Quota exhaustion presented as healthy/stale-as-live | **Unsafe routing decisions** | Fail closed; last-update timestamps; UNKNOWN≠OFFLINE; degraded banner |
| R-15c | Free-tier limits assumed unlimited | Surprise outages | Documented hard caps; re-verify dates |

**Degraded-mode requirement (C-06):** Never present stale health as current; show last successful update; distinguish UNKNOWN from OFFLINE; gateway fails closed; clear dashboard explanation; auto-resume when quota returns. Provider failure ≠ worker failure ≠ control-plane failure ≠ quota exhaustion.

## 4. Security risks

| ID | Risk | Impact | Mitigation |
|---|---|---|---|
| R-16 | Forged heartbeats | False status | Signatures; registry binding; nonce/replay/skew; rate limits |
| R-17 | Open registration | Rogue workers | Grants; deny-by-default |
| R-18 | Secret leak in dashboard | Credential theft | Redaction; no secrets in client; plaintext D1 ban for secrets |
| R-19 | Stolen worker token | Impersonation | TTL; rotation; revocation with **max propagation window** |
| R-19b | Stale auth caches after revocation | Continued use after revoke | Documented propagation window; fail-closed gateway; audit |
| R-19c | KV mistaken for secret vault | Secret exposure | SECURITY §2.4 unresolved; KV not auto-vault |
| R-19d | Private signing key exposed to browser/peer | Full forge capability | Key handling rules (SECURITY §8.3) |

## 5. Architectural limitations (accepted)

1. **No GPU pooling** across Kaggle and Colab.  
2. **No prevention of session expiration.**  
3. **No guaranteed always-on free inference.**  
4. **No confirmed provider expiration timestamps** as of Phase 0 research.  
5. **Launcher and CCC are separate** — dual registration paths must stay consistent.  
6. **Phase 0 is docs only** — no runtime proof until implementation approved.  
7. **Inference networking option unresolved** (A/B/C) — monitoring ≠ routable.  
8. **Free-tier quotas can degrade monitoring** — by design, fail closed.

## 6. Gateway limitations

- Fallback only when automatic routing and configured.  
- Manual mode never substitutes.  
- Eligibility lag (probe interval) can briefly route to just-failed API → handle with retries/error surface, not silent wrong model.  
- **Stale eligibility or unknown routability → fail closed.**  
- Provider-specific upstream URLs and keys never exposed to clients.

## 7. Notification limitations

- Phase 0: in-dashboard only.  
- Owner may miss alerts if dashboard not open (later: browser notifications).  
- Quota exhaustion may **delay** notifications — dashboard must not claim “no new alerts” when notification pipeline is degraded.

## 8. Residual risk statement

Temporary provider sessions, unpublished Colab limits, unresolved serving policy, and free-tier quotas mean **some OFFLINE/UNKNOWN/degraded states are unavoidable**. KVX optimizes for truthful reporting, not perfect uptime.

## 9. Related

- GPU_INFRASTRUCTURE_RESEARCH.md (evidence)  
- ZERO_COST_ANALYSIS.md (quota + degraded mode)  
- SECURITY_AND_PRIVACY.md (controls)  
- SYSTEM_ARCHITECTURE.md §9.1 (inference networking options)  
- OPEN_QUESTIONS.md (unresolved)
