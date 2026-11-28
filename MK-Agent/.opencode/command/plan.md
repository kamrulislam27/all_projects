---
description: Create a detailed implementation plan for the next task.
---

Create an implementation plan for the next MK Agent task ($ARGUMENTS):

1. Read the relevant docs (`DEVELOPMENT_STATUS.md`, `KNOWN_ISSUES.md`, `AGENTS.md` rules) and the existing code involved.
2. Specify: goal, exact files to create/modify, dependencies, security implications (permission levels, secrets handling, F:-only storage), risks, and assumptions.
3. Define verification criteria: exact test commands and expected evidence, plus `scripts\verify_storage.ps1`.
4. Keep the unit small — a logical increment that can be implemented, tested and checkpointed in one session.
5. Present the plan; do not implement until approved (unless already in execution mode).
