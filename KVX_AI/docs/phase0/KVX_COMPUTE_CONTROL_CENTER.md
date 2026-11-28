# KVX Compute Control Center (CCC)

**Document type:** Phase 0 architecture  
**Status:** Draft for owner review — correction pass applied; critical decisions unresolved  
**Date:** 2026-11-14  
**Corrections applied:** C-01..C-13 (see FINAL_PHASE_0_REVIEW_REPORT.md)  
**Related:** [SYSTEM_ARCHITECTURE.md](./SYSTEM_ARCHITECTURE.md), [REQUIREMENTS.md](./REQUIREMENTS.md), [GPU_INFRASTRUCTURE_RESEARCH.md](./GPU_INFRASTRUCTURE_RESEARCH.md), [SECURITY_AND_PRIVACY.md](./SECURITY_AND_PRIVACY.md)

---

## 1. Objective

Establish the **KVX Compute Control Center (CCC)** as the centralized monitoring plane for all registered Kaggle, Google Colab, and generic Linux GPU compute sessions.

The owner must be able to answer, from one dashboard:

| Question | CCC responsibility |
|---|---|
| Which sessions are running / stopped / initializing? | Session status rollup |
| Which sessions are approaching timeout? | Timeout monitor |
| How much time remains before expected expiry? | Remaining-time countdown + confidence |
| Which models run in each session? | Model/deployment binding |
| Is each model's inference API responding? | API health probes |
| Is the worker connected to KVX? | Worker heartbeat monitor |
| When did each session last report? | Last-seen timestamps |
| Which deployments are available for API requests? | Gateway eligibility view |

**Non-goals (explicit):**

- KVX does **not** prevent Kaggle or Colab session expiration.
- Temporary sessions and provider time limits are accepted.
- Kaggle and Colab remain **independent** compute environments. Do not combine their GPUs or memory.
- No session-limit evasion, keep-alive abuse, or prohibited background workloads.

**Priority:** Centralized visibility, accurate monitoring, and clear status reporting.

---

## 2. Core architectural decision

### 2.1 Component

**KVX Compute Control Center** is a first-class component responsible for centralized monitoring of all registered compute environments.

### 2.2 Integrations

CCC integrates with these KVX components:

| Integrated component | CCC usage |
|---|---|
| KVX Dashboard | Renders CCC pages A-G; consumes CCC read APIs |
| KVX Core | Shared identity, config, event bus |
| KVX Worker Registry | Worker identity, capabilities, assignment |
| KVX Deployment Registry | Deployment records and gateway eligibility |
| KVX Model Registry | Model name/version metadata |
| KVX Monitoring Service | Metric ingestion, probes, alert evaluation |
| KVX Notification Service | Threshold alerts, acknowledgement |
| KVX API Gateway | Uses deployment health for routing decisions |

```
Dashboard (pages A-G)
        |
        v
Compute Control Center (CCC)
   |      |      |      |      |      |
Worker  Deploy  Model  Monitor Notify  Core
Registry Registry Registry Service Service
        \      |      /
         Gateway (reads health)
```

### 2.3 Relationship to KVX Launcher

The **KVX Launcher** remains the independent component that starts, configures, and tears down provider notebook sessions and injects the worker agent.

| Concern | Owner |
|---|---|
| Start/stop provider sessions | KVX Launcher |
| Inject worker agent into notebook | KVX Launcher |
| Register session/worker/deployment with control plane | KVX Launcher to CCC |
| Live status, heartbeats, health, timeouts | CCC |
| Gateway routing decisions | API Gateway (reads CCC health) |

CCC **does not** replace, absorb, or remove the Launcher. Launcher and CCC are independent modules that share registries.

### 2.4 Provider isolation

- Each provider has an **isolated adapter** (`provider/kaggle`, `provider/colab`, `provider/generic_linux`).
- Monitoring architecture must not depend on a provider-specific implementation.
- Provider adapters translate provider signals into the unified session model (Section 3).
- Unsupported fields are represented as unavailable/unknown - never fabricated.

---

## 3. Unified compute session data model

### 3.1 Design rules

1. Not every provider exposes every field.
2. Optional/unsupported information is represented accurately as `null` / `"unknown"` / `"unavailable"` with a `field_availability` marker.
3. The model is provider-neutral; adapters populate what they can.
4. Distinguish **observed** values (provider or worker reported) from **inferred** values (KVX calculated).

### 3.2 Schema (logical)

```text
ComputeSession
├── identity
│   ├── session_id            (KVX-generated UUID)
│   ├── session_name          (owner-facing label)
│   ├── provider              (kaggle | colab | generic_linux)
│   ├── provider_session_id   (kernel id / runtime id / host id; nullable)
│   ├── worker_id             (FK → Worker)
│   └── deployment_ids[]      (FK → Deployment)
│
├── compute_resources
│   ├── gpu_model             (nullable)
│   ├── gpu_memory_total_mb   (nullable)
│   ├── gpu_memory_used_mb    (nullable)
│   ├── gpu_utilization_pct   (nullable)
│   ├── cpu_model             (nullable)
│   ├── cpu_cores             (nullable)
│   ├── ram_total_mb          (nullable)
│   ├── ram_used_mb           (nullable)
│   ├── storage_total_mb      (nullable)
│   ├── storage_used_mb       (nullable)
│   └── metrics_collected_at  (timestamp | null)
│
├── runtime
│   ├── model_name            (nullable)
│   ├── model_version         (nullable)
│   ├── runtime_engine        (e.g. vllm, tei, transformers; nullable)
│   ├── model_loading_status  (not_started | loading | ready | failed | unknown)
│   ├── api_server_status     (not_started | starting | healthy | unhealthy | unknown)
│   └── inference_endpoint_health (healthy | degraded | unhealthy | unknown)
│
├── time
│   ├── created_at                      (KVX registration time — NOT provider session start)
│   ├── provider_session_started_at     (nullable — provider-reported session start, if any)
│   ├── provider_runtime_started_at     (nullable — provider runtime start, if distinct)
│   ├── worker_runtime_started_at       (nullable — first successful worker runtime start)
│   ├── first_heartbeat_at              (nullable — first successful heartbeat)
│   ├── last_heartbeat_at               (nullable — last successful heartbeat)
│   ├── last_health_check_at            (nullable)
│   ├── provider_reported_expiration_at (nullable - ONLY if authoritative provider field)
│   ├── estimated_expiration_at         (nullable - calculated; never labeled exact)
│   ├── remaining_seconds               (nullable - derived)
│   ├── remaining_calculated_at
│   ├── timeout_source                  (provider_api | worker_reported | kvx_estimate | none)
│   ├── timeout_confidence              (CONFIRMED | ESTIMATED | UNKNOWN)
│   └── timeout_notes                   (free text limitations)
│
├── connection
│   ├── worker_connection     (connected | reconnecting | disconnected | never_connected | unknown)
│   ├── api_endpoint_status   (reachable | unreachable | unknown)
│   ├── endpoint_url_hash     (store hash or vault ref - never raw secrets)
│   ├── last_api_response_at  (nullable)
│   └── connection_error      (nullable structured error)
│
└── meta
    ├── lifecycle_status              (Section 4 — ten lifecycle states)
    ├── expiry_warning                (NONE | EXPIRING_SOON | EXPIRY_UNKNOWN)
    ├── field_availability            (map field → available | unsupported | unknown)
    ├── observed_vs_inferred          (map field → observed | inferred)
    ├── monitoring_ok                 (bool — worker/session monitored)
    ├── inference_routable            (bool — approved networking path + healthy; never implied by heartbeat)
    ├── version                       (optimistic concurrency)
    └── updated_at
```

### 3.3 Related entities

| Entity | Purpose |
|---|---|
| **Worker** | Identity, credentials ref, capabilities, heartbeat stream |
| **Deployment** | model + session binding + endpoint + health + gateway eligibility |
| **SessionEvent** | Timeline entry (Section 9) |
| **Heartbeat** | Append-only heartbeat records (or time-series aggregates) |
| **HealthProbe** | API/model health check results |

---

## 4. Session status system

### 4.0 Normalized representation (C-07 — corrected)

Session state is **two separate fields**. The expiry warning **must not replace** the lifecycle state.

**Lifecycle state (10):**

| Value |
|---|
| `PENDING` |
| `STARTING` |
| `INITIALIZING` |
| `RUNNING` |
| `BUSY` |
| `UNRESPONSIVE` |
| `OFFLINE` |
| `STOPPED` |
| `FAILED` |
| `UNKNOWN` |

**Expiry warning (3):**

| Value | Meaning |
|---|---|
| `NONE` | No expiry warning (either not near limit, or not applicable) |
| `EXPIRING_SOON` | Remaining time ≤ configured threshold (Section 8) |
| `EXPIRY_UNKNOWN` | Expiry cannot be determined (confidence UNKNOWN) |

Valid examples: `RUNNING + NONE`, `RUNNING + EXPIRING_SOON`, `RUNNING + EXPIRY_UNKNOWN`, `UNRESPONSIVE + EXPIRING_SOON`, `OFFLINE + NONE`.

**Historical eleven-state note:** Earlier Phase 0 drafts listed `EXPIRING_SOON` as an eleventh value inside a single status list. That combined form is retained below only as history. The **normalized representation is the two-field model above**; requirements, architecture, dashboard, and acceptance criteria use the two-field model.

### 4.1 Historical single-list rollup (superseded — kept for traceability)

| Status | Meaning | Typical signals |
|---|---|---|
| `PENDING` | Registered, not initialized | Session row exists; no worker connect |
| `STARTING` | Worker is starting | Worker process boot, notebook cell running agent bootstrap |
| `INITIALIZING` | Runtime or model loading | Model load in progress; API not yet healthy |
| `RUNNING` | Worker connected and operating | Heartbeats fresh; API healthy or ready |
| `BUSY` | Processing an inference request | In-flight request counter > 0 |
| `EXPIRING_SOON` | *(now expiry_warning, not lifecycle)* Approaching known/estimated expiration | Remaining time below threshold (Section 8) |
| `UNRESPONSIVE` | Heartbeat missed beyond threshold | `now - last_heartbeat > heartbeat_expiration` |
| `OFFLINE` | Confirmed unavailable | Provider says stopped, or multiple probe failures + no heartbeat |
| `STOPPED` | Intentionally stopped | Owner/launcher stop action confirmed |
| `FAILED` | Deployment or initialization failed | Load error, crash, failed health after init |
| `UNKNOWN` | KVX cannot reliably determine state | Conflicting signals; adapter gap |

### 4.2 Lifecycle rollup rules (priority order)

**Lifecycle** is **derived**. Highest-priority matching rule wins:

1. `STOPPED` - explicit stop confirmed (provider or owner action).
2. `FAILED` - fatal init/deploy error recorded.
3. `OFFLINE` - provider confirmed end, or offline confirmation policy met.
4. `UNRESPONSIVE` - heartbeat expired (worker was previously connected).
5. `BUSY` - running and inference in-flight.
6. `INITIALIZING` - worker up, model/API not ready.
7. `STARTING` - worker booting, no runtime yet.
8. `RUNNING` - worker connected, heartbeats fresh, operating.
9. `PENDING` - registered only.
10. `UNKNOWN` - insufficient/conflicting evidence.

**Expiry warning** is computed independently and attached to whatever lifecycle applies:

- Remaining time ≤ threshold → `EXPIRING_SOON`
- Confidence UNKNOWN or no usable expiration data → `EXPIRY_UNKNOWN`
- Otherwise → `NONE`

`EXPIRING_SOON` is **never** stored as the lifecycle state.

### 4.3 Four non-interchangeable status axes

These must **never** be treated as the same field:

| Axis | Source of truth | Examples |
|---|---|---|
| **1. Provider session status** | Provider (Kaggle/Colab/provider adapter) | Kernel running/complete/cancelled; Colab runtime alive/deleted |
| **2. Worker connection status** | KVX Worker Registry / heartbeats | connected, disconnected, unresponsive |
| **3. Model runtime status** | Worker-reported runtime state | loading, ready, crashed |
| **4. Inference API health** | CCC health probes / gateway checks | healthy, degraded, unhealthy |

**Example (required behavior):**  
Provider session = running; worker = connected; model runtime = ready; inference API = unhealthy.  
→ Session may show `RUNNING` for lifecycle, but deployment is **not** gateway-eligible. Dashboard must show API status as unhealthy. Gateway must not route to it.

### 4.4 Status transition history

Every rollup change writes a `SessionEvent` (Section 9) with `observed` or `inferred` origin.

---

## 5. Timeout and remaining-time monitoring

**Highest-priority feature.**

### 5.1 Principles

1. **Never invent an exact expiration time.**
2. **Never present an estimate as an official provider expiration.**
3. Account for session interruptions and runtime changes (restart resets the clock).
4. Recalculate when new reliable information arrives.
5. Show `UNKNOWN` when information is insufficient.
6. Make clear that provider limits and availability can change.
7. Prefer official provider-supported interfaces. No unsupported private APIs or policy workarounds.
8. **Do not conflate timestamps** (§5.1.1).
9. A documented **maximum** session duration is not a **guaranteed** session duration.

#### 5.1.1 Distinct timestamps (C-09)

These are separate concepts and must not be used interchangeably:

| Concept | Field | Notes |
|---|---|---|
| Provider session creation time | `created_at` (KVX) + `provider_session_started_at` | KVX `created_at` is registration time; provider start only if provider reports it |
| Provider runtime start time | `provider_runtime_started_at` | If provider distinguishes session vs runtime |
| Worker runtime start time | `worker_runtime_started_at` | Set by worker agent when its runtime process starts |
| First successful heartbeat time | `first_heartbeat_at` | Presence only — **not** a provider session start |
| Last successful heartbeat time | `last_heartbeat_at` | Presence freshness |
| Provider-reported expiration timestamp | `provider_reported_expiration_at` | Only when authoritative; confidence CONFIRMED |
| Estimated expiration timestamp | `estimated_expiration_at` | Derived; confidence ESTIMATED |

**Rule:** Never use the first worker `RUNNING` / first heartbeat timestamp as the provider session start time. Estimates must document which timestamp was used as the base and the confidence produced.

### 5.2 Confidence levels

| Confidence | Meaning | UI treatment |
|---|---|---|
| `CONFIRMED` | Authoritative provider timestamp or explicit provider remaining-time field | Show exact time; badge Confirmed |
| `ESTIMATED` | Derived from a documented rule or limit (with named base timestamp) | Show countdown; badge Estimate - may differ |
| `UNKNOWN` | Insufficient information | Show UNKNOWN; no fake countdown; expiry_warning = `EXPIRY_UNKNOWN` |

### 5.3 Timeout data fields

| Field | Description |
|---|---|
| `provider_reported_expiration_at` | Exact only when authoritative |
| `estimated_expiration_at` | Calculated estimate (state base timestamp + rule) |
| `remaining_seconds` | Derived from best available expiration |
| `remaining_calculated_at` | When countdown was last computed |
| `timeout_source` | provider_api / worker_reported / kvx_estimate / none |
| `timeout_confidence` | CONFIRMED / ESTIMATED / UNKNOWN |
| `timeout_notes` | Limitations, calculation source, e.g. “Colab does not publish idle timeout” |

### 5.4 Provider evidence (Phase 0 research)

Research date: 2026-11-14. Sources: official provider docs where cited; status = evidence-backed, not approval to integrate.

#### Kaggle

| Signal | Evidence | KVX use |
|---|---|---|
| Session execution cap | Official docs: **12 hours** CPU/GPU, **9 hours** TPU per session ([kaggle.com/docs/notebooks](https://www.kaggle.com/docs/notebooks)) | Upper bound for estimate when start time known |
| Weekly GPU quota | Official GPU tips: **~30 hours/week** or sometimes higher ([kaggle.com/docs/efficient-gpu-usage](https://www.kaggle.com/docs/efficient-gpu-usage)) | Quota context only; not session expiry |
| Idle timeout | Docs disagree: **20 min** (notebooks doc) vs **60 min** (GPU tips) | Treat as risk factor; do not present single exact idle expiry as confirmed |
| Kernel status API | Official Kaggle SDK/API: GET /api/v1/kernels/status returns execution status + failure message | Provider session status axis (not expiration timestamp) |
| Session timeout on push | SDK field session_timeout_seconds (must be lower than global max) | If set by launcher, may inform estimate; still not a provider-reported remaining time |
| Cancel session | Official CLI/SDK cancel kernel session | Stop confirmation only |
| Authoritative expires_at in public status API | **Not found** in public status response schema | Do not claim confirmed expiration from status API |

**Kaggle timeout strategy:**

- Base timestamp: prefer provider session start if known; else worker runtime start or first heartbeat **only if labeled as such in `timeout_notes`** — never silently call it provider start.
- Documented cap 12h GPU/CPU: `estimated_expiration_at = base + 12h` → confidence `ESTIMATED` (a maximum, not a guarantee).
- If provider later exposes an authoritative expiry field: promote to `CONFIRMED`.
- Idle timeout: surface as **risk** in notes; confidence remains `ESTIMATED` or `UNKNOWN` for idle-based expiry.
- Restart/new kernel session: recalculate; never carry old estimate forward.

#### Google Colab

| Signal | Evidence | KVX use |
|---|---|---|
| Free max run | Official FAQ: notebooks **at most 12 hours**, depending on availability and usage patterns ([research.google.com/colaboratory/faq.html](https://research.google.com/colaboratory/faq.html)) | Soft upper bound for estimate only |
| Pro+ continuous | FAQ: up to **24 hours** with sufficient compute units | Plan-aware estimate if plan known |
| Idle timeout | FAQ: runtimes will time out if idle - **numeric value not published** | timeout_confidence cannot be confirmed for idle |
| Max VM lifetime | FAQ: maximum lifetime enforced by Colab service - **exact timestamp not published** | No confirmed expiration timestamp |
| Official remaining-time API | **Not found** as public documented API for expiration timestamps | Do not invent |
| Dynamic limits | FAQ: limits fluctuate; Colab does not publish these limits | Estimates must be labeled approximate |

**Colab timeout strategy:**

- Prefer `timeout_confidence = UNKNOWN` unless a hard local deadline is measurable (rare).
- If a base start timestamp is known and free-tier 12h **maximum** used: `estimated_expiration_at = base + 12h`, source `kvx_estimate`, confidence `ESTIMATED`, notes: Colab does not publish exact expiration; 12h is a documented maximum, not a guarantee; session may end earlier; base timestamp = (state which one).
- Never display estimate without Estimate badge.
- Do not use unofficial/internal Colab endpoints to scrape remaining time.
- Absence of authoritative data → expiry_warning `EXPIRY_UNKNOWN` when no usable estimate exists.

#### Generic Linux GPU

| Signal | Source | Confidence |
|---|---|---|
| Operator-provided expires_at | Deployment config / owner input | confirmed only if owner asserts authority; else estimated |
| systemd/VM lifetime | Host agent | estimated unless platform confirms |
| No limit | Owner-declared | unknown or open-ended with notes |

### 5.5 Estimation algorithm (KVX)

```text
function compute_timeout(session):
  if session.provider_reported_expiration_at is authoritative:
    return { at: provider_reported_expiration_at, source: provider_api, confidence: CONFIRMED }

  if session.worker_reported_deadline is trusted and signed:
    return { at: worker_deadline, source: worker_reported, confidence: ESTIMATED,
             notes: "base=" + worker_deadline_basis }

  base = first_non_null(
    session.provider_session_started_at,
    session.provider_runtime_started_at,
    session.worker_runtime_started_at,
    session.first_heartbeat_at
  )
  if base exists AND adapter.documented_session_cap exists:
    est = base + adapter.documented_session_cap
    if est < now:
      return { at: null, source: none, confidence: UNKNOWN,
               notes: "Past documented maximum; provider may have ended or estimate invalid" }
    return { at: est, source: kvx_estimate, confidence: ESTIMATED,
             notes: "base=" + base_field_name + "; " + adapter.estimate_disclaimer }

  return { at: null, source: none, confidence: UNKNOWN }
```

**Recalculation triggers:** worker reconnect, new base timestamp, adapter config change, provider status change, manual owner override (logged), periodic refresh.

### 5.6 Display rules

- `CONFIRMED` → exact timestamp + remaining countdown.
- `ESTIMATED` → countdown + Estimate badge + disclaimer tooltip (state base timestamp and rule).
- `UNKNOWN` → UNKNOWN text; no numeric countdown; expiry_warning `EXPIRY_UNKNOWN`.
- Always show `remaining_calculated_at`, `timeout_source`, and which timestamp was the estimate base.
- Footer note: Provider limits and session availability can change. Estimates are not official expiration times. Documented maximums are not guarantees.

---

## 6. Worker heartbeat and health monitoring

### 6.1 Protocol goals

Reliable worker presence and health without requiring inbound ports on temporary notebooks.

### 6.2 Transport preference

| Mode | When | Notes |
|---|---|---|
| **Outbound HTTPS push (preferred)** | Worker → KVX control plane | Works behind NAT; no inbound port on notebook |
| **Outbound long-poll / short poll** | Fallback if push blocked | Worker polls GET /worker/next-instructions + posts heartbeats |
| Inbound server on notebook | **Not required** | Only if provider + architecture explicitly support it |

Do not require an exposed inbound port on a temporary notebook.

### 6.3 Heartbeat payload

Required integrity fields: `worker_id`, `session_id`, `sent_at`, `nonce`, full payload, `signature`.

```json
{
  "protocol_version": 1,
  "worker_id": "wrk_...",
  "session_id": "ses_...",
  "provider": "kaggle",
  "nonce": "uuid",
  "sent_at": "2026-11-14T12:00:00Z",
  "worker_state": "starting|initializing|running|busy|stopping|stopped|failed",
  "gpu": {
    "model": "Tesla T4",
    "memory_total_mb": 15360,
    "memory_used_mb": 4200,
    "utilization_pct": 61
  },
  "runtime": {
    "model_name": "kvx-vision-v1",
    "model_version": "1.2.0",
    "engine": "vllm",
    "loading_status": "ready",
    "api_server_status": "healthy",
    "last_inference_health_at": "2026-11-14T11:59:50Z"
  },
  "deployments": [
    { "deployment_id": "dep_...", "status": "available", "inflight_requests": 0 }
  ],
  "resources": {
    "cpu_cores": 4,
    "ram_total_mb": 29696,
    "ram_used_mb": 12000,
    "storage_total_mb": 20480,
    "storage_used_mb": 5000
  },
  "worker_runtime_started_at": "2026-11-14T10:15:00Z",
  "uptime_seconds": 6300,
  "signature": "..."
}
```

Fields the worker cannot know remain omitted or `null` - not zero-filled.

### 6.3.1 Signature and key management (C-02)

Full detail: [SECURITY_AND_PRIVACY.md](./SECURITY_AND_PRIVACY.md) §8. Summary:

| Requirement | Design |
|---|---|
| Payload integrity | Signature covers canonical serialization of the payload |
| Signature verification | Server verifies with registered key **before** accepting any state change |
| Replay rejection | Nonce seen in window → reject; `sent_at` outside skew budget → reject |
| Clock-skew tolerance | Configurable acceptance window (proposed default candidate ±120s — **not owner-approved**); expiry math still uses server receive time |
| Rate limiting | Per worker_id and source; fail closed |
| Key rotation | Dual-key window **or** revoke + new owner-authorized grant (choose before implementation) |
| Key revocation | See SECURITY_AND_PRIVACY.md §9 — with **documented max propagation window**, not claimed instantaneous |

**Candidate algorithms:** Ed25519 (asymmetric; proposed initial approach) or HMAC (symmetric; documented fallback).  
**Status: PROPOSED technical decision — NOT owner-approved.** Neither is implemented. Documentation does not claim either is in use.

**Hard rule:** A worker **private** signing key must never be exposed to the browser, dashboard, other workers, logs, or the client API.

### 6.4 Timing parameters (configurable defaults)

| Parameter | Default | Purpose |
|---|---|---|
| heartbeat_interval_seconds | 30 | Worker send cadence |
| heartbeat_jitter_seconds | ±5 | Avoid thundering herd |
| heartbeat_expiration_seconds | 90 | 3 missed beats → UNRESPONSIVE |
| stale_session_seconds | 300 | Mark stale in listings |
| reconnect_backoff | exp 1s→60s | Worker reconnect |
| duplicate_window_seconds | 60 | Drop duplicate nonces in window |

These are **KVX monitoring defaults**, not provider limits.

### 6.5 Server-side handling

| Concern | Design |
|---|---|
| Missed-heartbeat detection | Scheduled sweep: now - last_heartbeat_at > heartbeat_expiration_seconds → UNRESPONSIVE |
| Reconnection | New heartbeat with valid worker_id resumes; emit WorkerReconnected; recalc timeout if runtime_started_at changed |
| Duplicate protection | Reject same (worker_id, nonce) within window; last-writer-wins on sent_at monotonicity per worker |
| Replay / skew | Nonce dedupe + `sent_at` skew budget + signature verify before accept |
| Stale session detection | Session not updated beyond stale_session_seconds → flag in dashboard filters |
| Identity validation | worker_id must exist in Worker Registry; binding to session_id must match registration |
| Authentication | Short-lived worker tokens (JWT or mTLS where feasible); rotate; scope to one worker_id; **revocation with max propagation window** (SECURITY §9) |
| Forged heartbeats | Require signature with registered worker key; reject unknown keys; rate-limit |
| Graceful shutdown | Worker sends worker_state=stopped + reason before exit; CCC → STOPPED (not OFFLINE) |
| Clock skew | Trust server receive time for expiration math; use sent_at only for latency diagnostics within skew budget |

### 6.6 Health checks (in addition to heartbeats)

| Check | Frequency (default) | Failure action |
|---|---|---|
| Worker heartbeat | 30s | Expiration → UNRESPONSIVE |
| Inference API /health | 60s | API unhealthy; deployment ineligible |
| Optional live inference probe | 5min (cheap prompt) | Degraded if fails while /health passes |
| Provider adapter status | 120s (if API available) | Update provider session axis only |

Probe budget must respect zero-cost limits (Section 12 / ZERO_COST_ANALYSIS.md).

---

## 7. Dashboard design

All pages are owner-only. Auto-refresh via live channel (Section 8), not full page reloads.

### A. Overview

Summary cards:

- Total registered sessions
- Running sessions (lifecycle = RUNNING)
- Starting sessions (STARTING + INITIALIZING breakdown)
- Expiring soon (**expiry_warning = EXPIRING_SOON**, regardless of lifecycle)
- Expiry unknown (expiry_warning = EXPIRY_UNKNOWN)
- Unresponsive sessions
- Offline sessions
- Failed deployments
- Available models
- Total registered workers
- Inference-routable deployments (separate from monitored workers)

Plus overall compute status strip (healthy / degraded / critical counts).

### B. Compute Sessions (primary page)

Searchable, filterable table of **every registered session across all supported provider categories** (C-08):

- Kaggle  
- Google Colab  
- Generic Linux  
- Future provider adapters (appearing once registered)

**Do not limit the table to Kaggle and Colab.** Use provider filters; do not hard-code provider-specific columns that assume a notebook provider. Listing a category does **not** claim its adapter is implemented or verified.

**Columns:**

| Column | Source axes |
|---|---|
| Session name | identity |
| Provider | identity (filter: all / kaggle / colab / generic_linux / …) |
| Model | runtime / deployment |
| GPU | compute_resources |
| Lifecycle status | §4 lifecycle (10 states) |
| Expiry warning | NONE / EXPIRING_SOON / EXPIRY_UNKNOWN |
| Worker status | connection axis |
| Model API status | inference API health axis |
| Inference routable | monitoring_ok vs inference_routable (C-04) |
| Expected timeout | expiration (CONFIRMED / ESTIMATED / UNKNOWN) |
| Remaining time | countdown + confidence badge |
| Last heartbeat | time.last_heartbeat_at (+ last successful update timestamp when stale) |
| Actions | details, stop, refresh health, open logs |

**Filters:** provider category, lifecycle state, expiry warning, worker status, API status, model, expiration state (`expiring_30m`, `expiring_15m`, `unknown_timeout`, etc.), `inference_routable` yes/no.

### C. Session Details

Sections:

1. Session identity
2. Provider information (adapter fields + availability map)
3. GPU and system resources
4. Runtime information
5. Model details
6. API health (probe history)
7. Connection details
8. Timeout estimate and confidence (full Section 5 display)
9. Heartbeat history (recent + gap markers)
10. Logs (worker/runtime, redacted)
11. Deployment history
12. Error history
13. Event timeline (Section 9)

### D. Workers

All registered workers: identity, provider, capabilities (GPU class, engines), health, last heartbeat, assigned deployments, credential status (active/rotated - never secret values).

### E. Deployments

Model × session bindings; status; gateway eligibility flag; endpoint health; fallback group; last successful inference.

### F. Monitoring and Logs

Centralized views (filterable by session/worker/severity/time):

- Worker logs
- Runtime logs
- Model loading errors
- API errors
- Heartbeat events
- Connection failures
- Session status transitions
- Timeout notifications

### G. Notifications

Alert list with severity, threshold rule, session/worker ref, created_at, acknowledgement status, ack_by/ack_at.

---

## 8. Automatic refresh and notifications

### 8.1 Live updates

| Mechanism | Use |
|---|---|
| WebSocket or SSE from Dashboard BFF → CCC | Primary live session list + status events |
| Client polling fallback | 15-30s interval if WS/SSE unavailable |
| Avoid | Full page reloads; sub-5s aggressive polling |

Dashboard must update without manual refresh.

### 8.2 Default notification thresholds (configurable)

| Threshold | Default | Type |
|---|---|---|
| Remaining ≤ 60 minutes | 60 min | Timeout warning |
| Remaining ≤ 30 minutes | 30 min | Timeout warning |
| Remaining ≤ 15 minutes | 15 min | Timeout warning (higher severity) |
| Worker heartbeat missing | 90s | Connection |
| API health check failed | 1 consecutive fail / 2 in 5 min | Health |
| Session offline | confirmation policy | Critical |
| Deployment unavailable | eligibility flip | Critical for gateway |

**These are initial KVX defaults, not guaranteed provider limits.**

### 8.3 Notification channels

| Phase | Channel |
|---|---|
| Phase 0-1 (now) | In-dashboard notifications only (Notification Service + page G) |
| Later (documented, not built) | Browser Web Notifications (permission prompt); optional email/webhook if zero-cost compatible |

Avoid excessive polling and free-tier quota burn (see ZERO_COST_ANALYSIS.md).

---

## 9. Session history and event timeline

### 9.1 Event types (minimum)

- Session registered
- Worker connected
- Model loading started
- Model became ready
- First successful inference
- Heartbeat missed
- API became unhealthy
- API became healthy
- Timeout warning generated
- Session disconnected
- Session confirmed stopped
- Worker reconnected
- Deployment removed
- Deployment added
- Status transition (from → to)
- Timeout confidence changed

### 9.2 Observed vs inferred

| Kind | Definition | Example |
|---|---|---|
| `observed` | Direct signal from provider, worker, or probe | Heartbeat received; probe HTTP 503; provider status API complete |
| `inferred` | CCC derived from rules | UNRESPONSIVE after missed heartbeats; EXPIRING_SOON expiry_warning from estimate |

Every SessionEvent stores: event_id, session_id, type, kind, payload, actor (worker|provider|ccc|owner), at.

Timeline UI badges: **Observed** vs **Inferred**.

---

## 10. Provider integration

### 10.1 Initial providers

| Provider | Adapter | Monitoring status | External inference serving (policy) |
|---|---|---|---|
| Kaggle | provider/kaggle | CONDITIONAL — status API + documented 12h max exist; no public authoritative expiry timestamp found | **UNVERIFIED** — AUP risk (server farming); routing **disabled by default** until policy evidence + owner approval |
| Google Colab | provider/colab | CONDITIONAL — documented 12h max; idle/lifetime not published as timestamps; no public remaining-time API found | **UNVERIFIED** — abuse/idle policy; routing **disabled by default** until policy evidence + owner approval |
| Generic Linux GPU | provider/generic_linux | UNVERIFIED for KVX (not yet validated); easiest to instrument fully | CONDITIONAL — depends on owner host network/security policy |

**Evidence labels (C-05) — use consistently:**

| Label | Meaning |
|---|---|
| `VERIFIED` | Supported by an authoritative source or reproducible test |
| `CONDITIONAL` | Depends on provider policy, configuration, or eligibility |
| `UNVERIFIED` | Insufficient evidence |
| `BLOCKED` | Explicitly disallowed or technically unsupported |

**Distinctions that must be preserved:**

1. Technically possible ≠ officially documented  
2. Officially documented ≠ provider-policy permitted  
3. Provider-policy permitted ≠ tested  
4. Tested ≠ approved for KVX integration  

**No provider is `VERIFIED` for authoritative expiration timestamps.**  
**No provider is `VERIFIED` for external inference serving policy in Phase 0.**  
Kaggle and Colab external inference serving are evaluated **independently** — never generalized from one to the other.

**Status legend (feature-level marks used elsewhere):**

| Mark | Meaning |
|---|---|
| verified | Official docs/API tested and sufficient for claimed monitoring feature |
| conditional | Partial official support; feature possible with documented limits |
| unsupported | Provider policy/docs prohibit the integration approach |
| unverified | Not yet validated against official sources/tests |

**No provider is marked verified for authoritative expiration timestamps in Phase 0.**

### 10.2 Investigation scope (official sources only)

Evaluate for each provider:

- Session state visibility
- Runtime duration information
- GPU information
- Worker execution
- Background processes
- External API serving
- Network connectivity
- Session termination behavior

### 10.3 Policy constraints (owner-accepted)

- Owner accepts temporary session expiration.
- Do **not** attempt to evade session limits, artificially maintain sessions, or disguise prohibited background workloads.
- Do **not** assume that permission to execute a notebook automatically permits an externally accessible persistent inference service.
- Do **not** scrape private APIs or use artificial keepalive mechanisms.
- Mark integrations only from evidence using VERIFIED / CONDITIONAL / UNVERIFIED / BLOCKED.
- Kaggle external inference serving: **UNVERIFIED** policy — treat as policy-risk until owner legal review and explicit approval.
- Colab external inference serving: **UNVERIFIED** policy — evaluated independently of Kaggle; idle/background service patterns at risk of termination.
- If official policy evidence is unavailable, integration remains UNVERIFIED and **external inference routing is disabled by default** for that integration.

### 10.4 Adapter interface (monitoring contract)

```text
ProviderAdapter
  list_sessions() -> ProviderSessionSnapshot[]
  get_session(provider_session_id) -> ProviderSessionSnapshot | null
  get_documented_caps() -> { session_cap?: duration, idle_cap?: duration|null, ... }
  to_unified_fields(snapshot) -> Partial<ComputeSession>
  estimate_timeout(session) -> TimeoutResult
  verify_policy_status() -> evidence_record
```

Adapters return raw provider fields + availability flags; CCC owns rollup and estimate policy.

---

## 11. API Gateway integration

### 11.0 Inference networking (C-04 — CRITICAL, unresolved)

**Heartbeat success does not make a worker's inference API reachable by the gateway.** Worker→control-plane monitoring traffic and gateway→worker inference traffic are different paths.

Full option analysis: [SYSTEM_ARCHITECTURE.md](./SYSTEM_ARCHITECTURE.md) §9.1.

| Option | Summary | Owner-approved? |
|---|---|---|
| **A — Provider-reachable endpoint** | Gateway dials a worker/provider URL; endpoint auth + registration updates required; high provider-policy dependency | **No** |
| **B — Worker-initiated outbound tunnel** | Worker holds outbound connection; gateway forwards inference over it; no worker listening port; high complexity | **No** |
| **C — No external inference routing** | Monitor only; deployments not routed externally; default posture when policy evidence absent | **No** (but used as **default disabled** posture) |

**Requirements until an option is approved:**

1. Do **not** mark any option owner-approved.  
2. External inference routing **disabled by default** where provider-policy evidence for serving is unavailable.  
3. Track `monitoring_ok` vs `inference_routable` separately on every deployment.  
4. **Never mark a deployment healthy solely because the heartbeat succeeds.**  
5. A worker may be `RUNNING + connected` while its inference deployment is unavailable — dashboard must show both facts.  

### 11.1 Session availability is not model availability

| Layer | Question |
|---|---|
| Session | Is the compute session/worker alive? |
| Deployment | Is this model bound and API healthy? |
| Eligibility | Can the gateway route to it right now? **(requires inference_routable path, not just heartbeat)** |

A session can be RUNNING while its vision model API is unhealthy **or while no approved inference networking path exists**.

### 11.2 Automatic routing rules

1. Select only **healthy eligible** deployments.
2. Avoid offline or unresponsive workers.
3. Avoid deployments whose API is unhealthy.
4. Support configured **fallback** deployments (explicit list, ordered).
5. **Never** silently claim a model is available when it is not.
6. If no healthy target → clear error (e.g. 503 model_unavailable), not a silent wrong model.

### 11.3 Manual routing rules

1. Respect the **exact** requested deployment.
2. If unavailable → clear, specific error.
3. **Do not** silently substitute another model.

### 11.4 Stable client API

The unified KVX client API (model, deployment optional) remains stable even when upstream session URLs change. Gateway resolves current endpoint from Deployment Registry + CCC health. Clients never bind to raw notebook URLs.

### 11.5 Eligibility algorithm

```text
eligible(deployment) =
  deployment.enabled
  AND deployment.inference_routable == true          # C-04: approved networking path exists
  AND session.lifecycle not in (STOPPED, OFFLINE, FAILED, UNKNOWN-blocking)
  AND worker_connection == connected
  AND api_server_status == healthy
  AND inference_endpoint_health in (healthy, degraded_if_allowed)
  AND health_data_fresh == true                      # C-06: stale health never counts as healthy
  AND (not expiring-blocking OR remaining > configured_min_remaining)
  AND provider_policy_flag == allow_routing
```

**Fail closed:** if eligibility cannot be established (stale control plane, revoked credentials, unknown routability) → **not eligible**. Never silently route.

Config flag blocking_expiring_soon (default: warn only at 30m; optional hard-block at 15m) is owner-configurable — applied to **expiry_warning**, not to lifecycle.

---

## 12. Zero-cost infrastructure

See [ZERO_COST_ANALYSIS.md](./ZERO_COST_ANALYSIS.md) for full quota tables. CCC-relevant summary:

### 12.1 Recommended $0 stack

| Layer | Choice | Role in CCC |
|---|---|---|
| Dashboard static | Cloudflare Pages | Host UI |
| API / BFF | Cloudflare Workers | CCC read APIs, WS/SSE edge where possible |
| Primary DB | Cloudflare D1 | Sessions, deployments, events, notifications |
| Hot config/cache | Workers KV (sparingly) | Flags; avoid high write rates (1k writes/day free) |
| Realtime coordination | Durable Objects (SQLite-backed) | Optional: per-session live state if WS fanout justified |
| Scheduling | Cron Triggers | Timeout sweeps, health rollups |
| Logs | Workers Logs + D1 aggregates | Limited retention on free |

### 12.2 Key free-tier limits (as of research 2026-11)

| Product | Free limit | CCC risk |
|---|---|---|
| Workers requests | 100,000/day | Heartbeat ingress + dashboard API |
| Workers CPU | 10 ms/request | Keep handlers light |
| D1 rows read | 5,000,000/day | Watch unindexed scans |
| D1 rows written | 100,000/day | Heartbeat/event writes |
| D1 storage | 5 GB (10 DBs, 500 MB/db) | Event retention |
| KV writes | 1,000/day | Do not store heartbeats in KV |
| DO requests | 100,000/day (SQLite) | Only if justified |
| Cron | 5 triggers/account, 10 ms CPU | Batch sweeps |

**Do not enable billing. Do not introduce mandatory paid monitoring services.**

### 12.3 Budget discipline

- Aggregate heartbeats (upsert session row) rather than insert every beat into D1 when possible; keep a capped ring of recent beats.
- Probe on intervals aligned to free limits.
- Prefer change-events over high-frequency full-table rewrites.
- Document potential overage: free plan **fails closed** at limits (no surprise bill if billing disabled) - but service gaps until 00:00 UTC reset.

### 12.4 Degraded mode under quota exhaustion or control-plane failure (C-06)

**A free-tier quota limit has real operational consequences.** When Cloudflare (or any selected free service) hits a quota or becomes unavailable, the system enters **degraded mode** — it does not pretend everything is fine.

**Failure classes (must be distinguished in dashboard and events):**

| Class | Example | Not the same as |
|---|---|---|
| **Provider failure** | Kaggle/Colab ends session | Control-plane outage |
| **Worker failure** | Heartbeat stops; process crashed | Quota exhaustion |
| **Control-plane failure** | Workers/D1 erroring or unreachable | Worker offline |
| **Quota exhaustion** | D1 writes refused until 00:00 UTC; Workers 1027 | Provider session end |

**Required degraded-mode behavior:**

1. **Never present stale health information as current.** Age every health fact.  
2. **Show the last successful update timestamp** on sessions, deployments, and overview.  
3. **Distinguish `UNKNOWN` from `OFFLINE`.** Quota blindness → `UNKNOWN` / `EXPIRY_UNKNOWN`, **not** `OFFLINE` (offline is a positive claim of confirmed unavailability).  
4. **When health information becomes too old (stale threshold), do not treat the deployment as healthy** → eligibility fails (`health_data_fresh == false`).  
5. **Security-critical gateway operations fail closed** — no established eligibility → no route.  
6. **Do not silently route to a deployment whose eligibility cannot be established.**  
7. **Preserve a clear degraded-service explanation in the dashboard** (banner: what is degraded, what still works, when data was last good).  
8. **Resume normal operation automatically** when quota availability returns (next UTC day or recovered service); clear degraded banner; recalc timestamps.

**Degraded-mode effects by subsystem:**

| Subsystem fails | Effect | Dashboard shows |
|---|---|---|
| Heartbeat writes | Presence ages; may go UNRESPONSIVE by miss **or** UNKNOWN if control plane cannot read | Last heartbeat timestamp; control-plane health flag |
| Event recording | Timeline gaps | “Events unavailable since T” |
| Health probes | Eligibility cannot be refreshed → **not eligible** | Stale health + fail-closed note |
| Notifications | Alerts delayed/queued | Delay notice; do not claim “no alerts” |
| Registration | New workers rejected until recovered | Registration unavailable banner |
| Dashboard reads | Stale cache only if labeled with age | Never unlabeled cache as live |

Full quota tables and limits: [ZERO_COST_ANALYSIS.md](./ZERO_COST_ANALYSIS.md). Risks: [RISKS_AND_LIMITATIONS.md](./RISKS_AND_LIMITATIONS.md).

---

## 13. Security and privacy

Full detail: [SECURITY_AND_PRIVACY.md](./SECURITY_AND_PRIVACY.md). CCC requirements:

| Control | Requirement |
|---|---|
| Secure worker registration | Owner-approved or token-gated join |
| Unique worker identities | One worker_id per agent instance |
| Scoped credentials | Token scope: single worker/session; short TTL; **worker ≠ client credentials** |
| Rotation/revocation | Documented lifecycle with **max propagation window** (not claimed instantaneous); audit |
| Secure secret storage | Secrets never plaintext in ordinary D1; references ≠ secrets; encryption keys managed separately; **KV not assumed vault** (SECURITY §2) |
| Secret redaction | Logs and dashboard redact keys/tokens/URLs with credentials |
| Owner-only dashboard | AuthN/AuthZ; no public CCC routes |
| Session access control | Owner (and future roles) only |
| Forged heartbeats | Signatures + registry binding + nonce/replay/skew + rate limits (SECURITY §8; algorithm **proposed, not approved**) |
| Unauthorized registration | Registration tokens; deny-by-default |
| Public responses | Never expose provider credentials, KVX master keys, upstream API keys, private signing keys, encryption keys |

---

## 14. Documentation set (this phase)

Created under docs/phase0/:

| File | Role |
|---|---|
| INDEX.md | Phase 0 index |
| KVX_COMPUTE_CONTROL_CENTER.md | This document |
| PROJECT_VISION.md | Vision + CCC alignment |
| REQUIREMENTS.md | Functional/non-functional requirements |
| SYSTEM_ARCHITECTURE.md | Component architecture incl. Launcher + CCC |
| ZERO_COST_ANALYSIS.md | $0 infrastructure |
| FEASIBILITY_STUDY.md | Feasibility of CCC monitoring |
| GPU_INFRASTRUCTURE_RESEARCH.md | Provider research |
| TECHNOLOGY_STACK_COMPARISON.md | Stack choices |
| SECURITY_AND_PRIVACY.md | Security |
| RISKS_AND_LIMITATIONS.md | Risks |
| DEVELOPMENT_ROADMAP.md | Roadmap |
| PHASE_0_ACCEPTANCE_CRITERIA.md | Acceptance criteria |
| OPEN_QUESTIONS.md | Unresolved questions |

Continuity files at repo root: AGENTS.md, PROJECT_MEMORY.md, ROADMAP.md, TASKS.md, CHANGELOG.md.

---

## 15. Execution boundaries (Phase 0)

This document set is **documentation and architecture only**.

DO NOT in this phase:

- Start implementation
- Create cloud resources
- Deploy monitoring services
- Install packages
- Modify the Strata repository
- Modify existing Docker, Nextcloud or Immich services
- Request real provider credentials
- Enable billing
- Introduce mandatory paid services
- Claim provider integration is approved without evidence
- Claim that an estimated timeout is exact

---

## 16. Open items

See [OPEN_QUESTIONS.md](./OPEN_QUESTIONS.md). Top CCC questions:

1. **Inference networking method (Option A / B / C)** — critical unresolved architecture decision.  
2. Heartbeat signature algorithm (Ed25519 vs HMAC) — proposed, not owner-approved.  
3. Exact free-tier heartbeat write budget once N sessions are registered.  
4. Owner policy on external inference endpoints (Kaggle and Colab evaluated independently).  
5. Whether Durable Objects are justified vs Workers+D1 polling for live dashboard.  
6. Revocation propagation window (max) — proposed number needs approval.  
7. Browser notification opt-in UX later phase.

---

*End of KVX Compute Control Center architecture document. Awaiting owner review before implementation.*
