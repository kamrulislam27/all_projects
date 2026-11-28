# PROJECT_MEMORY.md — MK Agent

Persistent cross-session memory for development. Never store secrets here.

## What this project is

Telegram-operated personal Windows agent. Owner sends natural-language commands; agent authenticates (owner ID allowlist), routes through OmniRoute, executes permission-checked local tools, replies on Telegram, remembers context in SQLite on F:.

## Environment facts (verified 2026-11-15)

- F: has ~506 GB free; C: ~33 GB free → F:-only rule mandatory.
- Project root: `F:\All Projects\MK-Agent` (was empty at Phase 0 start).
- Python 3.13 at `C:\Users\DFIT\AppData\Local\Programs\Python\Python313\python.exe` (interpreter on C: — unavoidable Windows install; all project data on F:). Python 3.11 also present. `uv` and `git` 2.46.2 available.
- OmniRoute running (node, PID 1508) at `http://127.0.0.1:20128/v1`, npm install at `%APPDATA%\npm\node_modules\omniroute`, data at `%USERPROFILE%\.omniroute\`. Verified live: `/v1/models` → 751 models incl. `auto/*` routers; `auto/fast` chat completion returned `gemini-2.5-flash` "OK". API key exists (prefix `sk-2bae49685…`, key `agent`/`opencode` etc. in OmniRoute `api_keys` table) — key stored in opencode provider config; copy into `.env` at Phase 1 setup, never commit.
- Docker CLI installed; daemon offline at inspection time → all Docker features must degrade gracefully; tests mock Docker.
- Telegram bot token / owner ID: **not found on system** — owner must supply for Phase 1 runtime.

## Current state

**Phase 0 COMPLETE (2026-11-15), verified:** 13/13 tests pass; `verify_storage.ps1` exit 0; venv + deps on F:; caches on F: (persistent user-level `PIP_CACHE_DIR`/`UV_CACHE_DIR`); docs + session commands in place. Next: Phase 1 (Telegram + OmniRoute basic conversation). See `DEVELOPMENT_STATUS.md` for phase status and `TESTING.md` for actual test results.

## Open questions

1. Telegram bot token + owner user ID (needed for Phase 1 live run; tests mock until then).
2. Which OmniRoute models support native tool calls (probe in Phase 1; fallback = JSON tool protocol per spec §4).
3. Voice messages: deferred to a later phase per spec.
