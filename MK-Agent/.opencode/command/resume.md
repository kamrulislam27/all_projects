---
description: Resume development from the last verified checkpoint.
---

Resume MK Agent development:

1. Read `AGENTS.md`, `DEVELOPMENT_STATUS.md`, `PROJECT_MEMORY.md`, `TESTING.md`, `KNOWN_ISSUES.md` (root of `F:\All Projects\MK-Agent`).
2. Identify the last verified checkpoint (latest verified entry in `CHANGELOG.md` / `TESTING.md`) and the next incomplete task in the current phase.
3. Verify the checkpoint still holds: run pytest and `scripts\verify_storage.ps1`.
4. Continue from the next incomplete task. Follow the phase order 0→1→2→3→4→5→6; never skip a phase.
5. Implement → test → fix → security review → update docs → checkpoint → report actual results.
