# REQUIREMENTS

**Phase:** 0  
**Date:** 2026-11-14  
**Source:** KVX Compute Control Center specification

## 1. Functional requirements

### FR-CCC-01 Central session inventory
The system SHALL register and list all connected sessions in one dashboard across **all supported provider categories: Kaggle, Google Colab, generic Linux, and future provider adapters** (filter by provider; no provider-specific table assumptions).

### FR-CCC-02 Status visibility
The system SHALL show for each session the **lifecycle state** (PENDING, STARTING, INITIALIZING, RUNNING, BUSY, UNRESPONSIVE, OFFLINE, STOPPED, FAILED, UNKNOWN) **and separately** the **expiry warning** (NONE, EXPIRING_SOON, EXPIRY_UNKNOWN) — using the two-field model in KVX_COMPUTE_CONTROL_CENTER.md §4. The expiry warning SHALL NOT replace the lifecycle state.

### FR-CCC-03 Distinct status axes
The system SHALL maintain and display separately:
1. Provider session status  
2. Worker connection status  
3. Model runtime status  
4. Inference API health  

These SHALL NOT be interchangeable.

### FR-CCC-04 Timeout monitoring
The system SHALL display provider-reported expiration (when authoritative), estimated expiration, remaining countdown, last calculation time, timeout source, calculation base timestamp, and confidence (CONFIRMED | ESTIMATED | UNKNOWN).

### FR-CCC-05 Timeout honesty
The system SHALL NOT invent exact expiration times or present estimates as official provider expirations. Insufficient data SHALL display UNKNOWN. Documented maximum durations SHALL NOT be presented as guaranteed durations.

### FR-CCC-06 Recalculation
The system SHALL recalculate timeout estimates when new reliable information arrives (reconnect, new base timestamp, adapter/config change, provider status change).

### FR-CCC-07 Worker heartbeat protocol
The system SHALL accept periodic worker heartbeats with configurable interval and expiration threshold, detect missed heartbeats, handle reconnection, reject duplicates and replays, validate identity and signatures, enforce clock-skew tolerance and rate limits, support key rotation/revocation, and support graceful shutdown reporting. Heartbeat success SHALL NOT be treated as proof of inference API health or gateway routability.

### FR-CCC-08 Outbound-first connectivity (monitoring)
Workers SHALL communicate monitoring data (heartbeats, metrics, status) via outbound HTTPS push or polling. The system SHALL NOT require an exposed inbound port on a temporary notebook **for monitoring**. This requirement does **not** by itself provide gateway→worker inference networking (see FR-CCC-18).

### FR-CCC-09 Model and deployment binding
The system SHALL show which models run in each session and which deployments are available for API requests, distinguishing `monitoring_ok` from `inference_routable`.

### FR-CCC-10 API health
The system SHALL probe inference endpoints and reflect health in session detail, deployments page, and gateway eligibility. Health data SHALL carry a last-successful-update timestamp; stale health SHALL NOT count as healthy.

### FR-CCC-11 Dashboard pages
The system SHALL provide pages: Overview, Compute Sessions, Session Details, Workers, Deployments, Monitoring and Logs, Notifications (spec §7).

### FR-CCC-12 Automatic refresh
The dashboard SHALL update automatically without manual page refresh (WebSocket/SSE preferred; limited polling fallback).

### FR-CCC-13 Notification thresholds
The system SHALL support configurable defaults including 60/30/15 minutes remaining, heartbeat missing, API health failed, session offline, deployment unavailable. In-dashboard notifications first.

### FR-CCC-14 Event timeline
The system SHALL record session events and distinguish observed vs inferred (spec §9).

### FR-CCC-15 Provider adapters
Each provider SHALL use an isolated adapter. Monitoring SHALL NOT depend on a provider-specific implementation.

### FR-CCC-16 Gateway eligibility
Automatic routing SHALL use deployment health **and an established inference networking path**; manual routing SHALL NOT silently substitute models; client API SHALL remain stable when upstream URLs change (spec §11). Provider-specific upstream URLs and keys SHALL remain hidden from clients.

### FR-CCC-17 Launcher coexistence
The system SHALL preserve the independent KVX Launcher architecture for session start/stop and worker injection.

### FR-CCC-18 Worker-to-Gateway inference networking (C-04)
The system SHALL document and treat as **unresolved owner decision** the path by which gateway inference requests reach a worker (Option A provider-reachable endpoint, Option B worker-initiated outbound tunnel, or Option C no external inference routing). Until an option is owner-approved, external inference routing SHALL be **disabled by default** where provider-policy evidence for serving is unavailable. Heartbeat success alone SHALL NEVER establish `inference_routable`.

### FR-CCC-19 Lifecycle vs expiry separation (C-07)
The system SHALL store lifecycle state and expiry warning as separate fields. `EXPIRING_SOON` SHALL NOT be a lifecycle state.

### FR-CCC-20 Timestamp precision (C-09)
The system SHALL distinguish provider session creation/start, provider runtime start, worker runtime start, first heartbeat, last heartbeat, provider-reported expiration, and estimated expiration. First worker RUNNING / first heartbeat SHALL NOT be recorded as provider session start.

### FR-CCC-21 Degraded mode (C-06)
On quota exhaustion or control-plane degradation the system SHALL: never present stale health as current; show last successful update timestamps; distinguish UNKNOWN from OFFLINE; fail closed for gateway eligibility; display a degraded-service explanation; and resume automatically when service returns.

### FR-CCC-22 Secret storage (C-01)
Secrets SHALL NOT be stored as plaintext in ordinary D1 columns. Secret references SHALL NOT be treated as secrets. Encryption keys SHALL be managed separately from encrypted values. Dashboard clients SHALL NOT receive provider credentials or KVX master/control secrets. If free infrastructure cannot securely support a requirement, the capability SHALL be marked unresolved rather than weakening the requirement. Workers KV SHALL NOT be described as automatically a secure secret vault.

### FR-CCC-23 Credential revocation (C-03)
Revocation SHALL follow: owner initiates → control plane records → future auth rejected → cached authorization invalidated within a **documented maximum propagation window** → revoked sessions ineligible → audited → re-registration requires new owner-authorized grant. Revocation SHALL NOT be described as instantaneous unless architecture guarantees it.

## 2. Non-functional requirements

### NFR-01 Zero cost
Mandatory infrastructure cost SHALL remain $0. Billing SHALL NOT be automatically activated. No mandatory paid monitoring service. No paid dependency without explicit owner approval. No unexpected usage-based billing.

### NFR-02 Accuracy
Status and timeout displays SHALL accurately represent available vs unsupported provider fields.

### NFR-03 Owner-only access
Dashboard and CCC APIs SHALL be owner-only; secrets SHALL NOT appear in public responses or client-side code.

### NFR-04 Provider isolation
Kaggle and Colab compute SHALL remain independent; no combined GPU/memory pool.

### NFR-05 Free-tier budget
Monitoring frequency SHALL respect Cloudflare (and other) free-tier quotas; avoid excessive polling. Free-tier resources SHALL NOT be described as unlimited. Unverifiable limits SHALL be labeled unverified with a verification date or marked for future research.

### NFR-06 Evidence-based integration marks
Provider integrations SHALL be marked using the consistent labels **VERIFIED | CONDITIONAL | UNVERIFIED | BLOCKED** (and feature-level verified | conditional | unsupported | unverified where used) based on evidence only. Kaggle and Colab external inference serving SHALL be evaluated independently. Technically possible, officially documented, policy-permitted, tested, and owner-approved SHALL remain distinct.

### NFR-07 Documentation completeness
Phase 0 SHALL deliver the document set listed in INDEX.md and continuity files.

### NFR-08 Billing safety (C-11)
No automatic billing activation. Optional paid alternatives MAY be documented separately and clearly labeled as optional and requiring owner approval.

## 3. Out of scope (Phase 0)

- Implementation code
- Cloud resource creation
- Package installation
- Strata / Docker / Nextcloud / Immich modifications
- Real provider credentials
- Billing enablement
- Claims of approved provider integration without evidence

## 4. Traceability

| Requirement area | Primary doc |
|---|---|
| Session model / status / timeout / heartbeat | KVX_COMPUTE_CONTROL_CENTER.md |
| Inference networking options | SYSTEM_ARCHITECTURE.md §9.1 + CCC §11.0 |
| Architecture components | SYSTEM_ARCHITECTURE.md |
| Provider evidence | GPU_INFRASTRUCTURE_RESEARCH.md |
| Cost / degraded mode | ZERO_COST_ANALYSIS.md + CCC §12.4 |
| Security / secrets / revocation | SECURITY_AND_PRIVACY.md |
| Acceptance | PHASE_0_ACCEPTANCE_CRITERIA.md |
| Unresolved decisions | OPEN_QUESTIONS.md |
