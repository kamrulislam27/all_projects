# CloudFusion Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- **Provider Adapters (Nov 23, 2026)**: Complete Rclone-based implementations for all four providers:
  - `crates/providers/src/google_drive.rs` - Full Rclone orchestration
  - `crates/providers/src/onedrive.rs` - Full Rclone orchestration
  - `crates/providers/src/dropbox.rs` - Full Rclone orchestration
  - `crates/providers/src/webdav.rs` - Full Rclone orchestration
- **Architecture Decision Record**: ADR-001 documenting provider adapter pattern with Rclone integration
- **Environment Variable Configuration**: JWT secret now reads from `CLOUDFUSION_JWT_SECRET` env var with fallback
- **Package Dependency Fix**: Corrected `@tanstack/react-query` dependency name in apps/web/package.json

### Changed
- **ROADMAP.md**: Updated to reflect actual completion status through Phase 2
- **TASKS.md**: Comprehensive task breakdown with priorities, blockers, and metrics
- **PROJECT_MEMORY.md**: Detailed implementation status report with code metrics

### Security
- JWT secret extraction to environment variable (token.rs)
- Rclone ephemeral config pattern documented in ADR-001

---

## [0.1.0] - Initial Foundation (Previously Completed)

### Added
- **Project Structure**: Complete Rust workspace monorepo with 20 crate members
- **Database Schema v1**: 15 tables with proper indexing and multi-tenant support
- **Core Crates**:
  - `core` - Type aliases, error types, UUID wrapper
  - `database` - SQLx connection pooling, workspace-aware models
  - `auth` - JWT sessions (24hr), bcrypt password hashing (+ unit tests)
  - `security` - AES-256-GCM encrypted credential vault with lock mechanism (+ tests)
  - `job-engine` - Persistent queue with priority scheduling, retry logic (+ tests)
  - `scheduler` - Cron expression parser + schedule manager (+ tests)
  - `transfer` - Provider abstraction layer, operations coordinator
  - `providers` - Base `ProviderAdapter` trait, capability constants
  - `desktop-agent` - Device registration, heartbeat monitoring
  - `synchronization` - Sync framework with conflict resolution
  - `backup` - Backup job tracking, retention policies, versioning
  - `billing` - Subscription tiers, invoicing system, usage tracking schema
  - `notifications` - Message types, priority levels, template rendering
  - `api` - API router structure with 10 route modules

### Added (Frontend)
- **Web App Shell**: React/Vite/Tailwind CSS setup with TypeScript
- **12 Page Components**: Dashboard, Login, Register, My Files, Cloud Accounts, Transfers, Sync, Backups, Analytics, Devices, Organizations, Settings
- **Navigation Structure**: Navbar with all main routes

### Added (Desktop)
- **Tauri v2 Configuration**: Cross-platform desktop app setup (Win32/macOS/Linux)
- **Stubbed Tauri Commands**: Health check, device registration, status queries

### Infrastructure
- **Migrations Directory**: Initial schema SQL with 16 indexes
- **Docs Structure**: Directories for architecture, API, database, security, deployment
- **Testing Structure**: Integration, security, provider, e2e test directories
- **AGENTS.md**: Project-wide rules and coding standards

---

## [Previous Versions]

### Version History Summary

**Version 0.0.x - Pre-initialization**
- No releases - project bootstrapped from master prompt

---

## Future Release Notes Format

When making changes, add to "Unreleased" section first:

```markdown
### Added
- New feature description

### Changed
- Changed behavior description

### Deprecated
- Soon-to-be-removed feature

### Removed
- Removed feature description

### Fixed
- Bug fix description

### Security
- Security improvement or vulnerability fix
```

---

## Migration History

| Date | Version | Type | Notes |
|------|---------|------|-------|
| 2026-11-23 | 0.1.0 | Initial | Foundation infrastructure complete |
| 2026-11-23 | - | Provider Update | All 4 providers implemented via Rclone |

---

## Known Issues (Pre-Release)

1. **Rust Toolchain**: Compilation cannot be verified in current environment
2. **Rclone CLI**: Binary not available for runtime testing of provider adapters
3. **OAuth Credentials**: Test accounts required for live provider integration testing
4. **Kiri Runtime**: Container orchestration not yet tested
5. **API Handlers**: Route stubs return placeholder responses until implementation
