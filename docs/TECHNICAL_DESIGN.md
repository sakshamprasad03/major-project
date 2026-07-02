# Technical Design Document
## IAM Platform — Identity & Access Management System

---

## 1. System Overview

The IAM Platform is a production-grade backend service that provides authentication, authorization, and access control for multi-tenant applications. It is inspired by systems such as Auth0, Clerk, and Okta.

The system answers three fundamental questions:

1. **Who is the user?** — Handled by the authentication layer (JWT + Argon2id password hashing).
2. **Which organization does the user belong to?** — Handled by the membership model.
3. **What is the user allowed to do?** — Handled by the RBAC authorization engine.

The platform is intentionally scoped as a backend-only API service. It exposes no frontend and is designed to be consumed by client applications or other services.

---

## 2. Architecture

### 2.1 High-Level Component Diagram

```
┌─────────────────────────────────────────────────────────────┐
│                        HTTP Clients                          │
│              (Web Apps, Mobile Apps, Services)               │
└─────────────────────────┬───────────────────────────────────┘
                          │ HTTPS
                          ▼
┌─────────────────────────────────────────────────────────────┐
│                     Axum HTTP Server                         │
│                                                             │
│  ┌──────────┐  ┌──────────────┐  ┌──────────────────────┐  │
│  │  Routes  │→ │  Middleware  │→ │      Handlers        │  │
│  │          │  │  (JWT Auth,  │  │  (thin, one per      │  │
│  │ /auth/*  │  │   CORS,      │  │   endpoint group)    │  │
│  │ /users/* │  │   Tracing,   │  └──────────┬───────────┘  │
│  │ /orgs/*  │  │   Timeout)   │             │              │
│  │ /roles/* │  └──────────────┘             │              │
│  │ /perms/* │                               ▼              │
│  │ /sessions│             ┌─────────────────────────────┐  │
│  │ /api-keys│             │         Services            │  │
│  └──────────┘             │  auth · authorization ·     │  │
│                           │  audit · organization ·     │  │
│                           │  api_key                    │  │
│                           └──────────────┬──────────────┘  │
│                                          │                  │
│                           ┌──────────────▼──────────────┐  │
│                           │        Repositories         │  │
│                           │  user · session · org ·     │  │
│                           │  membership · role ·        │  │
│                           │  permission · api_key ·     │  │
│                           │  audit_log                  │  │
│                           └──────────────┬──────────────┘  │
└──────────────────────────────────────────┼─────────────────┘
                                           │ SQLx (async)
                                           ▼
                          ┌────────────────────────────────┐
                          │          PostgreSQL 16          │
                          │                                │
                          │  users · organizations ·       │
                          │  memberships · roles ·         │
                          │  permissions · role_perms ·    │
                          │  member_roles · sessions ·     │
                          │  api_keys · audit_logs         │
                          └────────────────────────────────┘
```

### 2.2 Layered Architecture

The codebase is divided into four strict layers. Each layer only calls the layer directly below it.

```
Handlers  →  Services  →  Repositories  →  PostgreSQL
```

| Layer | Responsibility |
|---|---|
| **Handlers** | Parse HTTP request, call service, return HTTP response. No SQL. No business logic. |
| **Services** | Orchestrate business rules. Call one or more repositories. Own transactions. |
| **Repositories** | Execute a single SQL query. Return typed Rust structs. No business logic. |
| **Models** | Plain data types: DB row structs, request/response types. No methods. |

This separation means: if you want to change the database, only the repository layer changes. If you want to add a new endpoint, only a handler and route need to be added.

---

## 3. Database Design

### 3.1 Entity Relationship Diagram

```
┌──────────┐       ┌───────────────┐       ┌──────────────┐
│  users   │       │ organizations │       │  audit_logs  │
├──────────┤       ├───────────────┤       ├──────────────┤
│ id (PK)  │──┐    │ id (PK)       │       │ id (PK)      │
│ email    │  │    │ name          │       │ actor_id     │
│ username │  │    │ slug          │       │ actor_type   │
│ pwd_hash │  │    │ description   │       │ action       │
│ first_nm │  │    │ owner_id (FK) │←──┐   │ resource_type│
│ last_nm  │  │    │ is_active     │   │   │ resource_id  │
│ is_active│  │    └───────┬───────┘   │   │ org_id       │
│ created  │  │            │           │   │ metadata     │
└──────────┘  │            │           │   │ ip_address   │
              │            │           │   │ created_at   │
              │     ┌──────▼───────┐   │   └──────────────┘
              │     │ memberships  │   │
              └────►├──────────────┤   │   ┌──────────────┐
                    │ id (PK)      │   │   │   api_keys   │
                    │ user_id (FK) │   │   ├──────────────┤
                    │ org_id (FK)  │───┘   │ id (PK)      │
                    │ created_at   │       │ org_id (FK)  │
                    └──────┬───────┘       │ created_by   │
                           │               │ name         │
                           │               │ key_prefix   │
                    ┌──────▼───────┐       │ key_hash     │
                    │ member_roles │       │ scopes[]     │
                    ├──────────────┤       │ is_active    │
                    │ id (PK)      │       │ expires_at   │
                    │ membership_id│       └──────────────┘
                    │ role_id (FK) │
                    └──────────────┘       ┌──────────────┐
                                           │   sessions   │
                    ┌──────────────┐       ├──────────────┤
                    │    roles     │       │ id (PK)      │
                    ├──────────────┤       │ user_id (FK) │
                    │ id (PK)      │       │ token_hash   │
                    │ org_id (FK)  │       │ user_agent   │
                    │ name         │       │ ip_address   │
                    │ description  │       │ is_revoked   │
                    │ is_system    │       │ expires_at   │
                    └──────┬───────┘       └──────────────┘
                           │
                    ┌──────▼───────┐
                    │role_perms    │
                    ├──────────────┤
                    │ role_id (FK) │
                    │ perm_id (FK) │       ┌──────────────┐
                    └──────────────┘       │ permissions  │
                                           ├──────────────┤
                                           │ id (PK)      │
                                           │ name         │
                                           │ resource     │
                                           │ action       │
                                           └──────────────┘
```

### 3.2 Table Descriptions

**users** — Core identity record. Password is stored as Argon2id hash. Email and username are lowercased-unique via partial indexes.

**organizations** — A tenant/group. Has one owner (a user). Slug is URL-safe and unique. On creation, three system roles (Owner, Admin, Member) are automatically seeded.

**memberships** — The join table between users and organizations. A user can belong to many organizations. A unique constraint on `(user_id, organization_id)` prevents duplicate membership.

**roles** — Scoped to an organization. `is_system = TRUE` roles (Owner, Admin, Member) cannot be deleted via the API. Custom roles are unrestricted.

**permissions** — Global, platform-level. Defined once, reused across all organizations. Stored as `resource:action` strings e.g. `role:create`. Seeded by migration 008.

**role_permissions** — Many-to-many join between roles and permissions. Unique constraint on `(role_id, permission_id)`.

**member_roles** — Assigns roles to a specific membership (user-in-org). Unique on `(membership_id, role_id)`.

**sessions** — One row per login. Stores a SHA-256 hash of the refresh JWT. Supports revocation and listing. Token rotation creates a new row and soft-deletes the old one via `is_revoked`.

**api_keys** — Org-scoped. Only the SHA-256 hash of the key is stored. The plaintext is shown once at creation and never again. Supports scopes and optional expiry.

**audit_logs** — Append-only. No foreign keys on `actor_id` or `resource_id` by design — logs must survive deletion of the referenced entities.

### 3.3 Indexes

Every foreign key has an index. Additional indexes:

| Table | Index | Reason |
|---|---|---|
| users | `LOWER(email)` unique | Case-insensitive login lookup |
| users | `LOWER(username)` unique | Case-insensitive uniqueness |
| organizations | `LOWER(slug)` unique | URL-safe slug uniqueness |
| organizations | GIN on `name` | Full-text search support |
| memberships | `(user_id, organization_id)` unique | Prevent duplicate membership |
| sessions | `refresh_token_hash` unique | O(1) token lookup on refresh |
| sessions | `(user_id, is_revoked, expires_at)` | Active session listing |
| api_keys | `key_hash` unique | O(1) key authentication lookup |
| audit_logs | `(organization_id, created_at DESC)` | Paginated org audit feeds |

### 3.4 Migration Strategy

Migrations are forward-only, numbered sequentially, and managed by SQLx's built-in migrate runner. They execute automatically on startup before the server begins accepting traffic. This ensures the schema is always consistent with the binary in deployment.

No down migrations are provided by design — in production, rollback is handled by deploying the previous binary version, not by reversing schema changes.

---

## 4. Authentication Flow

### 4.1 Registration

```
Client                          Server                        Database
  │                               │                               │
  │  POST /auth/register          │                               │
  │─────────────────────────────►│                               │
  │                               │ Validate input                │
  │                               │ Check email/username unique ──►│
  │                               │◄─────────────────────────────│
  │                               │ Argon2id hash password        │
  │                               │ INSERT user ─────────────────►│
  │                               │ CREATE session ──────────────►│
  │                               │ Generate access JWT           │
  │                               │ Generate refresh JWT          │
  │                               │ Hash refresh JWT              │
  │                               │ UPDATE session with hash ────►│
  │                               │ INSERT audit_log ────────────►│
  │◄─────────────────────────────│                               │
  │  {access_token, refresh_token}│                               │
```

### 4.2 Login

Same flow as registration after the point of user lookup — verify Argon2id hash, issue token pair, create session.

### 4.3 Request Authentication

```
Client                          Server
  │                               │
  │  GET /users/me                │
  │  Authorization: Bearer <JWT>  │
  │─────────────────────────────►│
  │                               │ AuthenticatedUser extractor
  │                               │ → extract Bearer token from header
  │                               │ → decode + verify JWT signature
  │                               │ → validate exp claim
  │                               │ → parse user_id from sub claim
  │                               │ → inject AuthenticatedUser into handler
  │                               │
  │                               │ Handler executes with user_id available
  │◄─────────────────────────────│
  │  200 { user: { ... } }        │
```

If the token is missing, malformed, expired, or signed with the wrong secret, the extractor returns `401 Unauthorized` before the handler is ever called.

### 4.4 Token Refresh with Rotation

```
Client                          Server                        Database
  │                               │                               │
  │  POST /auth/refresh           │                               │
  │  {refresh_token: "eyJ..."}    │                               │
  │─────────────────────────────►│                               │
  │                               │ Decode + verify refresh JWT   │
  │                               │ SHA-256 hash the token        │
  │                               │ Lookup session by hash ──────►│
  │                               │◄─────────────────────────────│
  │                               │ (if not found or revoked → 401)
  │                               │                               │
  │                               │ Revoke old session ──────────►│
  │                               │ Create new session ──────────►│
  │                               │ Generate new access JWT       │
  │                               │ Generate new refresh JWT      │
  │                               │ Store hash of new refresh ───►│
  │◄─────────────────────────────│                               │
  │  {access_token, refresh_token}│                               │
```

Token rotation means a stolen refresh token can only be used once. If a revoked token is replayed, the lookup fails and a 401 is returned.

---

## 5. Authorization Engine

### 5.1 RBAC Model

```
User
 └─► Membership (User ∩ Organization)
       └─► MemberRole (Membership ∩ Role)
             └─► RolePermission (Role ∩ Permission)
                   └─► Permission { name: "role:create" }
```

The authorization check traverses this graph in a single SQL query:

```sql
SELECT EXISTS (
  SELECT 1
  FROM memberships m
  JOIN member_roles mr ON mr.membership_id = m.id
  JOIN role_permissions rp ON rp.role_id = mr.role_id
  JOIN permissions p ON p.id = rp.permission_id
  WHERE m.user_id        = $1   -- the requesting user
    AND m.organization_id = $2  -- the org being accessed
    AND p.name            = $3  -- the required permission
)
```

The result is a boolean. The entire RBAC graph is evaluated in one round-trip. No application-level permission caching is needed at this scale.

### 5.2 Authorization Service API

The central function available anywhere in the codebase:

```rust
// Returns Ok(()) or Err(AppError::Forbidden)
AuthorizationService::require_permission(
    &db,
    user_id,
    organization_id,
    "role:create",
).await?;

// Returns a result struct for the /permissions/check endpoint
AuthorizationService::check_permission(&db, PermissionCheck {
    user_id,
    organization_id,
    permission: "api_key:create".to_string(),
}).await?;
```

### 5.3 System Roles

When an organization is created, three system roles are automatically seeded:

| Role | Intended Purpose |
|---|---|
| Owner | Full control. Assigned to the creator automatically. |
| Admin | Manage members and roles. |
| Member | Read-only access. |

System roles (`is_system = TRUE`) cannot be deleted via the API. Custom roles can be freely created and deleted.

**Note on bootstrapping:** The Owner role is seeded but permission assignment to it is left to the operator via the API, which is correct for a platform like this — the deployer decides which permissions map to which roles per organization.

---

## 6. API Design Decisions

### REST conventions followed

- Resources are plural nouns: `/organizations`, `/roles`, `/permissions`
- Nested resources express ownership: `/organizations/:id/roles`
- HTTP verbs map to CRUD: GET list, GET single, POST create, PATCH update, DELETE remove
- 200 for success (201 would be more strict but 200 is acceptable for non-strict REST)
- 401 for unauthenticated, 403 for authenticated but unauthorized, 404 for missing, 409 for conflict, 422 for validation errors

### Response envelope

All responses are wrapped in a named key:
```json
{ "organization": { ... } }
{ "roles": [ ... ] }
```
This is intentional — it leaves room to add pagination metadata, warnings, or additional top-level fields without breaking existing clients.

### Error format

All errors use a consistent structure:
```json
{
  "error": {
    "code": "NOT_FOUND",
    "message": "Organization abc not found"
  }
}
```
This makes errors machine-parseable (`code`) and human-readable (`message`).

---

## 7. Security Design

### Password storage

Argon2id is used — the current OWASP-recommended algorithm for password hashing. A unique random salt is generated per password via `SaltString::generate(&mut OsRng)`. The hash is never logged, never returned in API responses, and never compared in plaintext.

### Token storage

Neither refresh tokens nor API keys are stored in plaintext. Only their SHA-256 hashes are stored in the database. This means a database breach does not expose active tokens.

### API key format

Keys are formatted as `iam_<64 hex chars>`. The `iam_` prefix allows easy identification in logs and prevents confusion with other secret types. The first 12 characters (`key_prefix`) are stored for display purposes only — not enough to reconstruct the key.

### JWT claims

Access tokens carry only `sub` (user id), `exp`, `iat`, `jti`, and `token_type`. They deliberately do not carry permissions or organization memberships — these are always looked up live from the database to prevent stale authorization decisions.

### Input validation

Validation is applied at the handler layer before any database interaction:
- Email format checked
- Password strength enforced (min 8 chars, uppercase, digit)
- Username minimum length enforced
- Empty required strings rejected

Database-level constraints (unique indexes, NOT NULL, foreign keys) serve as the final safety net.

---

## 8. Design Decisions and Tradeoffs

### Decision 1: SQLx over SeaORM

**Chose:** SQLx with raw SQL queries and compile-time verification.

**Reason:** SQLx macros (`query_as!`, `query_scalar!`) verify every query against a live database at compile time. This catches type mismatches and schema drift before the binary ships. SeaORM's query builder adds abstraction that obscures the SQL being executed, making performance analysis and query tuning harder.

**Tradeoff:** Raw SQL is more verbose. Schema changes require updating both the migration and the Rust query. The compile-time check partially mitigates this by catching drift immediately.

---

### Decision 2: JWT access + refresh token pair (not sessions-only)

**Chose:** Short-lived JWTs (15 min) with long-lived refresh tokens (7 days) stored server-side.

**Reason:** Stateless JWT access tokens allow request authentication without a database round-trip on every request. The server-side session row for refresh tokens enables revocation — something pure JWTs cannot support without a blocklist.

**Tradeoff:** Access tokens cannot be individually revoked before expiry. A 15-minute window is an acceptable tradeoff. If immediate revocation is needed, access token TTL can be reduced to 1–2 minutes.

---

### Decision 3: Token rotation on refresh

**Chose:** Issue a new refresh token and revoke the old one on every `/auth/refresh` call.

**Reason:** Rotation means a stolen refresh token can only be replayed once. The attacker and the legitimate user cannot both hold a valid token at the same time.

**Tradeoff:** Clients that call refresh concurrently (e.g. two tabs) may race and invalidate each other's sessions. This is acceptable for the project scope. Production systems handle this with a short refresh grace window.

---

### Decision 4: Global permissions, org-scoped roles

**Chose:** `permissions` table is global (no `organization_id`). `roles` table is org-scoped.

**Reason:** Permission names like `role:create` are universal concepts. Having them global means they're defined once and reused across all organizations. Organizations express their policy by assigning different permissions to their custom roles.

**Tradeoff:** You cannot define a permission that only exists in one organization. This is intentional — permission semantics should be platform-wide and consistent.

---

### Decision 5: Audit logs with no foreign keys

**Chose:** `audit_logs.actor_id` and `audit_logs.resource_id` are plain UUIDs with no FK constraint.

**Reason:** Audit logs must be permanent. If a user is deleted, their audit history must remain. FK constraints would either block deletion or cascade-delete the audit trail — both are wrong for an audit system.

**Tradeoff:** The database cannot enforce referential integrity on these columns. The application layer is responsible for inserting valid IDs. This is an acceptable tradeoff for an append-only audit store.

---

### Decision 6: System roles seeded per organization

**Chose:** Owner, Admin, and Member roles are created automatically when an organization is created.

**Reason:** Every organization needs a baseline role structure. Without it, the first member (the owner) would have no roles, and the permission checks would deny everything, creating a chicken-and-egg problem.

**Tradeoff:** These roles start with no permissions assigned. The operator must assign permissions to them via the API after creation. An alternative would be to auto-assign permissions, but this makes assumptions about what "Owner" means that may differ across deployments.

---

### Decision 7: Argon2id over bcrypt

**Chose:** Argon2id (via the `argon2` crate).

**Reason:** Argon2id won the Password Hashing Competition in 2015 and is the current OWASP recommendation. It is resistant to GPU cracking attacks due to configurable memory hardness. bcrypt, while still acceptable, does not have memory-hard properties.

**Tradeoff:** Slightly more complex to configure (time cost, memory cost, parallelism). The `argon2` crate's defaults are secure and were left unchanged.

---

## 9. What Would Be Added in Production

The following are explicitly out of scope for this submission but would be required in a production system:

**Redis caching** — Cache `has_permission` results for hot paths. Invalidate on role/membership changes.

**Rate limiting** — Protect `/auth/login` and `/auth/register` against brute force. The `tower` ecosystem provides middleware for this.

**Background jobs** — Prune expired sessions and revoked API keys on a schedule. Would use a crate like `tokio-cron-scheduler`.

**Email verification** — Confirm ownership of email address on registration.

**Organization invitations** — Invite users by email rather than requiring their UUID.

**Webhook delivery** — Emit events (member.added, role.assigned) to registered HTTP endpoints for downstream integrations.

**CI/CD pipeline** — GitHub Actions running `cargo test`, `cargo clippy`, `cargo fmt --check`, and building the Docker image on every push.

**Observability** — Prometheus metrics endpoint + Grafana dashboard for request rate, error rate, DB query latency.

**mTLS / API key middleware** — Authenticate incoming requests using API keys as an alternative to JWTs for service-to-service calls.
