# ARCHITECTURE.md

## System
React frontend (`app/`) → Cloudflare Worker REST API (`worker/src/index.ts`, routes under `/api/*`) → Cloudflare D1 (SQLite, `worker/migrations/`). Deployed as a single Worker: static assets (`app/dist`) served with SPA fallback; `run_worker_first: ["/api/*"]` sends API traffic to the Worker first.

## Database (D1 / SQLite)
Tables (see `worker/migrations/0001_init.sql`): `households`, `members`, `expenses`, `payments`, `settlements`, `settings`. Foreign keys, CHECK constraints (money integer ≥0/>0, quantity >0, status IN ('pending','completed')), indexes on household+date/member/month+status. `PRAGMA foreign_keys` is enforced by D1. Seed migration creates household `household-main`, members `member-1..3`, default settings.

Every query is scoped by `household_id`; the household comes from the `HOUSEHOLD_ID` Worker var resolved server-side — clients never supply a household ID.

## Money model (integer cents only)
- `amount_minor` columns store minor units; API payloads use `amountCents`.
- Fair share (`worker/src/financial.ts`): `floor(total/n)`, remainder +1 cent each to the first `remainder` members in stable order (`created_at ASC, id ASC`). Shares sum exactly to total.
- Balance = paid − share. Σ balances = Σ payments − Σ expenses.
- Dashboard `transfers`: greedy debtor↔creditor matching, minimized transaction count, computed on **effective balances** (raw balance adjusted by *completed* settlement transfers: payer +amount, receiver −amount). Pending transfers do not clear balances.
- `balanced` = contributions cover expenses AND all effective balances zero. Equal payments with a shortfall are NOT balanced.
- Settlement transfers are a separate ledger: never counted in expenses or contributions; marking completed/undo only mutates `settlements.status/date`.
- Any expense/payment create/update/delete deletes that month's *pending* settlements (stale suggestions); completed history is preserved.

## Month handling
`YYYY-MM` derived server-side from `purchase_date`/`payment_date` (`slice(0,7)`); client-supplied month/year params are format-validated; dates validated as real calendar dates. Month/ year ranges use string `BETWEEN month-01 AND month-32` — timezone-free, consistent boundaries.

## Authentication (server-side, layered, role-based)
1. **Cloudflare Access** (optional production gate): `cf-access-authenticated-user` header; optional `CF_ACCESS_ALLOWED_EMAILS` allowlist. Access identities get **admin** rights.
2. **Bearer token** `ACCESS_TOKEN` (timing-safe) — **admin** rights.
3. **Client login** `POST /api/auth/login` with a household password (`HOUSEHOLD_PASSWORDS`, comma-separated, either accepted) → HMAC-signed 7-day HttpOnly SameSite=Lax cookie with `role:"client"` → **read-only** (GET only; writes → 403).
4. **Admin login** `POST /api/auth/admin/login` with `ADMIN_USERNAME` + `ADMIN_PASSWORD` (different from household passwords) → cookie `role:"admin"` → full CRUD.
Cookie payload is HMAC-signed (`SESSION_SECRET`) so the role cannot be forged. Both login endpoints rate-limited 10/min/IP; cookie writes require same-origin (`Origin` check → 403).
Public endpoints: `/api/health`, `/api/auth/*`. Everything else requires a principal. Secrets live only in Worker secrets / `.dev.vars`.

## Frontend
`app/src/pages/*` (Dashboard, Expenses, Payments, Settlement, History, Analytics, Settings) under `AppContext` (month state, reload, toasts). `app/src/lib/api.ts` maps action names to REST routes; `money.ts`/`settlement.ts` mirror backend integer math (unit-tested). Recharts for analytics; Lucide icons; responsive light UI.

## Error handling & response envelope
All endpoints return `{ok:true,data}` or `{ok:false,error}`; 400 validation, 401 auth, 403 CSRF, 404 missing record, 429 rate limit, 500 server/db error (message sanitized, logged to worker console).
