# PROJECT_REQUIREMENTS.md

Source of requirements: the user's MASTER PROMPT (Nov 2026 session). Confirmed requirements below; anything marked *suggested* was implemented as a design choice, not user-mandated.

## Functional requirements (confirmed)
- Exactly three members initially ("Person 1..3"); admin can rename; renaming must never break historical records (stable member IDs).
- Expense table fields: Date, Item, Pcs, Amount, Purchased From; optional category/notes. **Never** a Paid By column; expenses never linked to members.
- Expense CRUD with delete confirmation; search, month/shop/date filters, sort by amount/date, shop-name suggestions.
- Separate Individual Payments section: date, person, amount, optional method/notes; add/edit/delete. Payments must not appear in the grocery expense table.
- Dashboard cards: Total Monthly Expenses, Fair Share Per Person, Total Payments, Remaining Amount to Be Contributed. Auto-updates after any change.
- Financial summary table: Person, Total Paid, Should Pay, Balance, Status (readable labels, not color alone). Balance = Total Paid − Fair Share.
- Settlement calculator: minimize transfers, multiple debtors/creditors, mark completed, undo, stored separately. Settlement transfers must never inflate expenses or contributions. Changing expenses/payments must invalidate/recalculate outstanding pending suggestions.
- Fair Share = Total ÷ 3; remainder distributed deterministically in minor units; shares must sum exactly to the month total; sum of balances = Total Payments − Total Expenses. A month is balanced only when contributions cover expenses AND all balances are zero (never claim settled just because payments are equal).
- Month format `YYYY-MM`; month derived from dates server-side, never trusted from the client.
- Shop analytics from real records: spend per shop, purchase counts, chart, top shop.
- Monthly History: per-month totals, per-person paid, fair share; multi-year; CSV export; previous months preserved.
- REST API as specified (household/members/expenses/payments/dashboard/settlements/analytics/settings) with validation, auth, parameterized SQL, consistent JSON, cross-household isolation.
- Auth protects every endpoint server-side; no plaintext passwords; no public exposure of household data.
- UI: clean premium light financial dashboard; nav = Dashboard, Expenses, Payments, Settlement, History, Analytics, Settings; mobile usable.

## Non-functional requirements (confirmed)
- D1 is the ONLY database (no Sheets/Apps Script/Firebase/localStorage-as-primary).
- Money = integer minor units everywhere; no float money math.
- Frontend talks to backend only; never to D1.
- Secrets only in Worker secrets / `.dev.vars`, never in frontend or docs.
- Local dev + production deploy documented; wrangler.jsonc, .dev.vars.example, README, API docs required.

## Explicitly excluded
- Google Sheets / Apps Script persistence (legacy era removed).
- Linking individual grocery purchases to individual people.
- Inventing Cloudflare database IDs / credentials — developer must fill placeholders.

## User-approved decisions
- Master prompt authorized replacing the Apps Script data layer with D1 while preserving the existing UI.
- Universal project-memory system (this `project-memory/` + `.opencode/commands/` setup) requested Nov 2026 and approved.
- **Role model (Nov 2026, user-requested, supersedes single household password)**: main URL = client login accepting **two household passwords** (either works) → **read-only** (view everything, no add/edit/delete). `/admin` = separate **username + password** login (different from household passwords) → full CRUD. Admin credentials and both household passwords are user-provided secrets; values must never be stored in repo/memory. Admin can add/edit/delete everything.

## Suggested (not user-mandated)
- `POST /api/import` + `GET /api/export` endpoints for Sheets→D1 data migration and backups.
- Cookie-login alternative alongside Cloudflare Access / bearer token.
