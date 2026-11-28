# DEPLOYMENT_GUIDE.md

Deployment = one Cloudflare Worker serving the API + static frontend, plus one D1 database. **Placeholders must be filled by you** — never invent database IDs or credentials.

## 1. Install & login
```bash
cd worker && npm install
npx wrangler login          # opens Cloudflare auth in browser
```

## 2. Create the D1 database
```bash
cd worker
npm run db:create           # wrangler d1 create grocery-tracker-db
```
Copy the returned `database_uuid` into `worker/wrangler.jsonc` → `d1_databases[0].database_id` (replaces `REPLACE_WITH_YOUR_D1_DATABASE_ID`).

## 3. Secrets (never in source or wrangler.jsonc)
```bash
cd worker
npx wrangler secret put ACCESS_TOKEN        # optional long random bearer token = admin rights
npx wrangler secret put SESSION_SECRET      # long random HMAC key for session cookies
npx wrangler secret put HOUSEHOLD_PASSWORDS # two read-only client passwords, comma-separated
npx wrangler secret put ADMIN_USERNAME      # administrator username (/admin login)
npx wrangler secret put ADMIN_PASSWORD      # administrator password (/admin login)
# optional:
npx wrangler secret put CF_ACCESS_ALLOWED_EMAILS   # e.g. alice@…,bob@…,carol@…
```
Generate random values yourself (e.g. `node -e "console.log(crypto.randomUUID()+crypto.randomUUID())"`). Clients sign in on the main page with either household password (read-only); the administrator signs in at `/admin` (full access).

## 4. Build the frontend
```bash
cd app
npm run build               # emits app/dist, served by the Worker's static assets
```

## 5. Apply remote migrations
```bash
cd worker
npm run db:migrate:remote   # applies worker/migrations/*.sql to the production D1
```

## 6. Deploy
```bash
cd worker
npm run deploy
```
The Worker serves the SPA at its URL and `/api/*` on the same origin.

## 7. Verify the deployed API
```bash
curl https://<your-worker-url>/api/health
curl -H "authorization: Bearer <ACCESS_TOKEN>" "https://<your-worker-url>/api/dashboard?month=2026-11"
```
Check: health `ok:true`; dashboard returns three members; unauthorized request returns 401.

## 8. Recommended: Cloudflare Access (zero-exposure household app)
In the Cloudflare dashboard, put the Worker hostname (and `app/dist` assets domain) behind an Access application with the three members' emails as allowed identities. The Worker honors `cf-access-authenticated-user`; set `CF_ACCESS_ALLOWED_EMAILS` to enforce the roster server-side too. Then no bearer token needs to ship in the frontend bundle.

Alternative without Access: ship `VITE_ACCESS_TOKEN` in each device's `app/.env` (build per device, or rely on cookie login from the Settings page).

## 9. Optional split hosting (Cloudflare Pages)
Deploy `app/dist` to Pages instead; set Worker var `CORS_ORIGIN=https://<pages-domain>` and `VITE_API_URL=https://<worker-url>` at Pages build time. Same-origin single-Worker deployment is the default and simpler.

## 10. Data migration from legacy Google Sheets (optional)
Use `POST /api/import` with `{members?, expenses:[{date,item,quantity,amountCents,purchasedFrom}], payments:[{date,memberName,amountCents}], settlements:[...]}` — member names resolve to seeded IDs (case-insensitive). Backup anytime with `GET /api/export`.

## Multi-device access
All three members access the same URL; authorization is enforced server-side (Access identity, bearer token, or cookie login). Household scoping is fixed by the `HOUSEHOLD_ID` var (`household-main`) — clients cannot choose a household.
