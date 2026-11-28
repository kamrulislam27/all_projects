# RESUME_CONTEXT.md — concise handoff for a fresh session
_Project: Monthly Grocery & Shared Expense Tracker. Read AGENTS.md first._

## What it does
Web app for 3 household members sharing monthly grocery expenses. Groceries (date/item/pcs/amount/purchased-from — never "Paid By") + separate per-person contribution payments → dashboard (total, fair share, paid, remaining), per-person balances with status, minimal settlement transfers (pending/completed/undo — never counted as expense/contribution), shop analytics, monthly history, CSV export. One household (`household-main`), members `member-1..3` (stable IDs; renaming preserves history).

## Architecture
React 19/Vite/Tailwind 4 (`app/`) → Cloudflare Worker + Hono REST API (`worker/src/index.ts`, `/api/*`) → Cloudflare D1 (`worker/migrations/0001_init.sql`+`0002_seed.sql`). Money = integer cents. Month `YYYY-MM` derived server-side from dates. Auth roles: client cookie (`/api/auth/login`, one of two household passwords) = GET only; admin cookie (`/api/auth/admin/login`, ADMIN_USERNAME+ADMIN_PASSWORD) or bearer token or CF Access = full CRUD; cookie payload `{exp,role}` HMAC-signed with SESSION_SECRET. Envelope `{ok,data}`/`{ok,error}`. One Worker serves API + `app/dist`.

## State (verified 2026-11-19 session 10 checkpoint — UNDEPLOYED)
- **No Cloudflare resources**: Worker `grocery-tracker` and D1 `grocery-tracker-db` deleted at user request (site → error 1042; `d1 list` empty). Secrets gone with Worker; values must be re-supplied by user on any future redeploy.
- Local code re-verified at checkpoint: worker typecheck ✅ + 39/39 ✅; app 14/14 ✅ + warning-free build ✅ (code-split: main 224.5 kB, charts lazy).
- Redeploy needs: new D1 db + new `database_id` in `worker/wrangler.jsonc`, secrets from user, migrations, `npm run deploy`.

## Key rules
D1 only DB; integer cents; settlements never inflate totals; pending settlements invalidated on expense/payment change (completed preserved); `transfers`/`balanced` use effective balances (completed transfers clear balances: payer +amt, receiver −amt); Σ balances = Σ payments − Σ expenses; fair-share remainder → first members in stable order; D1 `bind(...params)` variadic; never invent database_id/secrets; never write secret values into repo/memory; preserve UI.

## Immediate next operation
None — project intentionally undeployed (user request, session 9); local dev available. Await user direction before any redeploy.

## Key files
`worker/src/index.ts`, `worker/src/auth.ts`, `worker/src/financial.ts`, `worker/src/db.ts`, `worker/src/validation.ts`, `worker/src/index.test.ts`, `worker/src/test/sqlite-d1.ts`, `worker/wrangler.jsonc` (real database_id), `worker/.dev.vars` (local placeholders only), `app/src/lib/api.ts`, `app/src/pages/*`.

## Commands
- worker: `npm run typecheck`, `npm run test`, `npm run dev`, `npm run db:migrate:local`
- app: `npm run test`, `npm run build`, `npm run dev` (proxies /api→:8787)
