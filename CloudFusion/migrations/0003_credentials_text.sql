-- CloudFusion credential storage as text (OAuth token JSON)
-- Migration 0003
-- The API stores OAuth credentials as JSON text, not raw bytes.

ALTER TABLE cloud_accounts
    ALTER COLUMN credentials TYPE TEXT USING convert_from(credentials, 'UTF8');

ALTER TABLE cloud_accounts
    ALTER COLUMN credentials DROP NOT NULL;

ALTER TABLE cloud_accounts
    ALTER COLUMN credentials SET DEFAULT '{}';
