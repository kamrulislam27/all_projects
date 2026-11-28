# SYSTEM_ARCHITECTURE

**Phase:** 0  
**Date:** 2026-11-14

## 1. Overview

KVX is split into independent planes:

| Plane | Components | Responsibility |
|---|---|---|
| Control plane | Core, Registries, CCC, Monitoring, Notification, Gateway, Dashboard | Identity, state, monitoring, routing, UI |
| Compute plane | KVX Launcher, Provider sessions, Worker Agent | Start/stop sessions; run models; report health |
| Data plane | Inference HTTP APIs on workers | Actual model requests via Gateway — **only if an approved inference networking option is selected** (§9.1) |

Kaggle and Colab remain **independent** environments. No shared GPU or memory pool.

## 2. Component diagram

```
                    ┌──────────────────────────────┐
                    │         Owner Browser        │
                    │   KVX Dashboard (Pages A-G)  │
                    └───────────────┬──────────────┘
                                    │ HTTPS (auth)
                    ┌───────────────▼──────────────┐
                    │     Dashboard BFF / API      │
                    └───────────────┬──────────────┘
                                    │
         ┌──────────────────────────┼──────────────────────────┐
         │                          │                          │
         ▼                          ▼                          ▼
┌─────────────────┐      ┌──────────────────┐      ┌─────────────────┐
│  Compute Control│      │  Notification    │      │  Monitoring     │
│  Center (CCC)   │◄────►│  Service         │◄────►│  Service        │
└────────┬────────┘      └──────────────────┘      └────────┬────────┘
         │                                                  │
         ▼                                                  │
┌─────────────────┐      ┌──────────────────┐               │
│ Worker Registry │◄────►│ Deployment       │◄──────────────┘
│ Model Registry  │      │ Registry         │
└────────┬────────┘      └────────┬─────────┘
         │                        │
         │                        ▼
         │               ┌─────────────────┐
         │               │   API Gateway   │──── stable client API
         │               └────────┬────────┘
         │                        │ healthy eligible only
         │                        ▼
         │               ┌─────────────────┐
         │               │  Worker Agent   │  (in notebook / host)
         │               │  + Inference    │
         │               │  API server     │
         │               └─────────────────┘
         │
         │ register / stop
         ▼
┌─────────────────┐
│  KVX Launcher   │  independent
│  (provider      │
│   adapters)     │
└─────────────────┘
```

## 3. KVX Launcher (preserved, independent)

**Role:** Provision and terminate provider notebook sessions; inject the KVX Worker Agent; register session/worker/deployment metadata with the control plane.

**Responsibilities:**
- Provider-specific session create/stop (Kaggle kernel, Colab runtime, generic host)
- Environment injection (worker token, model config, endpoint registration)
- Emit SessionRegistered / SessionStopped events to CCC
- **Does not** own live heartbeat rollup, timeout UI, or gateway eligibility (CCC does)

**Non-responsibilities:**
- Combining provider GPUs
- Extending provider session limits
- Replacing CCC monitoring

CCC and Launcher share registries but remain independently testable modules.

## 4. KVX Compute Control Center

See [KVX_COMPUTE_CONTROL_CENTER.md](./KVX_COMPUTE_CONTROL_CENTER.md) for full design.

**Responsibilities:**
- Unified session model and status rollup
- Timeout estimation + confidence
- Heartbeat ingestion and UNRESPONSIVE detection
- Health probe orchestration
- Event timeline
- Dashboard read APIs and live updates
- Feeding deployment eligibility to API Gateway
- Triggering Notification Service thresholds

## 5. Worker Agent

Runs inside the provider session (notebook cell or host process).

**Responsibilities:**
- Outbound heartbeat push (or poll fallback)
- Report GPU/CPU/RAM/storage metrics when available
- Report model load state, API server state, deployment status
- Graceful shutdown reporting
- Sign heartbeats with registered worker credential

**Does not:** require inbound ports; claim fields it cannot measure (omit/null).

## 6. Registries

| Registry | Key entities |
|---|---|
| Worker Registry | worker_id, provider, capabilities, credential status, last_heartbeat |
| Deployment Registry | deployment_id, model, session_id, endpoint ref, enabled, eligibility |
| Model Registry | model name/version, runtime engine metadata |

## 7. Monitoring Service

- Runs probes (API health, optional inference probe, provider adapter polls)
- Stores probe results
- Feeds CCC status axes and Gateway eligibility
- Respects free-tier probe budgets

## 8. Notification Service

- Evaluates thresholds (timeout 60/30/15, heartbeat missing, API fail, offline, deployment unavailable)
- Creates alerts; supports acknowledgement
- Phase 0: in-dashboard only

## 9. API Gateway

- Stable unified client API
- Automatic routing: healthy eligible deployments + configured fallbacks only
- Manual routing: exact deployment or clear error; no silent substitution
- Never claims a model is available when CCC health says otherwise

### 9.1 Worker-to-Gateway inference networking (C-04 — CRITICAL)

**Outbound worker heartbeats do not make the worker's inference API reachable by the central gateway.** Two different communication paths must be designed separately:

| Path | Direction | Purpose | Design home |
|---|---|---|---|
| **Worker → Control plane** | Worker → CCC (outbound HTTPS) | Heartbeats, metrics, registration, status | CCC §6 — already designed |
| **Gateway → Worker inference** | Gateway → Worker (inbound to worker, or via relay) | Actual model inference requests | **This section — not yet selected** |

Related but distinct paths:

| Path | Description |
|---|---|
| **Worker-initiated secure tunnel** | Worker opens an outbound connection; gateway forwards inference through that connection (no worker-side listening port) |
| **Provider-hosted public endpoint** | Provider assigns/exposes a URL the gateway can call directly |

**A monitored worker is not the same as an inference-routable worker.** A worker may be `RUNNING` and heartbeating while its inference deployment remains unavailable for routing. **Never mark a deployment healthy solely because the heartbeat succeeds.**

#### Candidate options (none owner-approved)

| | **Option A — Provider-reachable endpoint** | **Option B — Worker-initiated outbound tunnel** | **Option C — No external inference routing** |
|---|---|---|---|
| **Description** | Worker exposes an HTTP endpoint reachable by the gateway | Worker holds an outbound connection to a permitted relay/gateway; requests are forwarded over it | Worker is monitored only; gateway never routes to it |
| **Feasibility** | Depends entirely on provider allowing inbound/public reachability (often not on free notebooks) | Depends on provider permitting long-lived outbound connections to a relay; more moving parts | Always feasible for monitoring; zero inference routing |
| **Security** | Endpoint URL + auth must be protected; exposed surface on provider IP/hostname | Auth on tunnel; no worker listening port; relay becomes critical infrastructure | No inference attack surface; monitoring auth still required |
| **Provider-policy dependency** | High — external serving may violate notebook ToS/AUP (Kaggle AUP, Colab abuse policy) | High — must be explicitly permitted; not a disguise for prohibited background workloads | Low for monitoring; no serving claim |
| **Networking requirements** | Gateway must be able to dial the worker (or provider URL) | Only outbound from worker + relay/gateway reachability | Outbound heartbeats only (already designed) |
| **Free-tier implications** | Gateway egress cheap; worker side unaffected by Cloudflare quotas | Relay must fit $0 budget or be owner-hosted; connection persistence vs Workers limits is non-trivial | Cheapest; monitoring quotas only |
| **Failure behavior** | URL changes on session restart → deployment registration must update; probe failures → ineligible | Tunnel drop → reconnect logic; inference fails while down; eligibility must flip | Inference permanently unavailable for that deployment (by design) |
| **URL/connection changes** | New session → new address → must re-register endpoint | Connection identity, not URL; still needs rebind on worker restart | N/A |
| **Operational complexity** | Medium (if policy allows) | High (tunnel lifecycle, concurrency, reconnect) | Lowest |

#### Requirements (until an option is owner-approved)

1. **Do not select an option as owner-approved.** Alternatives stay documented; decision unresolved (OPEN_QUESTIONS — inference networking method).  
2. **Default posture:** if provider-policy evidence for external inference serving is unavailable, external inference routing must be **disabled by default** for that integration (Option C behavior).  
3. Gateway eligibility MUST require a **reachable inference path** in addition to healthy probes — heartbeat success alone never proves routability.  
4. Deployment records MUST distinguish `monitoring_ok` from `inference_routable`.  
5. When an approved option exists, endpoint/connection changes MUST update Deployment Registry before routing resumes.

## 9A. Lifecycle state vs expiry warning (C-07)

Session state is two fields, not one:

**Lifecycle state:** `PENDING` | `STARTING` | `INITIALIZING` | `RUNNING` | `BUSY` | `UNRESPONSIVE` | `OFFLINE` | `STOPPED` | `FAILED` | `UNKNOWN`

**Expiry warning:** `NONE` | `EXPIRING_SOON` | `EXPIRY_UNKNOWN`

The warning **never replaces** the lifecycle state. Examples: `RUNNING + NONE`, `RUNNING + EXPIRING_SOON`, `RUNNING + EXPIRY_UNKNOWN`, `UNRESPONSIVE + EXPIRING_SOON`.

> Historical note: earlier Phase 0 drafts listed an eleven-value rollup that mixed `EXPIRING_SOON` into the lifecycle list. The normalized representation is ten lifecycle states + a separate expiry warning field. The eleven-state history is preserved in [KVX_COMPUTE_CONTROL_CENTER.md](./KVX_COMPUTE_CONTROL_CENTER.md) §4 for traceability.

## 10. Data flow examples

### 10.1 Session comes up
1. Launcher creates provider session + injects worker  
2. Launcher registers session (PENDING)  
3. Worker starts → STARTING → INITIALIZING  
4. Model ready + API healthy + heartbeats → RUNNING  
5. First inference → BUSY when in-flight  

### 10.2 API crash while session lives
1. Provider session: running  
2. Worker: connected  
3. Model runtime: may still say ready or crashed  
4. Probe: unhealthy → deployment ineligible  
5. Gateway returns 503 for that model; other healthy deployments may serve fallback if configured for automatic mode  

### 10.3 Timeout approach
1. Distinguish provider session start vs worker runtime start vs first heartbeat (never treat first worker RUNNING as provider session start)  
2. Best available timestamp + documented cap → estimated expiration (confidence ESTIMATED)  
3. Remaining ≤ threshold → lifecycle stays (e.g. RUNNING) + **expiry warning = EXPIRING_SOON** + notification  
4. Provider ends session → OFFLINE / provider status complete  
5. Timeline records observed provider end vs inferred warnings  

## 11. Deployment topology (zero-cost target)

| Piece | Target |
|---|---|
| Dashboard static | Cloudflare Pages |
| BFF / CCC APIs | Cloudflare Workers |
| Primary store | Cloudflare D1 |
| Optional live fanout | Durable Objects (SQLite) if justified |
| Secrets | Cloudflare Workers secrets (candidate) + encrypted values with **separately managed keys**; secret references only in D1 — **KV is not assumed to be a vault** (see SECURITY_AND_PRIVACY.md §2) |

Full analysis: [ZERO_COST_ANALYSIS.md](./ZERO_COST_ANALYSIS.md).

## 12. Consistency rules

- Launcher remains; CCC does not absorb it.
- Four status axes never merged.
- Lifecycle state and expiry warning are separate fields (§9A).
- Estimates never labeled confirmed without authoritative source.
- Kaggle/Colab never pooled.
- Client API stable across upstream URL churn.
- Provider-specific upstream URLs and keys remain hidden from clients.
- Worker credentials and client credentials are separate.
- Heartbeat success does not prove inference API health or routability.
- CCC cannot prevent provider expiration; temporary sessions are an accepted product limitation.
- Provider integration is conditional on current official policy.
- Billing remains disabled unless the owner explicitly approves a change.
- Inference networking option (A/B/C) is unresolved until owner approval.
