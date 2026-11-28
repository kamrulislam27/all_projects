# CHANGELOG.md — MK Agent

All notable changes to this project. Dates in YYYY-MM-DD.

## [Unreleased]

### Phase 0 — 2026-11-15 (COMPLETE, verified)
- Environment inspection: drives, Python 3.13, OmniRoute live probe (751 models, `auto/fast` chat → gemini-2.5-flash "OK"), Docker offline, no Telegram credentials on system.
- Created directory structure under `F:\All Projects\MK-Agent` (src/mkagent/{config,telegram,ai,tools,security,memory,services,logging_setup}, config, tests, scripts, data/*, .opencode/command).
- Created required root documentation set (AGENTS, PROJECT_MEMORY, DEVELOPMENT_STATUS, DECISIONS, CHANGELOG, KNOWN_ISSUES, TESTING).
- Created `.env.example`, `.gitignore`, `config/settings.yaml`, `config/permissions.yaml`, `pyproject.toml`.
- Created session commands `/checkpoint /resume /status /plan /handoff` (`.opencode/command/`).
- Created `scripts/verify_storage.ps1` (F:-only enforcement, exit 1 on violation) + `start/stop/restart_agent.ps1` stubs.
- Implemented `src/mkagent/config/loader.py` (settings/permissions/env loading, `assert_f_only` guard).
- Created venv on F: (`uv venv`, Python 3.13.3) and installed pinned deps (python-telegram-bot 22.8, httpx 0.28.1, pydantic 2.14.3, psutil 7.2.2, PyYAML, pytest 9.2.0, pytest-asyncio 1.5.0) — 24 packages, all into F: venv; caches redirected to F: (persistent user-level `PIP_CACHE_DIR`/`UV_CACHE_DIR`).
- Tests: **13 passed** (`tests/test_phase0_foundation.py`); `verify_storage.ps1` → **PASSED (exit 0)**. Evidence in TESTING.md.
