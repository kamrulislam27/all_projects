# CloudFusion Technical Decisions

**Version:** 0.1 (Initial Document)  
**Last Updated:** November 26, 2026  

---

## Decision Records Template

Each decision follows the ADR (Architecture Decision Record) format:

- **Status**: Proposed | Accepted | Rejected | Superseded
- **Context**: Problem statement and constraints
- **Decision**: The chosen approach
- **Consequences**: Trade-offs, risks, implications

---

## Pending Decisions (Awaiting Implementation Phase)

### TBD-001: Rclone Integration Approach
**Status:** ⏳ Awaiting Documentation Required  
**Required By:** Before Task 3 implementation  
**Owner:** Project Architect  

**Decision Point:** How should CloudFusion integrate with Rclone for cloud provider operations?

**Options Under Consideration:**
1. **Subprocess model**: Spawn `rclone` CLI per operation via `tokio::process::Command`
2. **Daemon model**: Run `rclone rcd` remote-control daemon, communicate via HTTP
3. **Library model**: Use librclone (if available for target platforms)

**Required Documentation:** Must document choice and reasons in this file before implementation begins. See Section A7.2 of AGENTS.md.

---

### TBD-002: Secrets Management Strategy
**Status:** ⏳ Awaiting Decision  
**Recommended Default:** Environment variables with OS keystore fallback for desktop  

**Decision Point:** Where should OAuth tokens, Rclone configs, and database credentials be stored?

**Constraint:** Never store secrets in Git repository or documentation files (Section A7.3).

**Options:**
1. **Environment variables**: All secrets via `dotenvy` loading `.env` file (not committed to Git)
2. **OS keystore**: Windows Credential Manager / macOS Keychain for desktop app
3. **Hybrid approach**: Dev uses env vars, production uses OS keystore

**Required:** Document final choice with security justification.

---

### TBD-003: Virtual Drive Cache Policy
**Status:** ⏳ Awaiting WinFsp Implementation Phase  
**Recommended:** On-demand fetch with LRU eviction  

**Decision Point:** How should the virtual drive cache files for on-demand access?

**Design Constraint:** No full account indexing (Section A7.7).

**Sub-decisions needed:**
- Cache size limits (per-drive or global?)
- Eviction strategy (LRU, LFU, time-based?)
- File pinning semantics (offline pinning UI)
- Cache persistence across app restarts

---

### TBD-004: Job Engine Architecture
**Status:** ⏳ Awaiting Task 6  
**Recommended:** Database-backed queue with priority scheduling  

**Decision Point:** How should the async job engine serialize writes and handle failures?

**Constraint:** SQLite allows one writer at a time (Section A7.4).

**Sub-decisions:**
- Job status polling vs. push notifications
- Retry policy configuration (exponential backoff factors)
- Cancellation propagation across distributed jobs
- Progress reporting granularity (every byte vs. event-based)

---

### TBD-005: Frontend Framework Choice
**Status:** ⏳ Awaiting Task 5  
**Confirmed via Requirements:** React + TypeScript with Tailwind CSS  

**Decision Point:** Which state management and HTTP client libraries?

**Constraints from Section A3:** TanStack Query, React Router, Recharts confirmed.

**Sub-decisions:**
- Axios vs. native fetch for HTTP client
- React Query configuration (stale time, retry count)
- Component library approach (custom Tailwind vs. shadcn/ui)

---

## Completed Decisions (Documented in Existing Projects)

### Decision D-001: Database Selection - SQLite
**Status:** ✅ **Accepted**  
**Date:** Pre-session Nov 26, 2026  
**Owner:** Project Owner  

**Context:** Choice of database system for application data storage.

**Alternatives Considered:**
- PostgreSQL (traditional choice for Rust applications)
- MySQL (familiar alternative)
- SQLite (lightweight, embedded)

**Decision:** **SQLite** as primary database accessed via SQLx with migrations in `backend/migrations/`.

**Justification:** Project owner explicit requirement confirmed per Section A3 and Part A of master prompt. SQLite simplifies deployment for single-user scenarios while supporting eventual horizontal scaling via read replicas if needed.

**Consequences:**
- ✅ Simplified deployment (no separate database server required initially)
- ✅ Lower infrastructure cost (embedded storage)
- ⚠️ Write serialization constraints (one writer at a time)
- ⚠️ Requires short write transactions to avoid contention
- ✅ SQLx provides compile-time query validation

**Migration Impact:** Initial schema must enable WAL mode (`PRAGMA journal_mode=WAL`) and foreign keys (`PRAGMA foreign_keys=ON`) per Section A7.4.

---

### Decision D-002: Two-Folder Layout Architecture
**Status:** ✅ **Accepted**  
**Date:** Pre-session Nov 26, 2026  
**Owner:** Project Owner  

**Context:** Top-level project directory organization.

**Decision:** Exactly two application folders: `frontend/` and `backend/`. All UI code in `frontend/`, all API/engine/database code in `backend/`.

**Consequences:**
- ✅ Clear separation of concerns
- ✅ Simplified deployment (independent build outputs)
- ✅ Tauri 2 integration path documented in Section A3.1
- ❌ May require path aliasing for shared types (future optimization)

---

### Decision D-003: Tech Stack Confirmation
**Status:** ✅ **Accepted**  
**Date:** Pre-session Nov 26, 2026  
**Owner:** Project Owner  

**Decision:** Confirmed tech stack per Section A3:
- Backend: Rust + Axum + Tokio + SQLx (SQLite)
- Frontend: TypeScript + React + Tailwind CSS + TanStack Query + React Router + Recharts
- Desktop: Tauri 2 + Rust
- Cloud Integration: Rclone
- Windows Virtual Drive: WinFsp

**Consequences:** No technology swaps permitted without documented justification and project owner approval (Section A3).

---

## Open Technical Questions

### Q-001: Provider-Specific Behavior Differences
**Status:** Under investigation  
**Related:** TBD-001  

**Question:** How do cloud providers differ in server-side copy support, making this behavior transparent to users?

**Known Differences (per existing CloudFusion project):**
| Capability | Google Drive | OneDrive | Dropbox | WebDAV |
|------------|-------------|----------|---------|--------|
| Copy (server-side) | ✅ | ✅ | ❌ | ⚠️ |
| Move | ✅ | ✅ | ✅ | ✅ |
| Checksum verification | ✅ | ✅ | ✅ | ⚠️ |

**Required:** Document provider capability matrix in `docs/` directory before Task 4 implementation.

---

### Q-002: Execution Location Selection Model
**Status:** Under investigation  
**Related:** TBD-001  

**Question:** Should users explicitly select "cloud vs local" for transfer jobs, or is this automatic based on provider capabilities?

**Options:**
1. **User-choice model**: UI checkbox for every transfer operation (explicit control)
2. **Automatic model**: Backend determines optimal route based on provider APIs
3. **Hybrid**: Automatic with user override option

**Required:** Document decision in ADR format before Task 4 implementation.

---

### Q-003: Multi-Tenant Isolation Strategy
**Status:** Under investigation  

**Question:** How strictly should workspace boundaries be enforced at the database vs application layer?

**Constraints:** Tenant isolation must be fail-safe (Section A7.2).

**Design Choices:**
- **Database-level**: SQL queries always include `WHERE workspace_id = ?` bind parameter
- **Application-level**: Middleware validates user's workspace membership before DB query execution
- **Hybrid approach** (recommended): Both layers enforce isolation, database as defense-in-depth

---

## Decision Change History

| Date | Decision ID | Old Status | New Status | Reason |
|------|-------------|------------|------------|--------|
| Nov 26, 2026 | D-001 | N/A | Accepted | Project owner explicit requirement per prompt Part A |

---

## How to Use This Document

1. **Before any technical decision**: Review existing decisions to avoid contradictions
2. **Making new decision**: Use section above as template, create entry with Status: Proposed
3. **After team approval**: Update Status to Accepted
4. **If superseded**: Add note in table below decision with link to new decision
5. **Never delete** past decisions (even rejected ones) for historical context

---

*This document is maintained by the memory system and updated as technical choices are made.*  
*See AGENTS.md Section A7 for constraints on secrets management and architecture rules.*
