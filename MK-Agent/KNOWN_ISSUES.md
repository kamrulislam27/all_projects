# KNOWN_ISSUES.md — MK Agent

Unresolved problems and risks. Do not close an entry without a recorded resolution.

## Open

1. **Telegram credentials missing** — no `TELEGRAM_BOT_TOKEN` / `TELEGRAM_OWNER_ID` found on the system. Blocks Phase 1 *live* testing only; unit tests use mocks. Owner must supply both values.
2. **OmniRoute tool-calling unverified** — 751 models available; native tool-call support per model not yet probed (Phase 1). Fallback: JSON tool protocol (spec §4).
3. **Docker daemon offline** — Docker CLI present but engine not running at inspection time (2026-11-15). All Docker code paths must treat "daemon unavailable" as a first-class case; tests mock it (Phase 5).
4. **Python interpreter on C:** — `Python313` installed under `C:\Program Files (x86)`-style user path; unavoidable Windows install. Documented as unavoidable C: usage; no project data written there.
5. ~~**pip cache default on C:**~~ — **CLOSED 2026-11-15**: `PIP_CACHE_DIR` and `UV_CACHE_DIR` set persistently (user-level) to `F:\All Projects\MK-Agent\.cache\{pip,uv}`; `verify_storage.ps1` confirms both on F:. Start script also sets them per-process.

## Closed

- **pip/uv caches on C:** — resolved 2026-11-15 as above.
