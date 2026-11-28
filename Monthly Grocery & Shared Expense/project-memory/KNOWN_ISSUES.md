# KNOWN_ISSUES.md

## Open
1. **Project undeployed** (session 9): Worker + D1 deleted at user request â€” not an error, intentional. Prior open issues (browser walkthrough, Cloudflare Access, multi-device) are moot while undeployed.
2. **Stale `database_id` in `worker/wrangler.jsonc`** â€” references the deleted D1 `grocery-tracker-db` (`ff7c83fc-â€¦`). Harmless now; on redeploy a new database must be created and the id updated (local D1 state also keyed by id â†’ re-run `npm run db:migrate:local`).
3. **Secrets must be re-supplied on redeploy** â€” old secret values were deleted with the Worker and were never stored anywhere in the repo/memory.

## Resolved (verified)
4. **Bundle size / chunk warning** â€” session 8: manualChunks (vendor/charts/icons) + lazy page routes; warning-free build, main chunk 224.5 kB, charts lazy-loaded only on /analytics; deployed version `7be5756a-â€¦` verified serving chunks âœ….
5. **Production pre-roles build** â€” redeployed with role system (version `048d10a2-175a-4060-9acb-1bc7923de3a7`); secrets uploaded, `SESSION_PASSWORD` deleted; client/admin behaviors live-verified âœ… (2026-11-04).
4. **Placeholder `database_id`** â€” real D1 `grocery-tracker-db` created and filled in `worker/wrangler.jsonc` (`ff7c83fc-0a38-462b-8b82-6b359130958a`); remote migrations applied âœ… (2026-11-04).
6. **Placeholder secrets** â€” real `ACCESS_TOKEN`, `SESSION_SECRET`, `SESSION_PASSWORD` uploaded as Worker secrets via stdin (values never stored in repo/memory) âœ….
7. **`db.ts` bind bug** (2026-11-04): helpers passed param arrays to `D1.bind()` instead of spreading â†’ every query bound one array value (would fail on real D1 too). Fixed to `bind(...params)`; caught by integration tests; worker 36/36 pass after fix.
8. **Settlement suggestions ignored completed transfers** â€” dashboard could re-propose cleared transfers. Fixed: `transfers`/`balanced` computed on effective balances (payer +amount clears debt, receiver âˆ’amount clears claim); undo restores suggestion. Tests cover completeâ†’balancedâ†’undo cycle.
9. **Frontend `api.ts` legacy Apps Script contract** â€” rewired to Worker REST (actionâ†’route mapping); `app/.env.example` updated; cookie login UI added in Settings (AccessCard).
10. **No backend integration tests** â€” 36 tests added (sql.js D1 shim executing real migrations), all passing.
11. **Docs/README missing** â€” created README.md + docs/{ARCHITECTURE,DEVELOPMENT_GUIDE,API_DOCUMENTATION,DEPLOYMENT_GUIDE}.md.
12. **Memory/code drift** (previous session claimed files that didn't exist) â€” memory fully recreated and synced this session; lesson: verify file existence before claiming checkpoint completion.
