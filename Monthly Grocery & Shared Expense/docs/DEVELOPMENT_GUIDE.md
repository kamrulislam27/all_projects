# DEVELOPMENT_GUIDE.md

## Prerequisites
Node.js ≥ 22. No Cloudflare account needed for local development (`wrangler dev --local` uses a local SQLite; the placeholder `database_id` in `worker/wrangler.jsonc` is fine locally).

## Install
```bash
cd worker && npm install
cd app && npm install
```

## Run locally (two terminals)
```bash
cd worker
npm run db:migrate:local   # apply migrations to local D1 (verified working with placeholder database_id)
npm run dev                # Worker API on http://127.0.0.1:8787 (loads .dev.vars)

cd app
npm run dev                # Vite UI on http://localhost:5173, proxies /api → 127.0.0.1:8787
```
`worker/.dev.vars` ships with local placeholder values:
- `ACCESS_TOKEN=local-dev-token-change-me` (bearer = admin rights, convenient for API testing)
- `HOUSEHOLD_PASSWORDS=local-household-1,local-household-2` (client read-only logins on the main page)
- `ADMIN_USERNAME=admin`, `ADMIN_PASSWORD=local-admin-password-change-me` (admin login at `/admin`)
Never deploy these placeholder values. Note: local D1 state is keyed by `database_id` — after changing it, re-run `npm run db:migrate:local`.

## Verify
```bash
cd worker && npm run typecheck && npm run test   # 36 integration tests (sql.js D1 shim, real migrations)
cd app && npm run test && npm run build          # 14 unit tests + production build
```
Quick API smoke:
```bash
curl http://127.0.0.1:8787/api/health
curl -H "authorization: Bearer local-dev-token-change-me" "http://127.0.0.1:8787/api/dashboard?month=2026-11"
```

## Testing approach
- Backend: `worker/src/test/sqlite-d1.ts` runs the real `worker/migrations/*.sql` inside sql.js and implements D1's `prepare/bind/all/first/run/batch` semantics; `worker/src/index.test.ts` exercises the Hono app through real `Request` objects (auth, validation, CRUD, financial invariants, settlement lifecycle/invalidation, isolation, import/export).
- Frontend: `app/src/lib/*.test.ts` unit-tests integer money math, fair-share rounding, settlement minimization.
- Test files are excluded from `tsc --noEmit` (see `worker/tsconfig.json`); vitest transpiles them.

## Conventions (hard rules)
- Money = integer cents everywhere; never floats.
- D1 is the only database; never add Sheets/Firebase/localStorage as primary store.
- Expenses never link to members ("Paid By" must never appear).
- Month derived server-side from dates.
- Secrets only in `.dev.vars` / Worker secrets.
- Preserve existing UI unless a change is requested.

## Session workflow
Read `AGENTS.md` + `project-memory/` first. After meaningful work run `/checkpoint`; new sessions start with `/resume`.
