---
description: Prepare a complete session handoff for another OpenCode session.
---

Prepare a session handoff for MK Agent:

1. Ensure docs are current: run pytest, `scripts\verify_storage.ps1`, then update `DEVELOPMENT_STATUS.md`, `TESTING.md`, `CHANGELOG.md`, `PROJECT_MEMORY.md`.
2. Write the handoff covering: project objective + hard rules (F:-only, phase order, no secrets, no touching existing infra), current phase, last verified checkpoint, exact files changed this session, test evidence, blockers/open questions, next task with acceptance criteria, and key commands (test, verify).
3. The handoff must be sufficient for a fresh session to continue with `/resume` without repeating work.
