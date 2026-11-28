# CloudFusion - Phase 1 Progress Report

**Date:** November 22, 2026  
**Status:** In Progress

## Overview

Phase 1 focuses on building the core infrastructure for CloudFusion's background job processing, scheduling, and transfer operations.

## Completed Work

### 1. Job Engine Crate (`crates/job-engine`)

**Purpose:** Foundation for background job processing and execution management.

**Components:**

- **`job.rs`**: Core job definition types
  - `JobType` enum (Transfer, Sync, Backup, Cleanup, Custom)
  - `JobMetadata` struct with priority, retry configuration
  - `Job` struct with state management methods
  - `JobRow` database representation
  - `Status` enum for job states

- **`queue.rs`**: Job queue implementation
  - Database-backed persistence using SQLx
  - Enqueue/dequeue operations
  - Priority-based scheduling (highest priority first)
  - Job lifecycle management (start, complete, fail with retry)
  - Workspace statistics queries
  - `JobBuilder` for convenient job creation

- **`executor.rs`**: Background job execution
  - `HandlerRegistry` for registering job handlers by type
  - `JobExecutor` for running jobs in background tasks
  - Concurrent job processing with worker pool
  - Error handling and retry logic
  - Progress monitoring support
  - Graceful shutdown capability

- **`status.rs`**: Status monitoring utilities
  - Job status information tracking
  - Progress update handling
  - Polling utility with exponential backoff
  - Timeout handling for job status queries

**Features:**
- Automatic retry with configurable delays
- Priority-based execution queue
- Complete audit trail (created_at, started_at, completed_at)
- Error message tracking
- Progress percentage tracking via metadata JSONB

### 2. Scheduler Crate (`crates/scheduler`)

**Purpose:** Cron-based job scheduling for automated task execution.

**Components:**

- **`cron.rs`**: Cron expression parsing
  - Full 5-field cron parser (minute, hour, day_of_month, month, day_of_week)
  - Support for wildcards (`*`), ranges (`1-5`), steps (`*/5`), lists (`1,3,5`)
  - Constants for common schedules:
    - `EVERY_MINUTE` = `* * * * *`
    - `EVERY_5_MINUTES` = `*/5 * * * *`
    - `DAILY_MIDNIGHT` = `0 0 * * *`
    - `WEEKDAYS_9AM` = `0 9 * * 1-5`
    - `MONTHLY_1ST_MIDNIGHT` = `0 0 1 * *`
  - Next occurrence calculation from any datetime

- **`schedule.rs`**: Schedule definitions
  - `Schedule` struct with cron expression mapping to job config
  - `ScheduledJob` for tracking execution instances
  - `ScheduleBuilder` for programmatic schedule creation
  - Status tracking (enabled/disabled, last_run, next_run)
  - Database row representation

- **`manager.rs`**: Schedule management
  - CRUD operations for schedules via database
  - Automatic job creation from schedule triggers
  - Schedule statistics and monitoring
  - Background scheduler task (checks every 30 seconds)
  - `ScheduleUpdate` struct for partial updates

**Features:**
- Persistent schedule storage
- Automatic next-run calculation
- Workspace/user association
- Enabled/disabled toggle
- Execution history tracking

### 3. Transfer Crate (`crates/transfer`)

**Purpose:** File transfer operations between various storage providers.

**Components:**

- **`types.rs`**: Transfer data types
  - `ProviderType` enum (Google Drive, OneDrive, Dropbox, WebDAV, S3, Azure Blob, Local, Rclone)
  - `TransferRequest` for specifying source/destination
  - `TransferLocation` with provider-specific path handling
  - `TransferOptions` for configuring transfer behavior:
    - Recursive vs single file
    - Overwrite vs skip existing
    - Checksum verification
    - Compression options
    - Speed limits and parallelization
  - `TransferStatus` enum for operation states
  - `FileItem` for directory listings

- **`error.rs`**: Error types
  - Provider-specific errors
  - Path validation errors
  - Space insufficiency detection
  - Permission errors
  - Cancellation handling

- **`operations.rs`**: Core transfer operations abstraction
  - `StorageProvider` trait for provider implementations
  - Operations: list, metadata, exists, create_dir, upload, download, delete
  - `TransferOperations` coordinator for multi-provider transfers
  - Cross-provider transfer support via temp storage
  - Disk space checking
  - Basic checksum calculation

- **`runner.rs`**: Background transfer execution
  - Transfer job queue integration with job-engine
  - Progress tracking updates
  - Concurrent transfer management
  - Status queries and cancellation

**Features:**
- Provider abstraction layer
- Cross-provider copy operations
- Checksum verification support
- Progress callbacks
- Speed limiting and parallelization

### 4. Database Schema Updates

Updated `migrations/0001_initial_schema.sql`:

**Added Tables:**
```sql
-- Jobs table for generic job queue
CREATE TABLE jobs (
    id UUID PRIMARY KEY,
    job_type VARCHAR(50),
    payload JSONB,
    status VARCHAR(50),
    workspace_id UUID REFERENCES workspaces(id),
    user_id UUID REFERENCES users(id),
    priority INTEGER DEFAULT 5,
    max_retries INTEGER DEFAULT 3,
    retry_delay_seconds BIGINT DEFAULT 60,
    timeout_seconds BIGINT DEFAULT 3600,
    metadata JSONB DEFAULT '{}',
    created_at TIMESTAMPTZ,
    started_at TIMESTAMPTZ,
    completed_at TIMESTAMPTZ,
    error_message TEXT,
    retry_count INTEGER DEFAULT 0
);

-- Schedules table for cron-based automation
CREATE TABLE schedules (
    id UUID PRIMARY KEY,
    name VARCHAR(255),
    cron_expression VARCHAR(100),
    job_type VARCHAR(50),
    payload_template JSONB,
    workspace_id UUID REFERENCES workspaces(id),
    user_id UUID REFERENCES users(id),
    enabled BOOLEAN DEFAULT true,
    created_at TIMESTAMPTZ,
    updated_at TIMESTAMPTZ,
    last_run_at TIMESTAMPTZ,
    next_run_at TIMESTAMPTZ,
    UNIQUE(name)
);

-- Indexes for performance
CREATE INDEX idx_jobs_status ON jobs(status);
CREATE INDEX idx_jobs_priority_created ON jobs(priority DESC, created_at ASC);
CREATE INDEX idx_jobs_workspace_id ON jobs(workspace_id);
CREATE INDEX idx_schedules_next_run ON schedules(next_run_at) WHERE enabled = true;
```

## Architecture Decisions Made

### 1. Job Queue Design
- **Decision**: Use PostgreSQL JSONB for flexible job payloads and metadata
- **Rationale**: Allows dynamic job types without schema changes, supports ad-hoc queries on job properties

### 2. Cron Expression Format
- **Decision**: Standard 5-field cron format (no year)
- **Rationale**: Most cloud services use this format; simplifies expression parsing

### 3. Transfer Abstraction
- **Decision**: Provider trait pattern with copy operation base implementation
- **Rationale**: Common operations can share code while providers implement unique logic

## Pending Work

### Immediate Next Steps
1. **Synchronization crate** - Bidirectional file sync engine
2. **Backup crate** - Scheduled backup automation with versioning
3. **Security crate** - AES-GCM encryption for credentials, vault pattern
4. **Provider implementations** - Google Drive, OneDrive, Dropbox adapters

### Documentation Needed
- ADRs (Architecture Decision Records)
- REST API specification (OpenAPI/Swagger)
- Security architecture document
- Kiri deployment configuration

## Testing Status

Unit tests written in:
- `job_engine::queue::tests::test_job_builder`
- `job_engine::queue::tests::test_job_transition`
- `scheduler::cron::tests::*` (various cron parsing tests)

Integration testing pending database setup.

## Dependencies Added

```toml
# New workspace dependencies for Phase 1 crates
async-trait = "0.1"
sqlx = { version = "0.8", features = ["runtime-tokio-rustls", "postgres", "macros"] }
chrono = { version = "0.4", features = ["serde"] }
uuid = { version = "1", features = ["v4", "serde"] }
```

## Next Phase Timeline

**Phase 2: Platform Services** will begin once core infrastructure is validated through integration testing. Target: Provider adapter implementations and security/vault pattern.

---

*This document is auto-updated as development progresses.*
