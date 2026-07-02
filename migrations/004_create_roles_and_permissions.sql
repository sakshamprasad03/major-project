-- Migration: 004_create_roles_and_permissions
-- Roles belong to organizations. Permissions are global and reusable.

CREATE TABLE roles (
    id              UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    organization_id UUID NOT NULL REFERENCES organizations(id) ON DELETE CASCADE,
    name            TEXT NOT NULL,
    description     TEXT,
    is_system       BOOLEAN NOT NULL DEFAULT FALSE, -- system roles cannot be deleted
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Role names must be unique within an org
CREATE UNIQUE INDEX roles_org_name_unique ON roles (organization_id, LOWER(name));
CREATE INDEX roles_org_idx ON roles (organization_id);

-- ── Permissions ────────────────────────────────────────────────────────────────
-- Permissions are global platform-level (not per-org). They are assigned to roles.
-- Name format convention: "resource:action" e.g. "user:create"

CREATE TABLE permissions (
    id          UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    name        TEXT NOT NULL,
    description TEXT,
    resource    TEXT NOT NULL, -- e.g. "user", "organization", "role"
    action      TEXT NOT NULL, -- e.g. "create", "read", "update", "delete"
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE UNIQUE INDEX permissions_name_unique ON permissions (LOWER(name));
CREATE UNIQUE INDEX permissions_resource_action_unique ON permissions (resource, action);

-- ── Role → Permission mapping ──────────────────────────────────────────────────

CREATE TABLE role_permissions (
    id            UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    role_id       UUID NOT NULL REFERENCES roles(id) ON DELETE CASCADE,
    permission_id UUID NOT NULL REFERENCES permissions(id) ON DELETE CASCADE
);

CREATE UNIQUE INDEX role_permissions_unique ON role_permissions (role_id, permission_id);
CREATE INDEX role_permissions_role_idx       ON role_permissions (role_id);
CREATE INDEX role_permissions_permission_idx ON role_permissions (permission_id);

-- ── Member → Role assignment ───────────────────────────────────────────────────

CREATE TABLE member_roles (
    id            UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    membership_id UUID NOT NULL REFERENCES memberships(id) ON DELETE CASCADE,
    role_id       UUID NOT NULL REFERENCES roles(id) ON DELETE CASCADE,
    assigned_at   TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE UNIQUE INDEX member_roles_unique ON member_roles (membership_id, role_id);
CREATE INDEX member_roles_membership_idx ON member_roles (membership_id);
CREATE INDEX member_roles_role_idx       ON member_roles (role_id);
