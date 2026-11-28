# SECURITY_AND_PRIVACY

**Phase:** 0  
**Date:** 2026-11-14 (correction pass: 2026-11-14)  
**Corrections:** C-01 (secret storage), C-02 (heartbeat signing), C-03 (revocation propagation)

## 1. Threat model (summary)

| Threat | Mitigation |
|---|---|
| Forged heartbeats | Signed payloads; registered keys; nonce window; replay rejection; rate limits |
| Unauthorized worker registration | Registration tokens; owner approval; deny-by-default |
| Stolen worker token | Short TTL; scope to worker_id/session; revocation with propagation window |
| Dashboard exposure | Owner-only AuthN/AuthZ; no public CCC routes |
| Secret leakage in logs/UI | Redaction; never log full tokens/URLs with credentials |
| Client-side key theft | No master/provider/API keys in browser JS or public API responses |
| Gateway misuse | Eligibility checks; no silent substitution; audit actions |
| Session hijack of control plane | HTTPS only; rotate credentials; bind worker↔session |
| Provider credential theft | Encrypted secret store (not plaintext D1); Launcher-only access |
| Replay of captured heartbeats | Nonce window + timestamp skew + signature |
| Stale authorization after revocation | Documented max propagation window; fail-closed gateway |

## 2. Secret storage model (C-01)

### 2.1 Secret categories — distinctions that must not be blurred

| Category | What it is | Where it lives (design) | Never |
|---|---|---|---|
| **Secret reference** | Pointer/name to a secret (e.g. `secret_ref`, `endpoint_ref`) | Ordinary D1 columns (plaintext OK — it is not the secret) | Treat the reference as the secret itself |
| **Encrypted secret value** | Ciphertext of a real secret | Encrypted store; D1 column only if application-layer encrypted | Store as plaintext in ordinary D1 columns |
| **Encryption key** | Key that decrypts secret values | Managed **separately** from ciphertext (e.g. Cloudflare secret / KMS-equivalent); never co-located with encrypted values in the same readable store | Store key beside the encrypted blob it protects |
| **Cloudflare secrets** | Platform-injected secret values for Workers | Cloudflare Workers secrets (encrypted at rest, injected at runtime) | Assume any other Cloudflare product (e.g. KV) is automatically a secure vault |
| **Worker private signing key** | Private half of worker signing keypair (or HMAC secret) | Server-side only; delivered to exactly one worker over secure channel at registration | Expose to browser, other workers, dashboard, logs, or client API |
| **Provider credentials** | Kaggle/Colab/API keys owned by the owner | Launcher-side secure storage; encrypted if persisted | Send to dashboard clients; log; put in heartbeat payloads |
| **Client API keys** | Keys held by API clients of the stable KVX client API | Client-side by design; verified server-side (hashed) | Confuse with worker credentials or master keys |

### 2.2 Hard requirements

1. **Secrets must never be stored as plaintext in ordinary D1 columns.** If a value is a real secret (credential, private key, API key, bearer token), it is either encrypted with a separately managed key or held outside D1.
2. **A secret reference is not the secret.** `endpoint_ref` / `secret_ref` values may live in D1; resolving the reference requires server-side authorization and the actual secret store.
3. **Encryption keys are managed separately from encrypted values.** Key material never shares a row, table dump, or backup with the ciphertext it protects.
4. **Only authorized server-side components may retrieve the secrets they require.** Least privilege: Launcher may read provider credentials; Gateway may read deployment endpoint auth material; Dashboard BFF must not read provider credentials; browser never receives them.
5. **Dashboard clients must never receive provider credentials or KVX master/control secrets.** Public/dashboard API responses are scrubbed by allow-list, not by hope.
6. **Logs and error messages must redact credentials and sensitive URL parameters** (query tokens, `Authorization`, `api_key`, userinfo in URLs).
7. **Secret rotation and recovery procedures must be documented** (§2.3).
8. **If the selected free infrastructure cannot securely support a requirement, mark that capability unresolved** rather than weakening the requirement. (See §2.4 — Cloudflare KV is not assumed to be a vault.)

### 2.3 Rotation and recovery (documented procedure requirements)

| Procedure | Requirement |
|---|---|
| Rotation | Owner-initiated or scheduled; new secret written first; consumers switched; old secret revoked; audit entry written |
| Recovery | Lost encryption key = encrypted values unrecoverable unless a documented backup split exists; recovery path must be defined before production secrets are stored, or the capability stays **unresolved** |
| Worker signing key rotation | Overlap window where old+new accepted **or** forced re-registration; documented in §4 |
| Provider credential rotation | Launcher-side only; dashboard never caches these values |
| Audit | Every rotation/revocation records actor, time, target (reference only — never the secret value) |

### 2.4 Unresolved: free-tier secret storage capability

**Status: UNRESOLVED (owner decision / further research).**

- Cloudflare **Workers secrets** are the design candidate for control-plane secrets.
- **Workers KV must not be described as an automatic secure secret vault.** KV free tier has no documented per-secret ACL model suitable for treating it as the system of record for high-value secrets; any KV use for secret-adjacent data requires an explicit threat model.
- If a requirement (e.g. encrypted secret value storage with separately managed keys and recovery) cannot be met on the chosen free stack, it remains **unresolved** — not silently downgraded.

## 3. Worker registration

1. Owner creates registration grant (single-use or short-lived token) in Dashboard.  
2. Launcher or operator exchanges grant → `worker_id` + worker signing key + scoped auth token.  
3. Worker Registry stores **public key material only** (public verification key). Private signing keys are never written to ordinary D1 columns.  
4. New workers without valid grant rejected.  
5. Registration events are audited.

## 4. Identity and credentials

- Unique `worker_id` per agent instance.  
- Heartbeats must match registry binding `worker_id` ↔ `session_id`; mismatch → reject + security event.  
- **Worker credentials and client API credentials are separate systems.** A worker token never authenticates as an API client; a client key never authenticates heartbeats.

| Credential | Scope | TTL guidance |
|---|---|---|
| Worker auth token | one worker | hours; refresh on reconnect |
| Worker signing key (private) | one worker | rotate on schedule / compromise |
| Owner session | dashboard | standard session policy |
| Provider API keys (Kaggle etc.) | Launcher only | never sent to dashboard clients |
| KVX master/control secrets | server-side only | Cloudflare secrets (platform) |
| Client API keys | one client | hashed server-side; owner-issued |

## 5. Secure endpoint storage

- Inference endpoint URLs and any embedded tokens: **secret reference** in D1 + encrypted value / server-side secret outside plaintext columns.  
- Dashboard shows redacted host/path or hash when sensitive.  
- Deployment Registry stores `endpoint_ref`, not raw `Authorization` headers in readable columns.

## 6. Secret redaction rules

Applies to: Worker logs, runtime logs, Session Events, probe errors, notification payloads, dashboard API JSON, gateway error responses.

Redact patterns: `api_key`, `token`, `password`, `Authorization`, `Bearer`, private signing keys, provider key material, full URLs with userinfo/query secrets.

## 7. Access control

| Surface | Rule |
|---|---|
| Dashboard pages A–G | Owner authenticated only |
| CCC read APIs | Owner session |
| Worker heartbeat write | Worker token + signature |
| Gateway client API | Separate client auth model (stable API); does not grant dashboard access |
| Admin destructive actions (stop session, revoke) | Owner only + audit log |
| Secret resolution endpoints | Server-to-server; never exposed to browser |

## 8. Heartbeat signature and key management (C-02)

### 8.1 Required protocol properties

Every heartbeat MUST support verification of:

| Property | Mechanism (design) |
|---|---|
| **Worker identity** | `worker_id` bound in payload and to signature key |
| **Session identity** | `session_id` bound in payload; must match registry binding |
| **Timestamp** | `sent_at` (UTC); used with server receive time for skew checks |
| **Unique nonce** | Per-message random value; duplicate window rejection |
| **Payload integrity** | Signature covers canonical serialization of payload (all monitored fields) |
| **Signature verification** | Server verifies with registered public/secret key before accepting state |
| **Replay rejection** | Nonce already seen in window → reject; `sent_at` too old/future beyond skew → reject |
| **Clock-skew tolerance** | Configurable budget (design default candidate: ±120s for acceptance; expiry math still uses server receive time) |
| **Rate limiting** | Per `worker_id` and per source; fail closed under abuse |
| **Key rotation** | Overlap or forced re-register (§8.3) |
| **Key revocation** | Immediate reject on next request after control-plane records revocation (§9) |

### 8.2 Candidate algorithms — PROPOSED, not owner-approved

| Option | Pros | Cons |
|---|---|---|
| **Ed25519 (asymmetric)** | Public key in registry; private key only on worker; no shared secret to leak server-side | Slightly more CPU; keypair management |
| **HMAC (symmetric)** | Simple; fast | Same secret on server and worker; server compromise reveals all worker keys; worse multi-tenant blast radius |

**Proposed initial approach (TECHNICAL DECISION — NOT OWNER-APPROVED):** Ed25519 signatures over a canonical payload, with the public verification key stored in the Worker Registry and the private key issued once to the worker at registration.

- This remains a **proposal** until the owner explicitly approves it.
- HMAC remains a documented fallback if Ed25519 proves impractical in a given notebook environment.
- **Documentation does not claim either is implemented.** No code exists in Phase 0.

### 8.3 Key handling rules

- A worker **private** signing key must never be exposed to the browser, the dashboard, other workers, logs, or the client API.  
- Rotation: either (a) dual-key acceptance window, or (b) revoke + owner-authorized re-registration; whichever is chosen must be documented before implementation.  
- Revocation: see §9.  
- Compromise response: revoke key, audit, require new grant.

### 8.4 Canonicalization note

The exact canonical payload encoding (e.g. sorted-keys JSON, JCS, or length-prefixed fields) is a **proposed technical decision** pending owner approval; whichever is chosen must be specified before implementation to avoid signature mismatches.

## 9. Credential revocation propagation (C-03)

Revocation is **not** instantaneous across every distributed component. The architecture MUST document a maximum propagation window.

### 9.1 Revocation lifecycle

1. **Owner initiates revocation** (dashboard action: revoke worker, rotate key, revoke client key, revoke grant).  
2. **Control plane records revocation** (durable revocation entry: target reference, actor, time, reason).  
3. **Future authentication requests are rejected** (server checks revocation state on every auth path that can be made to do so).  
4. **Cached authorization state is invalidated within a documented maximum propagation window.**  
   - Phase 0 design requirement: define the window (candidate: ≤ 60 seconds for dashboard BFF caches; gateway eligibility cache must re-check or TTL ≤ window).  
   - Exact number is a **proposed technical decision — not owner-approved**.  
5. **Existing worker sessions become ineligible when their credentials are revoked** (heartbeats rejected → UNRESPONSIVE path; deployments not eligible while auth invalid — gateway **fails closed**).  
6. **Revocation events are audited** (who, what reference, when).  
7. **Re-registration requires a new owner-authorized grant** (old worker_id/key material is not silently reactivated).

### 9.2 Honesty rule

Do **not** describe revocation as instantaneous across every distributed component unless the architecture can guarantee it (it cannot on a free-tier multi-component edge stack without central synchronous checks on every request). Always document the **maximum propagation window**.

## 10. Unauthorized registration protection

- Default deny.  
- Grants single-use or bound to owner action.  
- Audit all registrations.

## 11. What must never appear in public responses or client code

- Provider credentials  
- KVX master keys / control secrets  
- Upstream API keys  
- Worker private signing keys  
- Encryption keys for secret values  
- Unredacted endpoint secrets  

## 12. Privacy

- Dashboard is single-owner; session names/metrics are owner data.  
- No selling/telemetry of session content.  
- Logs retained per ZERO_COST limits; purge on schedule.  
- Model inference payloads: not stored by CCC unless explicitly logged for debug (default: do not store prompts in CCC).

## 13. Phase 0 boundary

No live secrets, no cloud IAM changes, no implementation in this phase — controls are design requirements only. Signature algorithm, canonicalization, propagation window, and free-tier secret-store choice remain **proposed or unresolved** pending owner approval.

## 14. Related

- [KVX_COMPUTE_CONTROL_CENTER.md](./KVX_COMPUTE_CONTROL_CENTER.md) §6 (heartbeat), §13 (security summary)  
- [SYSTEM_ARCHITECTURE.md](./SYSTEM_ARCHITECTURE.md) (inference networking options)  
- [OPEN_QUESTIONS.md](./OPEN_QUESTIONS.md) (token/API-key design, networking method)  
- [ZERO_COST_ANALYSIS.md](./ZERO_COST_ANALYSIS.md) (free-tier capability limits)
