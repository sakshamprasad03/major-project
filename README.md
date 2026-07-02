# IAM Platform

A production-grade **Identity & Access Management** backend built with Rust, Axum, PostgreSQL, and SQLx.

Inspired by Auth0, Clerk, and Okta — this platform answers three fundamental questions:

1. **Who is the user?** (Authentication via JWT)
2. **Which organization do they belong to?** (Multi-org memberships)
3. **What are they allowed to do?** (RBAC via Roles → Permissions)

---

## Tech Stack

| Layer | Technology |
|---|---|
| Language | Rust (edition 2021) |
| Web Framework | Axum 0.7 |
| Database | PostgreSQL 16 |
| ORM / Query | SQLx 0.7 (compile-time checked queries) |
| Auth | JWT (HS256) via `jsonwebtoken` |
| Password Hashing | Argon2id via `argon2` |
| Structured Logging | `tracing` + `tracing-subscriber` (JSON) |
| Configuration | `config` crate + environment variables |
| Containerisation | Docker + Docker Compose |

---

## Project Structure

```
iam-platform/
├── src/
│   ├── main.rs            # Binary entry point
│   ├── lib.rs             # Library root (shared with tests)
│   ├── config.rs          # Typed configuration loading
│   ├── errors.rs          # Unified AppError → HTTP response mapping
│   ├── handlers/          # Axum handler functions (thin, delegate to services)
│   │   ├── auth.rs
│   │   ├── users.rs
│   │   ├── organizations.rs
│   │   ├── memberships.rs
│   │   ├── roles.rs
│   │   ├── permissions.rs
│   │   ├── sessions.rs
│   │   └── api_keys.rs
│   ├── services/          # Business logic layer
│   │   ├── auth.rs        # JWT, password hashing, token generation
│   │   ├── authorization.rs  # Core permission engine: has_permission()
│   │   ├── audit.rs       # Fire-and-forget audit logging
│   │   └── organization.rs   # Org creation with default roles
│   ├── repositories/      # SQL queries (one file per domain entity)
│   │   ├── user.rs
│   │   ├── session.rs
│   │   ├── organization.rs
│   │   ├── membership.rs
│   │   ├── role.rs
│   │   ├── permission.rs
│   │   ├── api_key.rs
│   │   └── audit_log.rs
│   ├── models/            # Domain types: DB structs, request/response types
│   ├── middleware/        # AuthenticatedUser extractor, IP/UA helpers
│   └── routes/            # Router definitions (one file per domain)
├── migrations/            # Ordered SQL migrations (SQLx format)
│   ├── 001_create_users.sql
│   ├── 002_create_organizations.sql
│   ├── 003_create_memberships.sql
│   ├── 004_create_roles_and_permissions.sql
│   ├── 005_create_sessions.sql
│   ├── 006_create_api_keys.sql
│   ├── 007_create_audit_logs.sql
│   └── 008_seed_default_permissions.sql
├── tests/
│   ├── unit_tests.rs       # Password, JWT, token hashing tests
│   └── integration_tests.rs # Full HTTP flow tests
├── config/
│   └── default.toml        # Default config values
├── docs/
│   └── TECHNICAL_DESIGN.md
├── Dockerfile
├── docker-compose.yml
└── .env.example
```

---

## Quick Start (Docker Compose)

```bash
# 1. Clone the repository
git clone <your-repo-url>
cd iam-platform

# 2. Copy and review environment config
cp .env.example .env
# Edit .env — at minimum set a strong JWT_SECRET

# 3. Start everything (Postgres + app)
docker compose up --build

# The API is now live at http://localhost:8080
```

---

## Local Development (without Docker)

### Prerequisites

- Rust 1.78+ (`rustup update stable`)
- PostgreSQL 14+ running locally
- `sqlx-cli` for migration management

```bash
cargo install sqlx-cli --no-default-features --features postgres
```

### Steps

```bash
# 1. Create the database
createdb iam_platform

# 2. Copy config
cp .env.example .env
# Set DATABASE_URL=postgres://postgres:postgres@localhost:5432/iam_platform

# 3. Run migrations
sqlx migrate run

# 4. Start the server
cargo run

# Server starts on http://localhost:8080
```

---

## Running Tests

```bash
# Unit tests (no database required)
cargo test --test unit_tests

# Integration tests (requires running PostgreSQL)
DATABASE_URL=postgres://postgres:postgres@localhost:5432/iam_test \
  cargo test --test integration_tests -- --test-threads=1
```

---

## API Reference

All endpoints return JSON. Authentication uses `Authorization: Bearer <token>`.

### Authentication

| Method | Path | Auth | Description |
|--------|------|------|-------------|
| POST | `/auth/register` | ❌ | Register a new user |
| POST | `/auth/login` | ❌ | Login and receive token pair |
| POST | `/auth/refresh` | ❌ | Rotate refresh token |
| POST | `/auth/logout` | ❌ | Revoke session |

#### POST /auth/register
```json
{
  "email": "alice@example.com",
  "username": "alice",
  "password": "SecurePass1",
  "first_name": "Alice",
  "last_name": "Smith"
}
```
Response:
```json
{
  "access_token": "eyJ...",
  "refresh_token": "eyJ...",
  "token_type": "Bearer",
  "expires_in": 900,
  "user": { "id": "...", "email": "alice@example.com", ... }
}
```

#### POST /auth/login
```json
{ "email": "alice@example.com", "password": "SecurePass1" }
```

#### POST /auth/refresh
```json
{ "refresh_token": "eyJ..." }
```

---

### Users

| Method | Path | Auth | Description |
|--------|------|------|-------------|
| GET | `/users/me` | ✅ | Get current user profile |
| PATCH | `/users/me` | ✅ | Update current user profile |

#### PATCH /users/me
```json
{ "first_name": "Alice", "last_name": "Updated", "username": "alice2" }
```

---

### Organizations

| Method | Path | Auth | Description |
|--------|------|------|-------------|
| POST | `/organizations` | ✅ | Create organization |
| GET | `/organizations` | ✅ | List organizations (paginated) |
| GET | `/organizations/:id` | ✅ Member | Get organization |
| PATCH | `/organizations/:id` | ✅ `organization:update` | Update organization |

#### POST /organizations
```json
{
  "name": "Acme Corp",
  "slug": "acme-corp",
  "description": "Our main company org"
}
```

Query params for GET `/organizations`: `?page=1&per_page=20&search=acme`

---

### Memberships

| Method | Path | Auth | Description |
|--------|------|------|-------------|
| GET | `/organizations/:org_id/members` | ✅ Member | List members |
| POST | `/organizations/:org_id/members` | ✅ `member:add` | Add member |
| DELETE | `/organizations/:org_id/members/:user_id` | ✅ `member:remove` | Remove member |
| POST | `/organizations/:org_id/members/:user_id/roles` | ✅ `role:assign` | Assign role to member |
| DELETE | `/organizations/:org_id/members/:user_id/roles/:role_id` | ✅ `role:assign` | Remove role from member |

#### POST /organizations/:org_id/members
```json
{ "user_id": "uuid-of-user-to-add" }
```

#### POST /organizations/:org_id/members/:user_id/roles
```json
{ "role_id": "uuid-of-role" }
```

---

### Roles

| Method | Path | Auth | Description |
|--------|------|------|-------------|
| POST | `/organizations/:org_id/roles` | ✅ `role:create` | Create role |
| GET | `/organizations/:org_id/roles` | ✅ Member | List roles |
| GET | `/organizations/:org_id/roles/:role_id` | ✅ Member | Get role with permissions |
| PATCH | `/organizations/:org_id/roles/:role_id` | ✅ `role:update` | Update role |
| DELETE | `/organizations/:org_id/roles/:role_id` | ✅ `role:delete` | Delete role |
| POST | `/organizations/:org_id/roles/:role_id/permissions` | ✅ `role:update` | Assign permissions to role |

#### POST /organizations/:org_id/roles
```json
{ "name": "Editor", "description": "Can edit content" }
```

#### POST /organizations/:org_id/roles/:role_id/permissions
```json
{ "permission_ids": ["uuid1", "uuid2"] }
```

---

### Permissions

| Method | Path | Auth | Description |
|--------|------|------|-------------|
| GET | `/permissions` | ✅ | List all platform permissions |
| POST | `/permissions` | ✅ | Create a new permission |
| GET | `/permissions/check` | ✅ | Check if caller has a permission |
| GET | `/organizations/:org_id/permissions` | ✅ Member | Get caller's permissions in org |

#### GET /permissions/check
```
GET /permissions/check?organization_id=<uuid>&permission=role:create
```
Response:
```json
{
  "allowed": true,
  "user_id": "...",
  "organization_id": "...",
  "permission": "role:create"
}
```

---

### Sessions

| Method | Path | Auth | Description |
|--------|------|------|-------------|
| GET | `/sessions` | ✅ | List active sessions |
| DELETE | `/sessions/:id` | ✅ | Revoke a session |

---

### API Keys

| Method | Path | Auth | Description |
|--------|------|------|-------------|
| POST | `/organizations/:org_id/api-keys` | ✅ `api_key:create` | Create API key |
| GET | `/organizations/:org_id/api-keys` | ✅ Member | List API keys |
| DELETE | `/organizations/:org_id/api-keys/:key_id` | ✅ `api_key:delete` | Revoke API key |

#### POST /organizations/:org_id/api-keys
```json
{
  "name": "Production Key",
  "description": "Used by CI",
  "scopes": ["api_key:read", "organization:read"],
  "expires_at": "2027-01-01T00:00:00Z"
}
```

Response includes `key` field **once only** — store it immediately:
```json
{
  "api_key": { "id": "...", "key_prefix": "iam_a1b2c3d4", ... },
  "key": "iam_a1b2c3d4e5f6...",
  "warning": "Store this key securely. It will not be shown again."
}
```

---

## Default Permissions

The seed migration (`008`) inserts all platform permissions:

| Name | Resource | Action |
|------|----------|--------|
| `user:create` | user | create |
| `user:read` | user | read |
| `user:update` | user | update |
| `user:delete` | user | delete |
| `organization:read` | organization | read |
| `organization:update` | organization | update |
| `member:add` | membership | add |
| `member:remove` | membership | remove |
| `role:create` | role | create |
| `role:read` | role | read |
| `role:update` | role | update |
| `role:delete` | role | delete |
| `role:assign` | role | assign |
| `api_key:create` | api_key | create |
| `api_key:read` | api_key | read |
| `api_key:delete` | api_key | delete |
| `audit_log:read` | audit_log | read |

---

## Security Design

- **Passwords** — Argon2id with random salt per hash. Never stored or logged in plaintext.
- **JWTs** — HS256, short-lived access tokens (15 min), longer refresh tokens (7 days).
- **Refresh token rotation** — Each refresh invalidates the old session and issues a new token pair.
- **Session storage** — Only SHA-256 hashes of refresh tokens are stored in the DB.
- **API keys** — Only SHA-256 hash stored. Plaintext shown once at creation time.
- **Authorization** — Every mutating org endpoint checks `has_permission(user, org, perm)` via a single SQL join query through the RBAC graph.
- **Audit trail** — All significant actions are appended to `audit_logs`. Foreign keys are intentionally omitted so logs survive entity deletion.

---

## Environment Variables

| Variable | Description | Default |
|---|---|---|
| `DATABASE_URL` | PostgreSQL connection string | (required) |
| `JWT_SECRET` | HS256 signing secret (min 32 chars) | (required) |
| `SERVER_HOST` | Bind address | `0.0.0.0` |
| `SERVER_PORT` | Bind port | `8080` |
| `RUST_LOG` | Log level filter | `iam_platform=debug` |

All `APP__*` prefixed env vars map to nested config keys, e.g. `APP__JWT__ACCESS_TOKEN_EXPIRY_SECS=1800`.
