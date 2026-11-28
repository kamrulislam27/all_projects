# CloudFusion Development Rules

## Core Instructions for Every Session

Before implementing any changes, ALWAYS read these memory files:

1. `project-memory/RESUME_CONTEXT.md` - Current session state
2. `project-memory/CURRENT_STATUS.md` - Working features, blockers
3. `project-memory/NEXT_TASKS.md` - Immediate next actions
4. `project-memory/PROJECT_OVERVIEW.md` - Project fundamentals
5. `project-memory/TECHNICAL_DECISIONS.md` - Architecture decisions

## Development Principles

- **Inspect first**: Read actual source code before making changes
- **Verify with evidence**: Never assume implementation status; check Git and file timestamps
- **Preserve progress**: Keep memory files synchronized with actual work
- **No destructive actions**: Do not modify existing working code without justification
- **Security-first**: Never commit secrets, API keys, or credentials

## Tech Stack (Confirmed)

- Rust: Backend (Axum + Tokio + SQLx, SQLite)
- TypeScript + React: Frontend (Tailwind CSS, TanStack Query, React Router, Recharts)
- Tauri 2: Desktop application (Windows primary target)
- Rclone: Cloud storage provider connectivity
- WinFsp: Windows virtual filesystem (desktop only)
- SQLite: Primary database (SQLx migrations via `backend/migrations/`)

## Architecture Rules

1. **Two-folder layout**: All UI in `frontend/`, all API/engine in `backend/`
2. **Frontend talks to backend only via REST API**
3. **Rclone integration**: Decide subprocess vs daemon approach; document in TECHNICAL_DECISIONS.md
4. **Secrets management**: OAuth tokens, Rclone config, DB credentials → environment variables or OS keystore (never in docs/Git)
5. **Async job engine**: Transfers, sync, backups need queue, progress, cancellation, retry, resume
6. **Cross-platform honesty**: Clearly mark web-only, desktop-only, Windows-only features

## Memory Maintenance

After any meaningful work, update:
- `project-memory/CURRENT_STATUS.md`
- `project-memory/COMPLETED_TASKS.md`
- `project-memory/NEXT_TASKS.md`
- `project-memory/DEVELOPMENT_LOG.md`
- `project-memory/RESUME_CONTEXT.md`
- `project-memory/TECHNICAL_DECISIONS.md` (if decisions made)
- `project-memory/KNOWN_ISSUES.md` (if issues appear or resolve)

## Commands Available

- `/checkpoint` - Save complete project progress
- `/resume` - Recover previous session state
- `/status` - Report current project state
- `/plan` - Plan next development task
- `/handoff` - Prepare for new AI session
