---
description: Save the current verified development state as a checkpoint.
---

Checkpoint the MK Agent project:

1. Run `F:\All Projects\MK-Agent\.venv\Scripts\python.exe -m pytest -q` and record actual output.
2. Run `powershell -File scripts\verify_storage.ps1` and record result.
3. Update `DEVELOPMENT_STATUS.md` (phase/feature statuses), `TESTING.md` (actual pass/fail counts), `CHANGELOG.md` (new entry), and `PROJECT_MEMORY.md` (current state) to reflect only verified work.
4. Record any new decisions in `DECISIONS.md` and issues in `KNOWN_ISSUES.md`.
5. Report: verified state, changed files, tests run, remaining work.

Never mark anything complete that has no test evidence. Never write secrets into docs.
