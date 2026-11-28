# PROJECT_OVERVIEW.md

## Project
**Monthly Grocery & Shared Expense Tracker** — web app for three household members sharing monthly grocery and household expenses.

## Objective
Record monthly grocery purchases (date, item, pcs, amount, purchased-from), record each person's contributions separately, compute totals/fair shares/balances, generate minimal settlement transfers, keep history, and settle balances. Cloudflare D1 is the persistent source of truth; all authorized users see the same household data.

## Target audience & platforms
Three household members; responsive web app (desktop + mobile browsers).

## Core features
- Monthly grocery expenses (no "Paid By" column — payments are a separate entity)
- Individual payments per member
- Dashboard: total expenses, fair share, total payments, remaining to contribute
- Per-member balances with readable status (To Pay / To Receive / Balanced)
- Settlement calculator (minimize transfers; pending/completed; undo; never counted as expense/contribution)
- Shop analytics (spend per shop, counts, top shop)
- Monthly history per year + CSV exports
- Settings: household name, currency symbol, member names (stable IDs)
- Auth: bearer token / Cloudflare Access / cookie session (see TECHNICAL_DECISIONS.md)

## Technology stack
- Frontend: React 19, TypeScript, Vite 7, Tailwind CSS 4, Lucide, Recharts, react-router 7 (in `app/`)
- Backend: Cloudflare Worker + Hono + TypeScript (in `worker/`)
- Database: Cloudflare D1 (SQLite), versioned migrations (`worker/migrations/`)
- Deployment: single Worker with Static Assets serving `app/dist` + D1 binding

## Architecture
React frontend → Cloudflare Worker REST API (`/api/*`) → Cloudflare D1. Frontend never touches D1 directly.

## Current development phase
Core application complete and verified locally (worker 36/36 tests, app 14/14 tests + build, D1 migrations, wrangler dev smoke). Remaining: user-side Cloudflare provisioning/deployment + optional polish. See CURRENT_STATUS.md.
