use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct Permission {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub resource: String,
    pub action: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct CreatePermissionRequest {
    pub name: String,
    pub description: Option<String>,
    pub resource: String,
    pub action: String,
}

/// Checks whether a user has a specific permission in an org.
#[derive(Debug)]
pub struct PermissionCheck {
    pub user_id: Uuid,
    pub organization_id: Uuid,
    pub permission: String, // e.g. "user:create"
}

#[derive(Debug, Serialize)]
pub struct PermissionCheckResult {
    pub allowed: bool,
    pub user_id: Uuid,
    pub organization_id: Uuid,
    pub permission: String,
}
