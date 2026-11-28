# DEVELOPMENT_STATUS.md — MK Agent

Legend: **[done]** implemented+tested · **[partial]** implemented, tests incomplete · **[planned]** not started

## Phase status

| Phase | Scope | Status |
|---|---|---|
| 0 | Foundation & documentation | **[done]** 2026-11-15 — 13/13 tests pass, verify_storage PASSED (see TESTING.md) |
| 1 | Telegram + OmniRoute + basic conversation | [planned] |
| 2 | File intelligence + Telegram file transfer | [planned] |
| 3 | Windows system intelligence + application control | [planned] |
| 4 | AI tool orchestration + persistent memory | [planned] |
| 5 | Docker, terminal, browser, desktop control | [planned] |
| 6 | Background reliability, security hardening, final integration | [planned] |

## Feature matrix (refined per phase)

| Feature | Status |
|---|---|
| F:-only storage layout + verify script | [done] Phase 0 |
| Project docs + session commands | [done] Phase 0 |
| Telegram auth / allowlist / groups rejected | [planned] Phase 1 |
| OmniRoute chat (configurable model, timeout, retry) | [planned] Phase 1 |
| Long-polling bot, progress + error messages | [planned] Phase 1 |
| File search/read/copy/move/send/receive | [planned] Phase 2 |
| System + app intelligence | [planned] Phase 3 |
| Tool registry, orchestration, bounded loops | [planned] Phase 4 |
| SQLite memory (users, convos, messages, tasks, audit) | [planned] Phase 4 |
| Permission engine (L1/L2/L3 + approvals) | [planned] Phase 4 (skeleton in Phase 0 config) |
| PowerShell / Docker tools | [planned] Phase 5 |
| Browser / desktop tools | [planned] Phase 5 (later) |
| Task Scheduler background start | [planned] Phase 6 |

## Blockers

- Telegram credentials (Phase 1 live testing only; mocks unblock development).

## Next step

Plan Phase 1 (Telegram long-poll + auth allowlist + OmniRoute basic conversation) per spec §14; blocked on live Telegram credentials only for live testing (mocks unblock development).
