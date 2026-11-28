# TESTING.md — MK Agent

Actual test results. Never mark a feature complete without recorded evidence here.

## How to run

```powershell
cd "F:\All Projects\MK-Agent"
.venv\Scripts\python.exe -m pytest -q
```

Rules: isolated fixtures only; never touch the owner's real files, Docker, or drives; external services (Telegram, OmniRoute) mocked in unit tests.

## Results log

### Phase 0 — 2026-11-15
- Suite: `tests/test_phase0_foundation.py` (required docs exist, `/`-commands present with frontmatter, `.env.example` keys complete, settings+permissions YAML parse and are structurally valid, all storage paths on F:, `assert_f_only` rejects other drives, data dirs exist, package imports, no secrets in root docs, tests run from F: venv, verify script exists).
- Commands run:
  - `.venv\Scripts\python.exe -m pytest -q` → **13 passed in 0.16s** (after fixing one `permissions.yaml` flow-mapping parse error and silencing the pytest-asyncio loop-scope warning).
  - `powershell -File scripts\verify_storage.ps1` → **VERIFICATION PASSED, exit 0**.
- Storage verification evidence (actual paths printed):
  - project root: `F:\All Projects\MK-Agent`
  - venv python: `F:\All Projects\MK-Agent\.venv\Scripts\python.exe`
  - base interpreter (unavoidable C: install): `C:\Users\DFIT\AppData\Local\Programs\Python\Python313`
  - pip cache: `F:\All Projects\MK-Agent\.cache\pip` (set persistently, user-level env var)
  - uv cache: `F:\All Projects\MK-Agent\.cache\uv` (1663 files already cached on F:)
  - data/db, data/logs, data/tmp, data/downloads, data/cache: all on `F:\All Projects\MK-Agent\data\...`
  - accidental C: probes (`LOCALAPPDATA\mkagent`, `APPDATA\mkagent`, `TEMP\mkagent`, `USERPROFILE\mk-agent`): none found
- Not covered this phase (later phases): Telegram auth, OmniRoute failure paths, tools, memory persistence — see phase plan.
