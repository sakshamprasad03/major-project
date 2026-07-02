-- Migration: 005_create_sessions

CREATE TABLE sessions (
    id                  UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    user_id             UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    refresh_token_hash  TEXT NOT NULL,  -- SHA-256 of the refresh JWT; never store plaintext
    user_agent          TEXT,
    ip_address          TEXT,
    is_revoked          BOOLEAN NOT NULL DEFAULT FALSE,
    expires_at          TIMESTAMPTZ NOT NULL,
    created_at          TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    last_used_at        TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE UNIQUE INDEX sessions_token_hash_unique ON sessions (refresh_token_hash);
CREATE INDEX sessions_user_idx        ON sessions (user_id);
CREATE INDEX sessions_active_idx      ON sessions (user_id, is_revoked, expires_at);
