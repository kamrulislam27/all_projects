-- CloudFusion Initial Database Schema
-- Version: 1.0.0
-- Description: Core tables for multi-tenant workspace architecture with encrypted credential storage
-- Notes: WAL mode and foreign keys enabled via connection pool initialization

-- ============================================================================
-- AUTHENTICATION & TENANCY TABLES
-- ============================================================================

-- Users table: Account records with password hashes
CREATE TABLE IF NOT EXISTS users (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    email TEXT UNIQUE NOT NULL,
    password_hash TEXT NOT NULL,
    first_name TEXT,
    last_name TEXT,
    is_active BOOLEAN DEFAULT 1,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    last_login_at DATETIME
);

-- Workspaces table: Personal + organizational workspaces
CREATE TABLE IF NOT EXISTS workspaces (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL,
    description TEXT,
    workspace_type TEXT CHECK(workspace_type IN ('personal', 'organization')) DEFAULT 'personal',
    owner_id INTEGER NOT NULL REFERENCES users(id),
    is_active BOOLEAN DEFAULT 1,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    UNIQUE(name, owner_id)
);

-- Workspace Members: User-to-workspace membership with roles
CREATE TABLE IF NOT EXISTS workspace_members (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    workspace_id INTEGER NOT NULL REFERENCES workspaces(id),
    user_id INTEGER NOT NULL REFERENCES users(id),
    role TEXT CHECK(role IN ('owner', 'admin', 'editor', 'viewer')) DEFAULT 'viewer',
    joined_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    left_at DATETIME,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    UNIQUE(workspace_id, user_id)
);

-- ============================================================================
-- CLOUD STORAGE TABLES
-- ============================================================================

-- Cloud Accounts: Encrypted provider credentials (nonce + ciphertext)
CREATE TABLE IF NOT EXISTS cloud_accounts (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    workspace_id INTEGER NOT NULL REFERENCES workspaces(id),
    provider_type TEXT CHECK(provider_type IN ('google_drive', 'onedrive', 'dropbox', 'webdav')) NOT NULL,
    account_name TEXT NOT NULL,
    credentials_nonce BLOB NOT NULL,
    credentials_ciphertext BLOB NOT NULL,
    provider_config TEXT,
    quota_total_bytes INTEGER,
    quota_used_bytes INTEGER,
    is_connected BOOLEAN DEFAULT 1,
    last_sync_at DATETIME,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    UNIQUE(workspace_id, provider_type, account_name)
);

-- OAuth Credentials: OAuth state tokens
CREATE TABLE IF NOT EXISTS oauth_credentials (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    cloud_account_id INTEGER REFERENCES cloud_accounts(id),
    state_token TEXT NOT NULL,
    exchange_code TEXT UNIQUE,
    expires_at DATETIME,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    is_valid BOOLEAN DEFAULT 1
);

-- ============================================================================
-- JOBS & AUTOMATION TABLES
-- ============================================================================

-- Jobs: Persistent job queue with priority scheduling
CREATE TABLE IF NOT EXISTS jobs (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    job_type TEXT CHECK(job_type IN ('transfer', 'sync', 'backup', 'scan')) NOT NULL,
    status TEXT CHECK(status IN ('pending', 'running', 'completed', 'failed', 'cancelled')) DEFAULT 'pending',
    priority INTEGER CHECK(priority BETWEEN 1 AND 3) DEFAULT 2,
    progress INTEGER DEFAULT 0,
    error_message TEXT,
    retry_count INTEGER DEFAULT 0,
    max_retries INTEGER DEFAULT 3,
    started_at DATETIME,
    completed_at DATETIME,
    scheduled_for DATETIME,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
);

-- Job Events: Audit trail for job execution
CREATE TABLE IF NOT EXISTS job_events (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    job_id INTEGER NOT NULL REFERENCES jobs(id),
    event_type TEXT CHECK(event_type IN ('created', 'started', 'progress_update', 'completed', 'failed', 'cancelled')) NOT NULL,
    message TEXT,
    timestamp DATETIME DEFAULT CURRENT_TIMESTAMP,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP
);

-- Schedules: Cron-based automation schedules
CREATE TABLE IF NOT EXISTS schedules (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL,
    cron_expression TEXT NOT NULL,
    job_type TEXT CHECK(job_type IN ('transfer', 'sync', 'backup')) NOT NULL,
    source_workspace_id INTEGER REFERENCES workspaces(id),
    destination_workspace_id INTEGER REFERENCES workspaces(id),
    is_active BOOLEAN DEFAULT 1,
    last_triggered_at DATETIME,
    next_trigger_at DATETIME,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    UNIQUE(name)
);

-- ============================================================================
-- DESKTOP & VIRTUAL DRIVE TABLES
-- ============================================================================

-- Desktop Devices: Registered device records
CREATE TABLE IF NOT EXISTS desktop_devices (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    workspace_id INTEGER REFERENCES workspaces(id),
    device_name TEXT NOT NULL,
    device_type TEXT CHECK(device_type IN ('windows', 'macos', 'linux', 'unknown')) DEFAULT 'unknown',
    os_version TEXT,
    client_version TEXT,
    is_active BOOLEAN DEFAULT 1,
    last_seen_at DATETIME,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    UNIQUE(workspace_id, device_name)
);

-- Execution Agents: Device capabilities metadata
CREATE TABLE IF NOT EXISTS execution_agents (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    device_id INTEGER REFERENCES desktop_devices(id),
    capabilities TEXT,
    storage_available_bytes INTEGER,
    is_online BOOLEAN DEFAULT 1,
    last_heartbeat_at DATETIME,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
);

-- Mount Configs: WinFsp virtual drive configuration
CREATE TABLE IF NOT EXISTS mount_configs (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    device_id INTEGER REFERENCES desktop_devices(id),
    drive_letter TEXT CHECK(length(drive_letter) = 1),
    cache_size_mb INTEGER DEFAULT 512,
    eviction_policy TEXT CHECK(eviction_policy IN ('lru', 'lfu', 'time_based')) DEFAULT 'lru',
    is_active BOOLEAN DEFAULT 1,
    mounted_at DATETIME,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    UNIQUE(device_id, drive_letter)
);

-- ============================================================================
-- OPERATIONS TABLES
-- ============================================================================

-- Transfer Jobs: File transfer job tracking with details
CREATE TABLE IF NOT EXISTS transfer_jobs (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    source_account_id INTEGER REFERENCES cloud_accounts(id),
    destination_account_id INTEGER REFERENCES cloud_accounts(id),
    operation_type TEXT CHECK(operation_type IN ('copy', 'move')) DEFAULT 'copy',
    execution_location TEXT CHECK(execution_location IN ('cloud', 'local', 'hybrid')) DEFAULT 'cloud',
    file_count INTEGER DEFAULT 0,
    bytes_transferred BIGINT DEFAULT 0,
    speed_mbps REAL,
    started_at DATETIME,
    completed_at DATETIME,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
);

-- Sync Jobs: Synchronization job tracking with conflict resolution
CREATE TABLE IF NOT EXISTS sync_jobs (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    source_account_id INTEGER REFERENCES cloud_accounts(id),
    destination_account_id INTEGER REFERENCES cloud_accounts(id),
    sync_mode TEXT CHECK(sync_mode IN ('one_way', 'two_way')) DEFAULT 'one_way',
    conflict_resolution TEXT CHECK(conflict_resolution IN ('last_write_wins', 'newest_first', 'manual')) DEFAULT 'last_write_wins',
    file_count INTEGER DEFAULT 0,
    bytes_synced BIGINT DEFAULT 0,
    conflicts_resolved INTEGER DEFAULT 0,
    last_sync_at DATETIME,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
);

-- Backup Jobs: Backup job tracking with versioning and retention policies
CREATE TABLE IF NOT EXISTS backup_jobs (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    source_account_id INTEGER REFERENCES cloud_accounts(id),
    destination_workspace_id INTEGER REFERENCES workspaces(id),
    retention_policy TEXT,
    file_count INTEGER DEFAULT 0,
    bytes_backed_up BIGINT DEFAULT 0,
    last_backup_at DATETIME,
    backup_version INTEGER DEFAULT 1,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
);

-- ============================================================================
-- USAGE & BILLING TABLES
-- ============================================================================

-- Usage Records: Usage quota tracking for billing purposes
CREATE TABLE IF NOT EXISTS usage_records (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    workspace_id INTEGER REFERENCES workspaces(id),
    record_date DATE NOT NULL,
    bytes_uploaded BIGINT DEFAULT 0,
    bytes_downloaded BIGINT DEFAULT 0,
    transfer_bytes BIGINT DEFAULT 0,
    cloud_storage_used_bytes BIGINT DEFAULT 0,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    UNIQUE(workspace_id, record_date)
);

-- Plans: Subscription plan definitions
CREATE TABLE IF NOT EXISTS plans (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT UNIQUE NOT NULL,
    price_usd DECIMAL(10, 2) NOT NULL,
    billing_cycle TEXT CHECK(billing_cycle IN ('monthly', 'yearly')) DEFAULT 'monthly',
    storage_limit_gb INTEGER,
    transfer_limit_gb BIGINT,
    features TEXT,
    is_active BOOLEAN DEFAULT 1,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
);

-- Subscriptions: User/organization subscriptions to plans
CREATE TABLE IF NOT EXISTS subscriptions (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    workspace_id INTEGER REFERENCES workspaces(id),
    plan_id INTEGER REFERENCES plans(id),
    status TEXT CHECK(status IN ('active', 'cancelled', 'expired')) DEFAULT 'active',
    current_period_start DATETIME,
    current_period_end DATETIME,
    cancelled_at DATETIME,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    UNIQUE(workspace_id)
);

-- Invoices: Billing invoices
CREATE TABLE IF NOT EXISTS invoices (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    workspace_id INTEGER REFERENCES workspaces(id),
    amount_usd DECIMAL(10, 2) NOT NULL,
    status TEXT CHECK(status IN ('draft', 'sent', 'paid', 'failed')) DEFAULT 'draft',
    due_date DATETIME,
    paid_at DATETIME,
    invoice_number TEXT UNIQUE,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
);

-- ============================================================================
-- NOTIFICATIONS & AUDIT TABLES
-- ============================================================================

-- Notifications: User notification queue
CREATE TABLE IF NOT EXISTS notifications (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    user_id INTEGER REFERENCES users(id),
    notification_type TEXT CHECK(notification_type IN ('email', 'in_app', 'desktop')) DEFAULT 'email',
    subject TEXT,
    message TEXT NOT NULL,
    is_read BOOLEAN DEFAULT 0,
    read_at DATETIME,
    action_url TEXT,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
);

-- Audit Logs: Comprehensive audit trail for compliance
CREATE TABLE IF NOT EXISTS audit_logs (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    user_id INTEGER REFERENCES users(id),
    workspace_id INTEGER REFERENCES workspaces(id),
    action TEXT NOT NULL,
    resource_type TEXT,
    resource_id INTEGER,
    ip_address TEXT,
    user_agent TEXT,
    metadata TEXT,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP
);
