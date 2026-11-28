# CloudFusion Requirements Specification

**Version:** 0.1 (Initial Draft)  
**Last Updated:** November 26, 2026  
**Status:** Approved by Project Owner  

---

## Functional Requirements

### FR-1: Overview Dashboard
- Display total storage across all connected accounts
- Show per-provider usage statistics
- List active transfers and synchronization jobs
- Provide quick status indicators for connected accounts
- Render analytics charts (storage consumption, transfer history)

### FR-2: Unified File Manager
- Browse files from multiple cloud providers in a single interface
- Upload files to selected provider/account
- Download files from any connected account
- Search files across all accounts (optional pagination)
- Organize files: rename, move, delete with explicit confirmation
- Support folder operations (create, rename, delete)

### FR-3: Cloud Accounts Management
- Connect new cloud provider accounts via OAuth flows
- View list of connected providers and accounts
- Disconnect/remove accounts from the platform
- Refresh OAuth tokens automatically
- Display account status and quota information

### FR-4: Transfers (Cloud-to-Cloud)
- Initiate file transfers between cloud accounts
- Monitor transfer progress with real-time updates
- Queue management for concurrent transfers
- Support for transfer cancellation
- Transfer history and audit log
- Optionally allow user to select execution location (cloud vs local)

### FR-5: Synchronization
- Define sync jobs between folder pairs (e.g., local ↔ cloud, cloud ↔ cloud)
- Configure one-way or two-way synchronization modes
- Support scheduled synchronization with cron expressions
- Conflict resolution strategies for conflicting file changes
- Display sync job status and last sync time

### FR-6: Backups
- Create backup jobs targeting specific destinations
- Define backup schedules (cron-based)
- Configure retention policies (number of versions, age limits)
- Track backup status and history
- Support backup restoration workflows

### FR-7: Devices Management
- Register devices to a CloudFusion account
- Display device metadata (OS version, storage capacity, last seen)
- Monitor device health and connection status
- Remote device actions (e.g., invalidate session, force logout)

### FR-8: Virtual Drive (Windows Desktop Only - Later Milestone)
- Expose all connected accounts as a single Windows drive letter
- Implement on-demand file access (no full download to disk)
- Local caching with configurable size limits and eviction policies
- Offline pinning for frequently accessed files
- Transparent file operations through File Explorer

### FR-9: Analytics & Reporting
- Storage consumption trends over time
- Provider usage breakdown
- Transfer speed and bandwidth utilization metrics
- Historical reports (custom date ranges)
- Export analytics data (CSV/PDF)

### FR-10: Team & Members
- Create teams/workspaces for collaborative access
- Invite members with role-based permissions (admin, editor, viewer)
- Shared storage allocation per team member
- Team activity logs and audit trail

### FR-11: Settings
- Platform preferences (language, theme)
- Transfer behavior (max concurrent transfers, retry policy)
- Cache configuration for virtual drive
- Security settings (password policies, 2FA opt-in)
- Notification preferences (email, in-app)

---

## Non-Functional Requirements

### NFR-1: Performance
- File listing operations should complete within 3 seconds for folders with <1000 items
- Search results returned within 5 seconds for queries under 10MB of data
- Support concurrent transfers from up to 10 different accounts
- Dashboard statistics refresh on demand (not real-time)

### NFR-2: Security
- All provider credentials must be encrypted at rest (AES-256-GCM)
- JWT sessions with configurable expiration (default: 24 hours)
- OAuth token storage via secure means (OS keystore preferred)
- No secrets in Git repository or documentation files
- API authentication required for all endpoints except health check

### NFR-3: Reliability
- Transfer jobs must support resume after interruption
- Job queue persistence survives service restarts
- Graceful handling of provider API failures with retry logic
- Data integrity verification via checksums where supported

### NFR-4: Cross-Platform Honesty
- Clearly label features as web-only, desktop-only, or Windows-only
- Virtual drive feature is **Windows-only** (WinFsp dependency)
- Desktop application primary target: Windows 10+ (Tauri 2)
- Web application targets modern browsers (Chrome, Firefox, Edge, Safari)

### NFR-5: Scalability
- Single-user deployment initially; multi-tenant ready via database schema
- SQLite supports one writer at a time; write transactions kept short
- Job engine serializes writes to prevent database contention
- Horizontal scaling possible for read operations via caching layer (future)

---

## User Requirements

### UR-1: Registration and Authentication
- Email/password registration with password strength validation
- Secure login with session management
- Password recovery workflow (email-based token reset)
- Optional 2FA for enhanced security

### UR-2: Onboarding
- Guided flow to connect first cloud provider
- Clear explanation of OAuth permission scopes
- Default workspace creation after registration
- Feature tour or tooltips for key capabilities

### UR-3: Usability
- Intuitive file browsing similar to Google Drive/Dropbox UI
- Drag-and-drop upload interface
- Bulk operations (select multiple files for download/delete)
- Confirmation dialogs for destructive actions (delete, overwrite)
- Dry-run mode for sync/backup jobs before execution

### UR-4: Notifications
- Email notifications for job completion/failure
- In-app notification center for transfer updates
- Optional desktop notifications for Windows app
- Configurable notification frequency per event type

---

## Performance Expectations

| Operation | Target | Notes |
|-----------|--------|-------|
| File list (<1K items) | ≤3s | After initial load |
| Search (small query) | ≤5s | Indexed search later |
| Upload (10MB file) | Variable | Depends on bandwidth, provider |
| Cloud-to-cloud transfer | Provider-dependent | No local download if possible |
| Virtual drive mount | <5s | Initial cache population may take longer |

---

## Security Requirements

### SR-1: Credential Protection
- Cloud provider OAuth tokens encrypted using AES-256-GCM before storage
- Encryption keys derived from user password or stored in OS keystore
- HMAC verification on vault unlocks to detect tampering
- No plaintext credentials in logs, database, or config files

### SR-2: Session Management
- JWT tokens with HS256 algorithm (secret from environment variable)
- Token expiration: configurable via `CLOUDFUSION_JWT_EXPIRY` (default 24h)
- Device-level session revocation supported
- Secure cookie storage for web sessions

### SR-3: API Security
- All routes require authentication except `/api/v1/health`
- Rate limiting on sensitive endpoints (login, password change)
- CORS configuration to restrict cross-origin requests
- Input validation and sanitization on all user inputs
- Path traversal protection in file operations

### SR-4: Audit Trail
- Log all credential access events
- Track destructive actions (delete, move, overwrite)
- Record authentication failures
- Retain audit logs for minimum 90 days (configurable)

---

## Explicitly Excluded Features (Not in Scope - v1)

| Feature | Reason | Phase to Consider |
|---------|--------|-------------------|
| iOS/Android native apps | Web-first approach, mobile web sufficient | Phase 4+ |
| Real-time collaboration editing | Beyond storage management scope | Post-beta |
| AI-powered file organization | Requires ML infrastructure, not core feature | Future consideration |
| Blockchain integration | No business justification for v1 | Never (unless requested) |
| PostgreSQL database | SQLite chosen as required database | N/A |
| Redis caching layer | Not required per architecture; add only if justified | Phase 5+ |

---

## User-Approved Changes

| Decision | Owner Approval | Date | Notes |
|----------|----------------|------|-------|
| Database: SQLite (not PostgreSQL) | ✅ Approved | Nov 26, 2026 | Required by project owner |
| Two-folder layout: `frontend/` + `backend/` | ✅ Approved | Nov 26, 2026 | Per A3.1 in AGENTS.md |
| Rclone integration approach | ⏳ Pending documentation | TBD | To be documented in TECHNICAL_DECISIONS.md |
| Secrets management via env vars | ✅ Approved (default) | Nov 26, 2026 | OS keystore preferred for desktop |

---

## Out of Scope for Current Session

- **No implementation work until memory system established** (per Section A9 working style)
- **No Docker Desktop usage** - Kiri runtime required for containers when needed
- **No paid services without explicit authorization** (Stripe, AWS, etc.)
- **No destructive database migrations without approval**

---

*This document serves as the canonical requirements reference. Update only with project owner approval.*
