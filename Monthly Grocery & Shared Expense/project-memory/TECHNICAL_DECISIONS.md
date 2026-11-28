# TECHNICAL_DECISIONS.md

## Stack
- Frontend: React 19 + TypeScript + Vite 7 + Tailwind CSS 4 + Lucide + Recharts + react-router 7 (`app/`). Chosen per MASTER PROMPT; existing UI preserved.
- Backend: Cloudflare Worker + Hono 4 (`worker/`). Hono chosen over raw Request/Response for routing/validation ergonomics.
- Database: Cloudflare D1 (SQLite), versioned migrations in `worker/migrations/`. D1 is the ONLY primary store (hard rule). Google Sheets/Apps Script era removed; `apps-script/` and `sheets-template/` are empty legacy placeholders — do not revive them.
- Deployment: single Worker with Static Assets (`app/dist`, SPA fallback, `run_worker_first: ["/api/*"]`) + D1 binding `DB`. Rejected: separate Pages deploy + CORS (kept simpler; CORS_ORIGIN var supports split hosting if ever needed).

## Money
- All money stored/computed as integer minor units (cents) — `amount_minor INTEGER` columns, `amountCents` in API payloads. No float money math. Quantity is REAL (not money).
- Fair share: `floor(total/n)` plus 1 cent each to the first `remainder` members in stable member order (`created_at ASC, id ASC`) → shares sum exactly to total.
- Balance = paid − share; Σ balances = Σ payments − Σ expenses (invariant enforced in tests).
- Settlement transfers are a separate entity; never added to expenses or payments; marking completed/undo only changes `settlements.status`.

## Month handling
- Month = `YYYY-MM` derived SERVER-SIDE from `purchase_date`/`payment_date` (`date.slice(0,7)`); client-supplied month query params validated (`YYYY-MM`, month 1–12). Date strings validated as real calendar dates. Month ranges via `BETWEEN month-01 AND month-32` (string compare, timezone-free, consistent boundaries).

## Auth (chosen approach)
- Three authorized devices share one household; server-side layered auth with **roles**: client (read-only) vs admin (full CRUD). Principal kinds: `access`/`token`/`admin` = admin rights; `client` = GET only.
- **Client login**: `POST /api/auth/login` accepts either of two household passwords (`HOUSEHOLD_PASSWORDS`, comma-separated secret) → HMAC-signed cookie payload `{exp, role:"client"}`. Rejected alternatives: public read (user initially considered; chose password-only to keep data private), per-user accounts (overkill).
- **Admin login**: `POST /api/auth/admin/login` with `ADMIN_USERNAME`+`ADMIN_PASSWORD` (separate from household passwords) → cookie `role:"admin"`. Timing-safe compares both.
- Cookie role is HMAC-signed (`SESSION_SECRET`) → cannot be forged (test: forged admin payload with client signature → 401). Rate limit 10/min/IP per endpoint; cookie writes same-origin only. `SESSION_PASSWORD` removed.
- Household scoping: `HOUSEHOLD_ID` var (env), server resolves household row; every query filters `household_id`. Single-household deployment is intentional.
- Secrets live only in `worker/.dev.vars` (local) / Cloudflare Worker secrets (deployed). Never write credential values into repo or memory files.

## API envelope
- `{ok, data}` / `{ok, error}` JSON envelope; status codes: 400 validation, 401 auth, 403 CSRF, 404 missing, 429 rate-limit, 500 db/server. Refinement vs spec: added `GET /api/month` (single round-trip month state used by frontend), `GET /api/auth/*`, `GET /api/export`, `POST /api/import` (Sheets→D1 migration + backups), `PATCH /api/settlements/:id` for complete/undo. Documented in docs/API_DOCUMENTATION.md.

## Settlement invalidation
- Any expense/payment create/update/delete deletes that month's *pending* settlements (stale suggestions), preserves *completed* history. Completed settlements are never corrupted by recalculation.
- **Effective balances**: dashboard `transfers` and `balanced` are computed on raw balances adjusted by *completed* settlement transfers (payer `+amount` clears debt, receiver `-amount` clears claim). Pending transfers do NOT clear balances. Consequence: a month is `balanced` once contributions cover expenses and completed transfers zero all effective balances (classic ¥600 example becomes balanced only after the ¥100 transfer is marked completed). Undo returns to unbalanced + re-proposed suggestion. Mirrored in `app/src/lib/settlement.ts` `computeSettlements(balances, completed)`.

## D1 API usage
- D1 `bind()` takes variadic values: helpers must call `prepare(sql).bind(...params)`, never `.bind(paramsArray)` (bug found & fixed 2026-11-04 via integration tests; sql.js shim enforces the same semantics).

## Deployment state (decision 2026-11-19, session 9)
- User chose to **remove the site from Cloudflare entirely** (Worker + D1 + secrets + workers.dev route deleted); local code retained as the single source of truth. Any future deployment must: create a fresh D1 database, put its id into `worker/wrangler.jsonc`, re-set all secrets (values re-supplied by user), apply migrations, then `npm run deploy`.

## Testing
- Frontend: vitest unit tests for money/settlement (`app/src/lib/*.test.ts`) — 14 passing. Backend: vitest integration tests with sql.js shim mimicking D1 prepare/bind/batch semantics (worker/src/test/sqlite-d1.ts) — decision: shim avoids wrangler miniflare heaviness while exercising real SQL; 36 tests passing (verified 2026-11-04). Frontend dev proxies `/api` → 127.0.0.1:8787 (vite.config.ts).
