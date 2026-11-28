# TECHNOLOGY_STACK_COMPARISON

**Phase:** 0  
**Date:** 2026-11-14  
**Constraint:** Prefer $0 mandatory cost; no billing enabled.

## 1. Control plane / dashboard hosting

| Option | Pros | Cons | $0? | Verdict |
|---|---|---|---|---|
| **Cloudflare Workers + Pages + D1** | Generous free tier; edge; Cron; tight ecosystem | 10 ms CPU/request; daily quotas; WS needs care | Yes | **Recommended** |
| Vercel / Netlify functions | Easy UI | Function limits; DB not included; quota risk | Partial | Backup for static only |
| Fly.io / Railway / Render free | Long-running processes | Free tiers shrink; card often required | Often no | Avoid mandatory |
| Self-host on owner PC | Full control | Not always-on; power/network; not “cloud dashboard” | Yes | Optional secondary |
| Paid APM (Datadog etc.) | Rich charts | Cost; forbidden as mandatory | No | Out |

**Decision:** Cloudflare Pages (UI) + Workers (API) + D1 (state) + optional DO (live) + Cron (sweeps).

## 2. Database

| Option | Pros | Cons | Verdict |
|---|---|---|---|
| **Cloudflare D1** | Free 5M reads/100k writes/day; SQL; integrated | Row-write budget; 500 MB/db free | **Primary** |
| SQLite on DO | Per-object SQL; realtime friendly | Separate quota; complexity | Optional live layer |
| Workers KV | Fast reads | **1k writes/day** — bad for heartbeats | Flags only |
| Turso / Supabase free | SQL + free tiers | External dependency; quotas vary | Alternative if D1 insufficient |
| Postgres on free VM | Flexible | Ops burden; often not free forever | Not Phase 0 |

## 3. Realtime dashboard updates

| Option | Pros | Cons | Verdict |
|---|---|---|---|
| **SSE from Worker** | Simple; HTTP; browser-native | Reconnect logic; Worker limits | **Preferred first** |
| WebSocket + DO | Bidirectional; fanout | DO request burn; complexity | If scale needs |
| Client polling 15–30s | Trivial | More requests; slower | Fallback |
| Socket.IO self-host | Feature-rich | Long-running server; cost/ops | No |

## 4. Worker agent transport

| Option | Pros | Cons | Verdict |
|---|---|---|---|
| **Outbound HTTPS POST heartbeat** | NAT-friendly; no inbound port | Needs reachable endpoint | **Primary** |
| Outbound poll for commands | Works if POST filtered | Higher latency; more requests | Fallback |
| Inbound server on notebook | Direct | Requires public port; provider policy risk | **Not required** |
| Cloudflare Tunnel from notebook | No open inbound on LAN | Extra moving parts; provider egress policy | Evaluate later only |

## 5. Timeouts / scheduling

| Need | Choice |
|---|---|
| Heartbeat expiry sweep | Workers Cron (batch) |
| Probe scheduling | Cron + Monitoring Service |
| Client countdown | Local clock vs `remaining_calculated_at` + server time skew guard |

## 6. Auth

| Option | Verdict |
|---|---|
| Owner session (Cloudflare Access or app login) | Dashboard owner-only |
| Worker tokens (signed JWT, short TTL, scoped) | Worker → CCC |
| mTLS | Optional later if supported cheaply |
| API keys in frontend JS | **Forbidden** |

## 7. Frontend

| Option | Verdict |
|---|---|
| Next.js on Pages/Workers | Possible; heavier |
| Lightweight SPA (Vite React/Svelte) on Pages | **Recommended** — simple dashboard tables |
| SSR-heavy framework | Unnecessary for Phase 0 |

## 8. Observability

| Need | Choice |
|---|---|
| App logs | Workers Logs + redacted D1 event rows |
| Metrics | Aggregate counters in D1; avoid high-cardinality paid APM |
| Alerts | Notification Service → dashboard |

## 9. Explicit non-choices (Phase 0)

- Mandatory paid APM  
- Billing-enabled Cloudflare paid plan  
- Scraping Colab/Kaggle private UIs for remaining time  
- Combining provider GPUs  
- Inbound ports on notebooks as requirement  

## 10. Summary recommendation

| Layer | Choice |
|---|---|
| UI | Cloudflare Pages + lightweight SPA |
| API | Cloudflare Workers |
| DB | D1 (KV only for flags) |
| Live | SSE first; DO if needed |
| Agent | Outbound HTTPS heartbeat |
| Schedule | Cron Triggers (≤5) |
| Provider adapters | Isolated modules (kaggle / colab / generic_linux) |
| Launcher | Remains independent module |
