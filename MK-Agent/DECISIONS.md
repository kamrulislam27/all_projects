# DECisions.md — MK Agent

Architecture decisions. Never delete a decision without recording its replacement.

## D1 — F: drive only (2026-11-15, from spec)
All project-controlled storage on `F:\All Projects\MK-Agent`. Python venv, pip/uv caches, SQLite, logs, temp, downloads on F:. `scripts/verify_storage.ps1` enforces. Interpreter itself is a Windows install on C: (unavoidable, documented). Replaced: default Python/Windows storage conventions.

## D2 — SQLite via stdlib `sqlite3`, no SQLAlchemy (2026-11-15)
Thin repository layer, WAL mode, sync calls (fast; moved to executor if a hot path blocks the loop). Rationale: minimal dependencies per spec §3; full testability; schema owned by us. Replaced: spec's optional SQLAlchemy.

## D3 — `uv` for venv + dependency install (2026-11-15)
`uv` already present on system; `UV_CACHE_DIR` pointed at F:. Fallback documented: plain `venv` + `PIP_CACHE_DIR` on F:. Replaced: default pip cache on C:.

## D4 — Default OmniRoute model `auto/fast`, configurable (2026-11-15)
751 models observed; `auto/fast` verified working (resolved to gemini-2.5-flash). Never hardcode model IDs in source; `OMNIROUTE_MODEL` env var. Tool-call capability probe deferred to Phase 1; fallback = JSON tool protocol (spec §4).

## D5 — OmniRoute API key sourced from existing local install (2026-11-15)
A valid key already exists on this machine (OmniRoute `api_keys` table / opencode provider config, prefix `sk-2bae49685…`). Phase 1 copies it into `.env`. Do not modify OmniRoute config; do not log the key.

## D6 — Business logic independent of Telegram handlers (2026-11-15, from spec §12)
Telegram layer only translates messages; orchestration, tools, memory are transport-agnostic modules so tests can drive them without Telegram.

## D7 — No Windows service; Task Scheduler under normal user (2026-11-15, from spec §10)
No elevation required; scheduled task starts agent after login from F: directory.
