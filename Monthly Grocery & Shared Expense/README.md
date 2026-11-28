# Monthly Grocery & Shared Expense Tracker

Web application for **three household members** sharing monthly grocery and household expenses. Cloudflare D1 is the single persistent source of truth; the frontend talks only to the Cloudflare Worker API.

## What it does
- **Grocery expenses**: Date, Item, Pcs, Amount, Purchased From (+ optional category/notes). Deliberately **no "Paid By"** column — contributions are a separate entity.
- **Individual payments**: who contributed how much, when, via which method.
- **Dashboard**: total monthly expenses, fair share per person, total payments, remaining to contribute (excess shown separately, never negative).
- **Financial summary**: per-person Total Paid / Should Pay / Balance / Status (To Pay, To Receive, Balanced).
- **Settlement calculator**: minimal transfers to clear balances; pending → completed → undoable; transfers never inflate expenses or contributions. Expense/payment changes invalidate *pending* suggestions and preserve completed history.
- **Analytics**: shop spending, purchase counts, top/most-frequent shop, monthly trend, category & contribution charts.
- **History**: per-month totals with per-person contributions and fair share, multi-year, CSV exports.
- **Settings**: household name, currency symbol, member display names (stable IDs — renaming never breaks records).
- **Auth**: read-only clients sign in on the main page with either household password; the administrator signs in at `/admin` (username + password) and can add/edit/delete everything. Optional bearer token / Cloudflare Access for authorized devices (admin rights).

## Money rules
All amounts are **integer minor units (cents)**. No floating-point money math. Fair share = floor(total ÷ members) with the remainder distributed deterministically (first members in stable order get +1 cent), so shares sum exactly to the month total. Σ balances = Σ payments − Σ expenses always holds.

## Stack
- `app/` — React 19 + TypeScript + Vite + Tailwind 4 + Lucide + Recharts (vitest tests)
- `worker/` — Cloudflare Worker + Hono + TypeScript (vitest integration tests via sql.js)
- Database: **Cloudflare D1 (SQLite)** with versioned migrations (`worker/migrations/`)
- Deployment: one Worker serving the API (`/api/*`) and the static frontend (`app/dist`) + D1 binding

## Architecture
React frontend → Cloudflare Worker REST API → Cloudflare D1. The browser never touches D1 directly.

## Local development
See [docs/DEVELOPMENT_GUIDE.md](docs/DEVELOPMENT_GUIDE.md). Quick start:
```bash
cd worker && npm install && npm run db:migrate:local && npm run dev   # API on :8787
cd app && npm install && npm run dev                                 # UI on :5173, proxies /api → :8787
```

## Deployment
See [docs/DEPLOYMENT_GUIDE.md](docs/DEPLOYMENT_GUIDE.md). You must create your own D1 database and fill `database_id` + secrets — never invent or copy placeholder values.

## API
See [docs/API_DOCUMENTATION.md](docs/API_DOCUMENTATION.md). Responses use the `{ok, data}` / `{ok, error}` envelope.

## Verification
- `worker/`: `npm run typecheck`, `npm run test` (36 integration tests)
- `app/`: `npm run test` (14 unit tests), `npm run build`

## Project memory
`AGENTS.md` + `project-memory/` keep development recoverable across sessions; use `/resume`, `/checkpoint`, `/status`, `/plan`, `/handoff`.
