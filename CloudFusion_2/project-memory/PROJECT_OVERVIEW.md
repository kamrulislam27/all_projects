# CloudFusion Project Overview

**Project Name:** CloudFusion  
**Version:** 0.1.0 (Initial Setup)  
**Created:** November 26, 2026  
**Current Phase:** Foundation - Memory System Initialized  

---

## Executive Summary

CloudFusion is a cross-platform, multi-cloud storage management platform that unifies Google Drive, OneDrive, Dropbox, WebDAV, and other Rclone-supported providers into a single interface. The platform provides centralized file management, cloud-to-cloud transfers, synchronization, backups, analytics, and virtual drive access.

---

## Target Platforms

| Platform | Status | Details |
|----------|--------|---------|
| **Web Application** | Planned | React + TypeScript via Axum API |
| **Windows Desktop** | Planned | Tauri 2 + Rust with WinFsp virtual drive |

---

## Core Features

1. **Overview Dashboard**: Storage totals, connected accounts, active transfers, analytics
2. **Unified File Manager**: Browse multiple accounts, upload/download/search/organize files
3. **Cloud Accounts**: Connect and manage multiple provider accounts
4. **Transfers**: Cloud-to-cloud transfers with progress monitoring and queuing
5. **Synchronization**: Folder sync between cloud accounts with schedules
6. **Backups**: Backup jobs with retention policies and schedules
7. **Devices**: Manage devices linked to user account
8. **Virtual Drive**: Windows drive letter combining all accounts (WinFsp, on-demand access)
9. **Analytics**: Storage consumption, provider usage, transfer speeds, bandwidth history
10. **Team & Members**: Multi-user workspaces with permissions and shared storage
11. **Settings**: Preferences, cache configuration, security, notifications

---

## Signature Capabilities

- **Unified Cloud Storage**: Present multiple accounts (e.g., 200GB GDrive + 100GB OneDrive) as one storage surface
- **Cloud-to-Cloud Transfer**: Move folders between providers without local download/re-upload cycle
- **Windows Virtual Drive**: Single drive letter showing all connected accounts via File Explorer

---

## Technology Stack

### Backend
| Technology | Version | Purpose |
|------------|---------|---------|
| Rust | Latest | Core engine, APIs, system operations |
| Axum | Latest | HTTP/REST API server |
| Tokio | Latest | Async runtime |
| SQLx | 0.8+ | Database access with migrations |
| SQLite | Latest | Primary database |
| Rclone | Latest | Cloud provider connectivity |

### Frontend
| Technology | Version | Purpose |
|------------|---------|---------|
| TypeScript | Latest | Application logic |
| React | Latest | UI components |
| Tailwind CSS | Latest | Styling |
| TanStack Query | Latest | Server-state management |
| React Router | Latest | Navigation |
| Recharts | Latest | Charts and analytics |

### Desktop
| Technology | Version | Purpose |
|------------|---------|---------|
| Tauri 2 | Latest | Desktop application shell |
| WinFsp | Latest | Windows virtual filesystem (Windows-only) |

---

## High-Level Architecture

```
┌──────────────────────────────────────────────────────────────┐
│              CloudFusion Interface (React + TS)              │
├──────────────────────────────────────────────────────────────┤
│  Web App    │   Desktop App (Tauri 2)   │   Mobile Future   │
└─────────────┼───────────────────────────┼───────────────────┘
              ▼                           ▼
       ┌─────────────────────────────────────────┐
       │      Rust Backend / REST API            │
       │         (Axum + Tokio)                  │
       └────────────┬────────────────┬───────────┘
                    ▼                ▼
             ┌──────────┐     ┌─────────────┐
             │  SQLite  │     │   Rclone    │
             │ Database │     │  Engine     │
             └──────────┘     └──────┬──────┘
                                      ▼
                            ┌─────────────────┐
                            │ Cloud Providers │
                            │ (Drive, etc.)   │
                            └─────────────────┘

Desktop Only: WinFsp Virtual Drive Layer → Windows File Explorer
```

---

## Current Development State

**Phase:** Foundation - Memory System Initialized  
**Status:** Ready for backend scaffolding  
**Last Verified:** Session initialization complete  

### Feature Status Tracker

| Module | UI | Backend API | Rclone-Integrated | Tested with Real Provider | Notes |
|--------|----|-------------|-------------------|---------------------------|-------|
| Overview Dashboard | ❌ | ❌ | ❌ | ❌ | Not started |
| Unified File Manager | ❌ | ❌ | ❌ | ❌ | Not started |
| Cloud Accounts | ❌ | ❌ | ❌ | ❌ | Not started |
| Transfers | ❌ | ❌ | ❌ | ❌ | Not started |
| Synchronization | ❌ | ❌ | ❌ | ❌ | Not started |
| Backups | ❌ | ❌ | ❌ | ❌ | Not started |
| Devices | ❌ | ❌ | ❌ | ❌ | Not started |
| Virtual Drive | ❌ | ❌ | ❌ | ❌ | Windows-only, later milestone |
| Analytics | ❌ | ❌ | ❌ | ❌ | Not started |
| Team & Members | ❌ | ❌ | ❌ | ❌ | Not started |
| Settings | ❌ | ❌ | ❌ | ❌ | Not started |

---

## Important Decisions (Documented Separately)

See `TECHNICAL_DECISIONS.md` for:
- Database schema decisions (SQLite WAL mode, foreign keys)
- Rclone integration approach (subprocess vs daemon)
- Secrets management strategy (env vars / OS keystore)
- Job engine design (async queue with retry/resume)

---

## Next Steps (See NEXT_TASKS.md)

1. Scaffold Rust backend: Axum server, config, health check, SQLite + SQLx migrations
2. Confirm migration path for Rclone integration
3. Establish initial database schema via SQLx
4. Begin vertical slice implementation (e.g., Cloud Accounts → Rclone → OneDrive)

---

*This document is automatically maintained by the memory system. Update after each session.*
