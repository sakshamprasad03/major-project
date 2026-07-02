-- Migration: 007_create_audit_logs
-- Append-only audit trail. Rows are never updated or deleted.

CREATE TABLE audit_logs (
    id              UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    actor_id        UUID,               -- NULL for system-initiated actions
    actor_type      TEXT NOT NULL,      -- "user" | "api_key" | "system"
    action          TEXT NOT NULL,      -- "user.registered", "org.created", etc.
    resource_type   TEXT NOT NULL,      -- "user", "organization", "role", …
    resource_id     UUID,               -- ID of the affected resource
    organization_id UUID,               -- org context (NULL for cross-org events)
    metadata        JSONB,              -- arbitrary structured context
    ip_address      TEXT,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- No FK on actor_id/resource_id intentionally — audit logs must survive entity deletion.
-- Querying patterns:
CREATE INDEX audit_org_idx      ON audit_logs (organization_id, created_at DESC);
CREATE INDEX audit_actor_idx    ON audit_logs (actor_id, created_at DESC);
CREATE INDEX audit_action_idx   ON audit_logs (action);
CREATE INDEX audit_resource_idx ON audit_logs (resource_type, resource_id);
