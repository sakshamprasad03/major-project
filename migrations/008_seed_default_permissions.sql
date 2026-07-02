-- Migration: 008_seed_default_permissions
-- Insert all platform-level permissions that can be assigned to roles.

INSERT INTO permissions (name, resource, action, description) VALUES
  -- User permissions
  ('user:create',       'user',         'create', 'Create new users'),
  ('user:read',         'user',         'read',   'View user profiles'),
  ('user:update',       'user',         'update', 'Update user profiles'),
  ('user:delete',       'user',         'delete', 'Deactivate or remove users'),

  -- Organization permissions
  ('organization:read',   'organization', 'read',   'View organization details'),
  ('organization:update', 'organization', 'update', 'Update organization settings'),

  -- Membership permissions
  ('member:add',    'membership', 'add',    'Add members to organization'),
  ('member:remove', 'membership', 'remove', 'Remove members from organization'),

  -- Role permissions
  ('role:create', 'role', 'create', 'Create roles'),
  ('role:read',   'role', 'read',   'View roles'),
  ('role:update', 'role', 'update', 'Update roles and assign permissions'),
  ('role:delete', 'role', 'delete', 'Delete custom roles'),
  ('role:assign', 'role', 'assign', 'Assign roles to members'),

  -- API key permissions
  ('api_key:create', 'api_key', 'create', 'Generate API keys'),
  ('api_key:read',   'api_key', 'read',   'List API keys'),
  ('api_key:delete', 'api_key', 'delete', 'Revoke API keys'),

  -- Audit log permissions
  ('audit_log:read', 'audit_log', 'read', 'View audit logs')

ON CONFLICT (name) DO NOTHING;
