# ZERO_COST_ANALYSIS

**Phase:** 0  
**Date:** 2026-11-14 (correction pass: 2026-11-14)  
**Constraint:** Target mandatory infrastructure cost **$0**.  
**Corrections:** C-06 (quota degraded mode), C-11 (zero-cost policy precision)

## 0. Financial policy (C-11)

| Rule | Status |
|---|---|
| Target mandatory infrastructure cost | **$0** |
| Automatic billing activation | **Prohibited** |
| Paid service dependency | **Prohibited without explicit owner approval** |
| Unexpected usage-based billing | **Prohibited** (free plan fails closed when billing off) |
| Mandatory third-party paid monitoring | **Prohibited** |
| Optional paid upgrades | May be **documented separately** as optional; never assumed; never required for Phase 0–1 |

**Distinguish clearly:**

| Concept | Meaning in this document |
|---|---|
| Free-tier feasibility | Workload *can* fit within documented free quotas with discipline |
| Free-tier quota limits | Hard daily/monthly caps — **not unlimited**; exceeding fails closed / errors |
| Optional paid upgrades | Owner may choose later; out of scope unless explicitly approved |
| Services requiring a payment method | Must be flagged (e.g. some R2 checkout flows) — treat as friction even if $0 usage |
| Risk of quota exhaustion | Real operational consequence → degraded mode (§10) |
| Features that cannot be guaranteed at zero cost | e.g. high-frequency realtime fanout, email/SMS alerts, unlimited retention — document as non-guaranteed |

**Unverified limits:** If a current free-tier limit cannot be verified from authoritative documentation, label it **unverified** with a verification date or mark for future research. The tables below were checked against Cloudflare pricing/limits docs on **2026-11-14**; re-verify before build.

## 1. Goal

Run CCC monitoring (dashboard, session state, heartbeats, probes, notifications) within free-tier quotas, or document limits if impossible.

## 2. Recommended stack

| Layer | Product | Role |
|---|---|---|
| Static UI | Cloudflare Pages | Dashboard A–G |
| Edge API | Cloudflare Workers | CCC REST, auth, BFF |
| Database | Cloudflare D1 | sessions, workers, deployments, events, alerts |
| Cache/config | Workers KV (low write) | feature flags only — **not a secret vault by default** |
| Realtime | Durable Objects (SQLite) — optional | live session fanout if WS needed |
| Schedule | Cron Triggers | heartbeat expiry sweep, timeout rollup, probe batching |
| Logs | Workers Logs + D1 aggregates | debug + audit (short retention) |

**Do not enable billing. Do not add paid SaaS monitors.**

## 3. Free-tier limits (research 2026-11-14; re-verify before build)

Sources: Cloudflare Workers pricing/limits docs (as searched 2026-11-14). Limits reset 00:00 UTC daily unless noted. Exceeding free limits **fails closed** (errors) when billing is off — no surprise charges, **but real availability gaps** (see §10).

### 3.1 Workers

| Metric | Free |
|---|---|
| Requests | 100,000 / day |
| CPU per request | 10 ms |
| Subrequests | 50 / request |
| Cron triggers | 5 / account, 10 ms CPU each |

### 3.2 D1

| Metric | Free |
|---|---|
| Rows read | 5,000,000 / day |
| Rows written | 100,000 / day |
| Storage | 5 GB total |
| Databases | 10 |
| DB size | 500 MB |
| Queries / invocation | 50 |

### 3.3 Workers KV

| Metric | Free |
|---|---|
| Reads | 100,000 / day |
| Writes / deletes / lists | 1,000 each / day |
| Storage | 1 GB |

**Implication:** Do **not** store heartbeats or high-churn state in KV.

### 3.4 Durable Objects (SQLite-backed on Free)

| Metric | Free |
|---|---|
| Requests | 100,000 / day |
| Duration | 13,000 GB-s / day |
| SQLite rows read | 5,000,000 / day |
| SQLite rows written | 100,000 / day |
| Storage | 5 GB |
| Classes | 100 |

### 3.5 R2 (optional assets)

| Metric | Free |
|---|---|
| Storage | 10 GB-month |
| Class A ops | 1M / month |
| Class B ops | 10M / month |
| Egress | $0 |

### 3.6 Related free options (evaluation only)

| Product | Notable free limit | CCC fit |
|---|---|---|
| Cloudflare Pages | Static hosting | Dashboard |
| Cloudflare Queues | 10,000 ops/day | Optional async probe queue |
| Cloudflare Workflows | 3,000 steps/day | Optional multi-step jobs |

## 4. CCC request/write budget sketch

Assume defaults from CCC doc:

- Heartbeat every 30s per worker  
- API health probe every 60s per deployment  
- Provider poll every 120s per session (if used)  
- Dashboard live clients: WS/SSE preferred; poll 15–30s fallback  

### Example: 10 sessions, 10 deployments, 1 dashboard user

| Traffic | Approx/day | Free limit headroom |
|---|---|---|
| Heartbeats (10 × 2,880) | ~28,800 POSTs | Within 100k Workers req if co-located carefully |
| Health probes (10 × 1,440) | ~14,400 | OK |
| Provider polls (10 × 720) | ~7,200 | OK |
| Dashboard API + WS | variable | Prefer WS to cut polls |
| D1 writes (upsert session on beat + events) | must stay ≤ 100k | **Upsert; do not insert every field change as new rows blindly** |
| D1 reads (list + detail) | watch indexes | Index session_id, worker_id, status, updated_at |

**Risk:** Naive “insert heartbeat row every 30s” for many workers burns D1 writes. Prefer:

1. UPSERT `sessions.last_heartbeat_at` + metrics columns (1–2 row writes).  
2. Keep a **ring buffer** of last N heartbeats per session (cap total writes).  
3. Persist **events only on transitions**, not every beat.  
4. Aggregate probes into one health row per deployment.

### Scaling pressure points

| Sessions | Main bottleneck |
|---|---|
| ≤ 20 | Workers requests + D1 writes manageable with upserts |
| 20–50 | Need write discipline + probe coalescing |
| 50+ | May exceed free write/request quotas without batching Cron aggregation; document before promising |

## 5. Scheduling limitations

- Max 5 Cron Triggers per account on Free.  
- Each trigger ~10 ms CPU — batch work in one trigger with multiple statements carefully.  
- No long-running background workers on Free Workers (CPU per request).  
- DO alarms exist but count against DO request quotas.

## 6. Notification limitations

| Channel | Free feasibility |
|---|---|
| In-dashboard | Yes — D1 + polling/WS |
| Browser Web Notifications | Client-side; free; needs permission |
| Email | Not free on Cloudflare alone; defer or use owner’s existing mail carefully |
| SMS/push SaaS | Avoid mandatory paid |

Phase 0 decision: **in-dashboard only**; document browser notifications as later enhancement.

## 7. Overage / charge risk

| Risk | Mitigation |
|---|---|
| Accidental Workers Paid upgrade | Never enable billing; document account hygiene |
| R2 subscription checkout required | Only if R2 used; still free tier if enabled carefully |
| Third-party monitor SaaS trial → paid | Forbidden as mandatory dependency |
| D1 over-limit | Fail-closed on Free; alerts when usage > 80% of daily quota |

## 8. Verdict

**Feasible at $0** for a small-to-medium session fleet **if** write discipline (upserts, event-on-change, indexed reads) and probe budgets are enforced — **with degraded mode when quotas fail** (§10). Not a reason to enable paid plans in Phase 0. Free-tier resources are **not unlimited**.

## 9. Open cost questions

See OPEN_QUESTIONS.md — target session count, retention days for events, whether DO realtime is required, probe interval under pressure.

## 10. Quota exhaustion and degraded operation (C-06)

**Quota limits have operational consequences.** Full behavior spec: [KVX_COMPUTE_CONTROL_CENTER.md](./KVX_COMPUTE_CONTROL_CENTER.md) §12.4. Summary:

| Quota hit | Immediate effect | Required system behavior |
|---|---|---|
| D1 rows written (100k/day) | Heartbeat/event writes fail | Presence ages; never claim live write success; banner |
| D1 rows read (5M/day) | Queries fail | Dashboard shows stale-with-timestamp or error, not silent empty |
| Workers requests (100k/day) | API/heartbeats get Error 1027 | Control-plane degraded flag; workers may appear unresponsive due to **control-plane** failure, not worker failure |
| Workers CPU / DO limits | Handlers aborted | Same fail-closed eligibility |
| KV writes (1k/day) | Flag updates fail | Config reads may be stale — label age |

**Degraded-mode rules (non-exhaustive):**

1. Never present stale health as current — always show **last successful update timestamp**.  
2. Distinguish **UNKNOWN** (control plane blind) from **OFFLINE** (confirmed unavailable).  
3. Stale health → deployment **not healthy** → gateway **fails closed**.  
4. Dashboard shows a **degraded-service explanation** (what is failing, last good time).  
5. Resume normal operation when quota resets (00:00 UTC) or service recovers.  

**Failure taxonomy:** provider failure ≠ worker failure ≠ control-plane failure ≠ quota exhaustion — surface the difference.

## 11. Optional paid alternatives (documented only — not selected)

Clearly optional; require explicit owner approval; never Phase 0 dependencies:

| Alternative | Why mentioned | Approval status |
|---|---|---|
| Workers Paid ($5/mo class) | Removes daily request/CPU friction | **Not approved** |
| Paid APM / monitoring SaaS | Richer charts | **Forbidden as mandatory**; optional only if owner approves |
| Turso/Supabase paid | Larger SQL free-tier overflow | **Not approved** |

No payment method is required for the Phase 0 design as documented.
