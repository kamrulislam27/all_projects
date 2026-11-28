---
description: Save complete project progress — verify state against code and update all project-memory files.
---

You are checkpointing "Monthly Grocery & Shared Expense Tracker". Do NOT modify application code.

1. Inspect actual changes: list recently modified files, check `git status` if a repo exists (this project is currently NOT a git repo).
2. Read `project-memory/*` and compare against the actual source code (`app/`, `worker/`). Treat code as ground truth; correct memory only after verifying.
3. Run verification where relevant: `npm run typecheck` and `npm run test` in `worker/`; `npm run test` and `npm run build` in `app/`. Record actual results, never claim unverified passes.
4. Update: CURRENT_STATUS.md (including its RESUME HERE section), COMPLETED_TASKS.md (verified work only), NEXT_TASKS.md, DEVELOPMENT_LOG.md, RESUME_CONTEXT.md, and TECHNICAL_DECISIONS.md / KNOWN_ISSUES.md when relevant.
5. Verify the files were saved (re-read them). Never store secrets in memory files.
6. Report a concise checkpoint: what is done, exact stopping point, exact next operation.

User notes (if any): $ARGUMENTS
