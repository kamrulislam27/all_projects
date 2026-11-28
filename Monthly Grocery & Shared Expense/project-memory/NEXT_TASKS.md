# NEXT_TASKS.md

**Project is UNDEPLOYED** (session 9, 2026-11-19): Worker + D1 deleted at user request; local code intact and re-verified at session 10 checkpoint (worker 39/39 + typecheck, app 14/14 + warning-free build).

## Next steps (none required — project idle)
1. **Await user direction.** Options if requested later:
   - **Redeploy**: create new D1 database → fill new `database_id` in `worker/wrangler.jsonc` → `npm run db:migrate:remote` → set secrets (values from user) → `npm run deploy`. Old `database_id`/`name` in wrangler.jsonc are stale until replaced.
   - Local dev still works: `worker/` → `npm run dev` (+ `npm run db:migrate:local`), `app/` → `npm run dev`.
2. Optional polish previously pending (walkthrough, Cloudflare Access, multi-device) is moot while undeployed.

## Blocked
None.
