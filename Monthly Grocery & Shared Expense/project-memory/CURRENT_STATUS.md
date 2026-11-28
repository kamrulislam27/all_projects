# CURRENT_STATUS.md
_Last verified: 2026-11-19 (session 10 checkpoint)._

## Stage
**UNDEPLOYED — all Cloudflare resources deleted at user request (session 9).** Worker `grocery-tracker` (site + API + secrets) and D1 database `grocery-tracker-db` permanently removed; site returns error 1042/404, `wrangler d1 list` empty. Local code (`app/`, `worker/`, docs, memory) kept intact.

## Checkpoint verification (session 10, executed 2026-11-19)
- worker: `npm run typecheck` ✅, `npm run test` **39/39** ✅.
- app: `npm run test` **14/14** ✅, `npm run build` ✅ (52.92s, warning-free; chunk hashes identical to session 8 → zero source changes).
- Memory↔code match confirmed (manualChunks `vite.config.ts:15`, lazy routes `App.tsx:8–14`, `adminLoginHandler`/`isAdminPrincipal`/`/api/auth/admin/login` in worker). Only `project-memory/*` modified since session 9; no git repo; no secrets in memory.

## Session 9 (2026-11-19) — teardown (verified)
- User request: delete website, web storage (D1), and the global network serving it; keep local files. Confirmed as destructive before executing.
- `wrangler d1 delete grocery-tracker-db` ✅ → deleted; `wrangler delete grocery-tracker` ✅ → deleted (secrets removed with Worker).
- Verification: site `https://grocery-tracker.xorvik-cloudfare-ce0.workers.dev/api/health` → `error code: 1042` 404; `wrangler d1 list` empty.
- Note: `worker/wrangler.jsonc` still contains the old `database_id`/name — left unchanged; re-creating the DB with a new id requires updating it (and re-running `db:migrate:local` if local state keys to the new id).

## Session 8 (2026-11-05) — code-splitting + lazy pages (verified)
- `app/vite.config.ts` manualChunks (vendor/charts/icons) + `App.tsx` lazy page routes with Suspense fallback. Build warning-free: main 224.5 kB (gzip 70.5), vendor 50.7 kB, charts 387.7 kB loaded only on /analytics. Worker 39/39 ✅, app 14/14 ✅.
- Deployed version `7be5756a-ec56-4609-a365-9800c55411ec`; live checks: health ok, `/login` SPA, root references index+vendor chunks, bad admin creds 401.

## Checkpoint verification (session 7, executed 2026-11-05)
- worker: `npm run typecheck` ✅, `npm run test` **39/39** ✅.
- app: `npm run test` **14/14** ✅, `npm run build` ✅ (39.95s).
- Production `/api/health` → ok ✅ (deployed version `048d10a2-175a-4060-9acb-1bc7923de3a7`).
- No code changes since session 6 deploy; memory matched code (roles/gating/`/login`/`/admin` present); no git repo.

## Role deployment (verified session 6)
- Secrets uploaded: `ADMIN_USERNAME`, `ADMIN_PASSWORD`, `HOUSEHOLD_PASSWORDS` (two values, comma-separated); old `SESSION_PASSWORD` secret deleted. Values never stored in repo/memory.
- Deployed version `048d10a2-175a-4060-9acb-1bc7923de3a7`. Live checks: health ok; client login (household pw) → GET 200, POST 403 read-only, status `{kind:"client",admin:false}`; admin login → POST 201 + DELETE 200 (test record cleaned), status `{kind:"admin",admin:true}`; `/admin` serves new SPA bundle `index-y2cFRj4d.js`.

## Role system (verified session 6)
- Backend: cookie payload now `{exp, role}` HMAC-signed (forged-role cookie → 401); `/api/auth/admin/login`; middleware allows GET for everyone authenticated but POST/PUT/PATCH/DELETE only for admin kinds (`admin`/`token`/`access`); env vars `HOUSEHOLD_PASSWORDS` (comma-separated), `ADMIN_USERNAME`, `ADMIN_PASSWORD`; `SESSION_PASSWORD` removed. Worker tests **39/39** ✅ + typecheck ✅.
- Frontend: `/login` = household password (client); `/admin` = username+password; `AppContext` exposes `role`/`isAdmin` (from `/api/auth/status`); write controls hidden/disabled for clients (Expenses/Payments/Settlement/Settings); AccessCard shows role + sign-out. App tests 14/14 ✅; build ✅.
- Local runtime smoke ✅: client GET 200 / client POST 403 read-only / admin POST+DELETE 200 / status kinds correct / bad admin creds 401.
- Gotcha found: local D1 state is keyed by `database_id`; after the real UUID was filled, local DB was empty → re-ran `npm run db:migrate:local` (done).

## Deployment & live status (session 3–5)
- Worker: `https://grocery-tracker.xorvik-cloudfare-ce0.workers.dev` (API + SPA assets), D1 `grocery-tracker-db` uuid `ff7c83fc-0a38-462b-8b82-6b359130958a` filled in `worker/wrangler.jsonc`; remote migrations applied (0001 ✅, 0002 ✅).
- Secrets uploaded via `wrangler secret put`: `ACCESS_TOKEN`, `SESSION_SECRET` (random), `SESSION_PASSWORD` (user-provided). Values never stored in repo/memory files.
- Live verification: `/api/health` ok; unauthenticated `/api/expenses` → 401; cookie login → 200 Secure cookie; dashboard shows 3 members; expense create persisted in remote D1 (¥80 → shares 2667/2667/2666 cents, exact sum); delete worked; test record cleaned (DB empty).
- Session 5: dedicated **`/login` page** (password sign-in, auto-redirect when unauthenticated, redirect to Dashboard on success) — `app/src/pages/Login.tsx`; inline banner removed; Settings AccessCard keeps status/sign-out. Redeployed; `/login` serves SPA bundle `index-Btsbgn1D.js`.

## Implementation state (verified against code + tests)
- **Backend `worker/`**: full REST API + auth (bearer/CF Access/cookie session w/ rate limit + CSRF) + D1 migrations. Verified this session: `npm run typecheck` passes; `npm run test` **36/36 pass**; `npm run db:migrate:local` applies both migrations; `wrangler dev --local` smoke: `/api/health` 200, unauthenticated `/api/expenses` → 401, cookie login → session GET/DELETE work, expense create/delete persists, dashboard totals/shares correct.
- **Bug found by integration tests**: `db.ts` helpers passed params as a single array to `bind()` — spread fixed (`bind(...params)`). This would have failed on real D1 too.
- **Semantics added**: dashboard `transfers`/`balanced` now compute on **effective balances** (raw balances cleared by *completed* settlements); undo re-proposes. Covered by tests.
- **Frontend `app/`**: `api.ts` rewired to REST (action→route mapping keeps pages unchanged); bearer header when `VITE_ACCESS_TOKEN` set, else cookie session; dev proxy `/api`→:8787 in `vite.config.ts`. Enhancements: Dashboard 4 cards + fair-share + Status labels + excess chip; Expenses search/shop filter/sort + shop-name datalist suggestions; Payments person filter; Settlement undo button; History per-person columns + fair share (+CSV); Analytics shop charts/count/top/most-frequent + yearly shop comparison; Settings AccessCard (sign-in/sign-out/status). Verified: `npm run test` 14/14; `npm run build` succeeds (chunk-size warning only).
- **Docs**: `README.md`, `docs/ARCHITECTURE.md`, `docs/API_DOCUMENTATION.md`, `docs/DEVELOPMENT_GUIDE.md`, `docs/DEPLOYMENT_GUIDE.md` created.
- **Memory system**: all 9 memory files + `.opencode/commands/` (5) present and synced.

## Recently modified files (sessions 5–9, newest first)
session 9: project-memory/* (teardown sync only); session 8: app/vite.config.ts, app/src/App.tsx; sessions 5–6: docs/*, README.md, worker/.dev.vars(.example), app/src/pages/{AdminLogin,Login,AccessCard,Settings,Settlement,Payments,Expenses}.tsx, app/src/App.tsx, app/src/context/AppContext.tsx, app/src/lib/api.ts, worker/src/{auth,env,index,index.test}.ts.

## Blockers
None. Project intentionally idle (undeployed); future redeploy requires fresh D1 + new database_id + re-supplied secrets (see NEXT_TASKS.md).

## Exact stopping point
Session 10 checkpoint complete: teardown state (session 9) re-verified; full local verification green (worker 39/39 + typecheck; app 14/14 + build). Memory synced. Project idle by design.

## RESUME HERE
1. Re-verify (code only): worker `npm run typecheck && npm run test` (39), app `npm run test && npm run build`. No production URL — deployment was deleted.
2. Await user direction. If redeploy requested: follow NEXT_TASKS.md (new D1 → update database_id → secrets → migrate → deploy).
