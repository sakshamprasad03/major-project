-- Migration: 006_create_api_keys

CREATE TABLE api_keys (
    id              UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    organization_id UUID NOT NULL REFERENCES organizations(id) ON DELETE CASCADE,
    created_by      UUID REFERENCES users(id) ON DELETE SET NULL,
    name            TEXT NOT NULL,
    description     TEXT,
    key_prefix      TEXT NOT NULL,      -- First chars shown for identification (not secret)
    key_hash        TEXT NOT NULL,      -- SHA-256 of the raw key; never store plaintext
    scopes          TEXT[] NOT NULL DEFAULT '{}',
    is_active       BOOLEAN NOT NULL DEFAULT TRUE,
    expires_at      TIMESTAMPTZ,        -- NULL = never expires
    last_used_at    TIMESTAMPTZ,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE UNIQUE INDEX api_keys_hash_unique ON api_keys (key_hash);
CREATE INDEX api_keys_org_idx    ON api_keys (organization_id);
CREATE INDEX api_keys_active_idx ON api_keys (organization_id, is_active);
