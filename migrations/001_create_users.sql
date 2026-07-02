-- Migration: 001_create_users
-- Users are the central identity entity.

CREATE EXTENSION IF NOT EXISTS "uuid-ossp";

CREATE TABLE users (
    id            UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    email         TEXT NOT NULL,
    username      TEXT NOT NULL,
    password_hash TEXT NOT NULL,
    first_name    TEXT,
    last_name     TEXT,
    is_active     BOOLEAN NOT NULL DEFAULT TRUE,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at    TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Enforce uniqueness at DB level
CREATE UNIQUE INDEX users_email_unique    ON users (LOWER(email));
CREATE UNIQUE INDEX users_username_unique ON users (LOWER(username));

-- Fast lookup by email for login
CREATE INDEX users_email_idx ON users (email);
