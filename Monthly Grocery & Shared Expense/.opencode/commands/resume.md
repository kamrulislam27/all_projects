---
description: Recover project state — read memory, verify against code, present recovery report, continue next task.
---

Resume "Monthly Grocery & Shared Expense Tracker".

1. Read `AGENTS.md`, then `project-memory/RESUME_CONTEXT.md`, `CURRENT_STATUS.md`, `NEXT_TASKS.md`, `PROJECT_OVERVIEW.md`; read requirements/technical decisions if relevant.
2. Inspect the actual codebase; verify the last "completed" task really exists in code. If memory and code disagree, trust code and fix memory after verification.
3. Check `git status` if a repo exists (currently no git repo).
4. Re-run cheap verification: `npm run typecheck` in `worker/` (and app tests/build when relevant).
5. Present a concise recovery report: phase, last verified task, blockers, exact next task. Then continue with the next task from NEXT_TASKS.md unless it is destructive or needs user input.

Do not restart the project or repeat completed work.
