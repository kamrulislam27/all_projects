-- CloudFusion OAuth and features schema alignment
-- Migration 0002
-- Aligns cloud_accounts with the API layer and adds OAuth/feature tables.

-- ---------------------------------------------------------------------------
-- Align cloud_accounts table with application expectations
-- ---------------------------------------------------------------------------

-- The API uses `name` instead of `account_name`.
DO $$
BEGIN
    IF EXISTS (
        SELECT 1 FROM information_schema.columns
        WHERE table_name = 'cloud_accounts' AND column_name = 'account_name'
    ) AND NOT EXISTS (
        SELECT 1 FROM information_schema.columns
        WHERE table_name = 'cloud_accounts' AND column_name = 'name'
    ) THEN
        ALTER TABLE cloud_accounts RENAME COLUMN account_name TO name;
    END IF;
END $$;

-- The API stores OAuth token JSON in a text column named `credentials`.
DO $$
BEGIN
    IF EXISTS (
        SELECT 1 FROM information_schema.columns
        WHERE table_name = 'cloud_accounts' AND column_name = 'encrypted_credentials'
    ) THEN
        ALTER TABLE cloud_accounts RENAME COLUMN encrypted_credentials TO credentials;
        ALTER TABLE cloud_accounts ALTER COLUMN credentials DROP NOT NULL;
    END IF;
END $$;

-- Add columns used by the API.
ALTER TABLE cloud_accounts ADD COLUMN IF NOT EXISTS status VARCHAR(50) NOT NULL DEFAULT 'pending';
ALTER TABLE cloud_accounts ADD COLUMN IF NOT EXISTS deleted_at TIMESTAMPTZ;
ALTER TABLE cloud_accounts ADD COLUMN IF NOT EXISTS last_synced TIMESTAMPTZ;

-- The API does not currently scope accounts by workspace; relax the constraint.
ALTER TABLE cloud_accounts ALTER COLUMN workspace_id DROP NOT NULL;

CREATE INDEX IF NOT EXISTS idx_cloud_accounts_provider_name
    ON cloud_accounts(provider, name) WHERE deleted_at IS NULL;

-- ---------------------------------------------------------------------------
-- OAuth pending connections
-- ---------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS oauth_pending (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    state VARCHAR(255) NOT NULL UNIQUE,
    provider VARCHAR(100) NOT NULL,
    account_name VARCHAR(255) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    expires_at TIMESTAMPTZ NOT NULL DEFAULT NOW() + INTERVAL '30 minutes'
);

CREATE INDEX IF NOT EXISTS idx_oauth_pending_state ON oauth_pending(state);
CREATE INDEX IF NOT EXISTS idx_oauth_pending_provider ON oauth_pending(provider);

-- ---------------------------------------------------------------------------
-- Feature flags
-- ---------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS feature_flags (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    feature_name VARCHAR(100) NOT NULL UNIQUE,
    enabled BOOLEAN NOT NULL DEFAULT false,
    description TEXT,
    updated_by UUID REFERENCES users(id) ON DELETE SET NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_feature_flags_name ON feature_flags(feature_name);
