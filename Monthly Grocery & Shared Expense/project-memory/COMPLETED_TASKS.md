# COMPLETED_TASKS.md
_Chronological, verified only._

## 2026-11-04 — Project inspection
- Mapped repo: `app/` frontend complete; `apps-script/`, `sheets-template/`, `docs/` empty; no git repo; no README/AGENTS.md.
- Read all frontend sources; documented legacy Apps Script API contract (`action`+`token`, `{ok,data,error}` envelope).

## 2026-11-04 — Worker backend scaffold
- Created `worker/package.json` (hono; dev: wrangler 4, @cloudflare/workers-types ^5, vitest, sql.js ^1.15.2, @types/node, typescript), `tsconfig.json`, `vitest.config.ts`, `wrangler.jsonc` (D1 binding `DB` with placeholder `database_id`, static assets `../app/dist`, SPA fallback, `run_worker_first: ["/api/*"]`, var `HOUSEHOLD_ID=household-main`), `.dev.vars.example` + local `.dev.vars` placeholders.
- `npm install` succeeded (workers-types bumped to ^5 to satisfy wrangler 4.157 peer).

## 2026-11-04 — D1 migrations
- `worker/migrations/0001_init.sql`: households, members, expenses, payments, settlements, settings per spec (integer minor units, CHECK constraints, FKs, indexes).
- `worker/migrations/0002_seed.sql`: seed household `household-main` (currency `¥`) + members `member-1..3` ("Person 1..3") + default settings keys.

## 2026-11-04 — Worker API implementation
- `src/env.ts`, `src/errors.ts` (`{ok,data,error}` envelope), `src/financial.ts` (integer fair shares, balances, transfer minimization), `src/validation.ts` (strict body/date/month validation), `src/db.ts` (D1 helpers + row→API mapping), `src/auth.ts` (bearer token, CF Access header, HMAC-signed session cookie, login rate limit, CSRF origin check), `src/index.ts` (all REST routes + import/export + CORS + asset fallback).
- Key behaviors: month derived server-side from dates; expense/payment create/update/delete deletes that month's *pending* settlements (invalidation), completed kept; dashboard returns totals/shares/balances/transfers/remaining/balanced flag.

## 2026-11-04 — Worker typecheck verified
- `npm run typecheck` in `worker/`: **passes** (fixed Hono status/header typings, workers-types v5 `ExportedHandler`, validation status narrowing).

## 2026-11-04 — Project memory system established
- Created `AGENTS.md`, `project-memory/` (9 files), `.opencode/commands/` (5 commands), `README.md`, `docs/` (4 docs). Command format validated against opencode schema (skill customize-opencode).

## 2026-11-04 — Session 2: memory repair (verified)
- Found drift: only 4 memory files existed; commands/docs absent. Recreated `NEXT_TASKS.md`, `TECHNICAL_DECISIONS.md`, `KNOWN_ISSUES.md`, `DEVELOPMENT_LOG.md`, `RESUME_CONTEXT.md`, `.opencode/commands/{checkpoint,resume,status,plan,handoff}.md`, `README.md`, `docs/` (4 files).

## 2026-11-04 — Session 2: backend integration tests (verified)
- `worker/src/test/sqlite-d1.ts`: sql.js shim implementing D1 `prepare/bind/all/first/run/batch`, `PRAGMA foreign_keys=ON`, executes real `worker/migrations/*.sql`.
- `worker/src/index.test.ts`: 36 tests — auth (401/bearer/CF Access allowlist/login cookie/logout/CSRF 403/rate-limit 429/auth status), validation (bad dates/cents/qty/month/year/self-settlement/malformed JSON), expense+payment CRUD incl. month moves & 404s, fair-share rounding (¥1000 → 33334/33333/33333, exact sum), balances invariant, settlement create/complete/undo/delete, pending invalidation (expense+payment) with completed preserved, settlements never inflate totals, completed settlement clears suggestions → `balanced:true`, shop analytics, year history, MonthState shape, member rename preserving records, last-active-member guard, settings, household isolation (+unknown household → 500), export/import (name resolution, unknown ref 400).
- **`npm run test` in `worker/`: 36/36 PASS.** Found+fixed real bug: `db.ts` `selectAll/selectFirst/exec` passed param arrays to `bind()` instead of spreading → `bind(...params)`.
- **Design fix**: dashboard `transfers`/`balanced` now computed from effective balances (raw ± completed settlement transfers; payer clears debt, receiver clears claim). Worker `index.ts` + `app/src/lib/settlement.ts` (`computeSettlements(balances, completed)`) + Settlement page pass completed set.

## 2026-11-04 — Session 2: frontend rewired to REST + enhancements (verified)
- `app/src/lib/api.ts`: action→route mapping (month/history/config GETs; expense/payment/settlement/settings/member POST/PUT/PATCH/DELETE), bearer header when `VITE_ACCESS_TOKEN` set, envelope unwrap, timeout/network errors, added `fetchAuthStatus/login/logout`. Pages unchanged in call sites.
- `app/vite.config.ts`: dev proxy `/api` → `http://127.0.0.1:8787`. `app/.env.example` updated for Worker-era config.
- Dashboard: 4 cards (expenses/fair share/contributions/remaining-to-contribute) + excess chip + Status column (To Pay/To Receive/Balanced, text not color-only).
- Expenses: search, shop filter, date/amount sort, shop datalist suggestions, filtered totals + CSV.
- Payments: person filter. Settlement: undo button for completed. History: per-person paid + fair-share columns, remaining = max(exp−pay,0), CSV with per-person columns. Analytics: shop spend bar chart + counts table + top/most-frequent chips + yearly shop comparison. Settings: AccessCard sign-in/out + member-note text corrected (no Sheets mention).
- **`npm run test` in `app/`: 14/14 PASS. `npm run build`: SUCCESS** (~705 kB bundle, chunk-size warning only).

## 2026-11-04 — Session 2: runtime smoke test (verified)
- `npm run db:migrate:local`: both migrations applied ✅ (works with placeholder `database_id`).
- `wrangler dev --local` + curl: `/api/health` ok; unauthenticated `/api/expenses` → 401; cookie login (`SESSION_PASSWORD`) issues `grocery_session` cookie; session GET/DELETE expenses work; expense create persisted (dashboard total 8000→after delete 0); dashboard shares/balances correct.

## 2026-11-04 — Session 3: Cloudflare provisioning & deployment (verified)
- `wrangler login` (OAuth, user approved).
- D1 created: `grocery-tracker-db`, uuid `ff7c83fc-0a38-462b-8b82-6b359130958a`; filled into `worker/wrangler.jsonc` (binding stays `DB`).
- Secrets uploaded via stdin (values never logged/stored in repo): `ACCESS_TOKEN`, `SESSION_SECRET` (random GUID-based), `SESSION_PASSWORD` (user-provided household password).
- `npm run db:migrate:remote`: 0001 + 0002 applied ✅.
- `npm run deploy`: Worker + static assets deployed → `https://grocery-tracker.xorvik-cloudfare-ce0.workers.dev` (version `168c97f1-d9e0-4b04-a056-bfd3f5b6ce0a`).
- Live verification (curl): `/api/health` ok; unauthenticated `/api/expenses` → 401; SPA root serves built frontend; cookie login (Secure, HttpOnly, Max-Age 7d) → dashboard 200 with 3 members; POST expense ¥80 persisted in remote D1 — dashboard shares [2667,2667,2666] cents (exact sum 8000), remaining 8000, balanced false; DELETE removed it (production DB clean).

## 2026-11-04 — Session 4: auth UX fix (verified)
- Problem (user-reported): dashboard showed red "Unauthorized…" for signed-out browsers — login UI existed only on Settings.
- Fix: `ApiError` now carries HTTP `status`; `AppContext` tracks `needsAuth` (401); `Layout` renders `SignInBanner` (amber card: password + Sign in → login → reload) instead of the red error when unauthenticated. Files: `app/src/lib/api.ts`, `app/src/context/AppContext.tsx`, `app/src/components/SignInBanner.tsx` (new), `app/src/components/Layout.tsx`.
- Verification: app tests 14/14 ✅; `npm run build` ✅; redeployed (new bundle `index-ENU4ZB_L.js` served, `/api/health` ok).

## 2026-11-04 — Session 5: dedicated login page (verified, user-requested)
- Replaced inline SignInBanner with a standalone `/login` route (`app/src/pages/Login.tsx`: password field, Enter-key submit, inline error, redirect to Dashboard on success, auto-redirect to "/" when already authenticated).
- `Layout` redirects unauthenticated users to `/login` (`needsAuth` → `<Navigate>`); banner component deleted; Settings AccessCard unchanged for status/sign-out.
- Verification: app tests 14/14 ✅; build ✅; redeployed — `/login` serves SPA (bundle `index-Btsbgn1D.js`) via Workers SPA fallback; `/api/health` ok.

## 2026-11-04 — Session 6: admin/client role system (verified locally; deploy pending credentials)
- Requirements (user): main URL = client login with either of two household passwords → read-only; `/admin` = username+password login (separate from household passwords) → full CRUD; ask user for all credential values.
- Backend (`worker/src/auth.ts`, `env.ts`, `index.ts`): session cookie payload `{exp, role}` HMAC-signed (`createSessionCookie(env, role)`, `verifySessionCookie` → role); `adminLoginHandler` (timing-safe username+password); `isAdminPrincipal`; middleware: client principals restricted to GET/HEAD/OPTIONS (writes → 403), CSRF origin check kept for cookie writes; env: `HOUSEHOLD_PASSWORDS`, `ADMIN_USERNAME`, `ADMIN_PASSWORD` (SESSION_PASSWORD removed); route `POST /api/auth/admin/login`; `auth/status` returns `{kind, admin}`.
- Tests (`worker/src/index.test.ts`): rewrote auth suite for roles — household pw login read-only (POST/PUT → 403), second household password accepted, admin login full access (POST 201/DELETE 200), CSRF (admin cookie foreign origin → 403), forged admin cookie (client sig) → 401, rate limit, status kinds+admin flag, bearer/CF Access = admin. **39/39 pass**; typecheck ✅.
- Frontend: `api.ts` (`loginAdmin`, `AuthStatus.admin`); `AppContext` (`role`, `isAdmin` via `/api/auth/status`); `pages/Login.tsx` (client password-only), `pages/AdminLogin.tsx` (username+password, route `/admin` in `App.tsx`); gating: Expenses/Payments add+edit+delete hidden for clients, Settlement generate/complete/undo/delete hidden, Settings inputs disabled + save buttons hidden, AccessCard rewritten (role label + sign-out). App tests 14/14 ✅; build ✅.
- Docs updated: README auth line, ARCHITECTURE auth section, API_DOCUMENTATION auth table, DEPLOYMENT_GUIDE secrets list, DEVELOPMENT_GUIDE local creds + database_id local-state gotcha. `.dev.vars(.example)` updated.
- Local smoke: client GET 200 / client POST 403 / admin POST+DELETE 200 / bad admin 401 / status kinds; local D1 re-migrated after database_id change (state keyed by uuid).
- Pending: user credentials → secrets + redeploy.
- Deployed (same session, after user provided credentials): secrets `ADMIN_USERNAME`/`ADMIN_PASSWORD`/`HOUSEHOLD_PASSWORDS` uploaded via stdin (values never written to repo/memory), `SESSION_PASSWORD` secret deleted, redeployed (version `048d10a2-175a-4060-9acb-1bc7923de3a7`).
- Live verification ✅: health ok; household-password login → GET 200, POST 403 read-only, status `{kind:"client",admin:false}`; admin login → POST 201, DELETE 200 (test record cleaned), status `{kind:"admin",admin:true}`; `/admin` serves SPA bundle `index-y2cFRj4d.js`.

## 2026-11-05 — Session 8: /resume + bundle code-splitting + lazy pages (verified)
- Recovery: memory↔code matched (roles, gating, `/login`, `/admin` in source); worker typecheck ✅ + 39/39 ✅; app 14/14 ✅; fixed stale CURRENT_STATUS sections. No git repo.
- `app/vite.config.ts`: `manualChunks` — vendor (react/react-dom/react-router), charts (recharts), icons (lucide). `app/src/App.tsx`: pages lazy via `React.lazy` + `Suspense` fallback; Login/AdminLogin eager.
- Build warning-free: main `index` 224.5 kB (gzip 70.5), vendor 50.7 kB, charts 387.7 kB (loaded only on /analytics), page chunks 3.7–7.7 kB. app tests 14/14 ✅.
- Deployed version `7be5756a-ec56-4609-a365-9800c55411ec`; live: `/api/health` ok, `/login` serves SPA, root HTML references index+vendor chunks, bad admin creds → 401.

## 2026-11-19 — Session 9: Cloudflare teardown (verified)
- User request (confirmed destructive): delete the website, D1 storage, and network serving it; keep local files.
- Deleted D1 `grocery-tracker-db` (`wrangler d1 delete` → success) and Worker `grocery-tracker` (`wrangler delete` → success, secrets gone with it).
- Verified: site URL → `error code: 1042` 404; `wrangler d1 list` → empty. Local project untouched.

## 2026-11-19 — Session 10: /checkpoint (verified)
- No app-code changes since session 8 (only `project-memory/*` touched in session 9); no git repo.
- Verification: worker `npm run typecheck` ✅ + `npm run test` **39/39** ✅; app `npm run test` **14/14** ✅ + `npm run build` ✅ (52.92s, warning-free; identical chunk hashes to session 8 → confirmed no source drift).
- Memory↔code spot-check ✅: `manualChunks` (vite.config.ts:15), `lazy()` routes (App.tsx:8–14), role handlers (`auth.ts:15,172`, `index.ts:78`).
- Fixed `KNOWN_ISSUES.md` duplicate numbering (Resolved items 4/5 duplicated → renumbered 4–12). No secrets in memory.

