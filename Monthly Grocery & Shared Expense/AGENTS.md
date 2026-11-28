# AGENTS.md — Monthly Grocery & Shared Expense Tracker

Read this file and the project-memory files **before making any changes** in a new session.

## Session startup procedure (mandatory)

1. Read `project-memory/RESUME_CONTEXT.md`.
2. Read `project-memory/CURRENT_STATUS.md`.
3. Read `project-memory/NEXT_TASKS.md`.
4. Read `project-memory/PROJECT_OVERVIEW.md`.
5. Read `project-memory/PROJECT_REQUIREMENTS.md` and `project-memory/TECHNICAL_DECISIONS.md` when the task touches requirements or architecture.
6. Inspect the actual source code before implementing; treat code as ground truth. If memory and code disagree, trust the code and correct memory after verifying.
7. Check `git status` if a repository exists (currently this project is **not** a Git repo).
8. Never claim a task is completed without running verification (typecheck/tests/build).

## Project structure

- `app/` — React 19 + TypeScript + Vite + Tailwind 4 frontend (pages, `src/lib/api.ts`, money/settlement logic, vitest tests).
- `worker/` — Cloudflare Worker API (Hono) + Cloudflare D1 SQLite backend (`src/`, `migrations/`, `wrangler.jsonc`, `.dev.vars*`).
- `docs/` — ARCHITECTURE.md, DEVELOPMENT_GUIDE.md, API_DOCUMENTATION.md, DEPLOYMENT_GUIDE.md.
- `project-memory/` — persistent project state (the 9 memory files).
- `.opencode/commands/` — project-local commands: `/checkpoint`, `/resume`, `/status`, `/plan`, `/handoff`.
- `apps-script/`, `sheets-template/` — legacy placeholders, currently empty (Google Sheets era removed; D1 is the source of truth).

## Hard rules

- Cloudflare D1 is the **only** database. Never add Google Sheets, Apps Script, Firebase, or browser localStorage as a primary store.
- All money is stored and computed as **integer minor units (cents)**. No floating-point money math.
- Never expose secrets. Secrets live in `worker/.dev.vars` (local) and Cloudflare Worker secrets (deployed). Never copy secret values into memory files or docs.
- Do not modify global opencode config (`~/.config/opencode/`), the user's `opencode.json`, model/provider settings, or MCP configuration.
- Do not modify `worker/wrangler.jsonc` bindings except when implementing agreed deployment changes; placeholders (e.g. `database_id`) must be filled by the developer, never invented.
- Grocery expense records must never contain a "Paid By" column; payments are a separate entity.
- Preserve existing UI unless a change is explicitly requested.

## After completing meaningful work

Update: `CURRENT_STATUS.md`, `COMPLETED_TASKS.md`, `NEXT_TASKS.md`, `DEVELOPMENT_LOG.md`, `RESUME_CONTEXT.md`, and `TECHNICAL_DECISIONS.md` / `KNOWN_ISSUES.md` when relevant. Use `/checkpoint` before ending a session.

## Verification commands

- Worker typecheck: `npm run typecheck` (in `worker/`)
- Worker tests: `npm run test` (in `worker/`)
- Frontend tests: `npm run test` (in `app/`)
- Frontend build: `npm run build` (in `app/`)
- Local API: `npm run dev` (in `worker/`) — see docs/DEVELOPMENT_GUIDE.md
