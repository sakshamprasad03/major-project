use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct AuditLog {
    pub id: Uuid,
    pub actor_id: Option<Uuid>,       // None for system events
    pub actor_type: String,           // "user" | "api_key" | "system"
    pub action: String,               // e.g. "user.registered", "org.created"
    pub resource_type: String,        // e.g. "user", "organization"
    pub resource_id: Option<Uuid>,
    pub organization_id: Option<Uuid>,
    pub metadata: Option<serde_json::Value>,
    pub ip_address: Option<String>,
    pub created_at: DateTime<Utc>,
}

/// Well-known audit actions as constants so they are never misspelled
pub mod action {
    pub const USER_REGISTERED: &str = "user.registered";
    pub const USER_LOGGED_IN: &str = "user.logged_in";
    pub const USER_LOGGED_OUT: &str = "user.logged_out";
    pub const USER_UPDATED: &str = "user.updated";

    pub const SESSION_REVOKED: &str = "session.revoked";

    pub const ORG_CREATED: &str = "organization.created";
    pub const ORG_UPDATED: &str = "organization.updated";

    pub const MEMBER_ADDED: &str = "membership.member_added";
    pub const MEMBER_REMOVED: &str = "membership.member_removed";
    pub const MEMBER_ROLE_ASSIGNED: &str = "membership.role_assigned";
    pub const MEMBER_ROLE_REMOVED: &str = "membership.role_removed";

    pub const ROLE_CREATED: &str = "role.created";
    pub const ROLE_UPDATED: &str = "role.updated";
    pub const ROLE_DELETED: &str = "role.deleted";
    pub const PERMISSION_ASSIGNED: &str = "role.permission_assigned";

    pub const PERMISSION_CREATED: &str = "permission.created";

    pub const API_KEY_CREATED: &str = "api_key.created";
    pub const API_KEY_REVOKED: &str = "api_key.revoked";
}

#[derive(Debug)]
pub struct CreateAuditLog {
    pub actor_id: Option<Uuid>,
    pub actor_type: String,
    pub action: String,
    pub resource_type: String,
    pub resource_id: Option<Uuid>,
    pub organization_id: Option<Uuid>,
    pub metadata: Option<serde_json::Value>,
    pub ip_address: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct AuditLogListParams {
    pub page: Option<u32>,
    pub per_page: Option<u32>,
    pub actor_id: Option<Uuid>,
    pub action: Option<String>,
    pub resource_type: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct PaginatedAuditLogs {
    pub data: Vec<AuditLog>,
    pub total: i64,
    pub page: u32,
    pub per_page: u32,
    pub total_pages: u32,
}
