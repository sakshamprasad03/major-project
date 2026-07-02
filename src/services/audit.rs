use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    models::audit_log::CreateAuditLog,
    repositories::audit_log::AuditLogRepository,
};

pub struct AuditService;

impl AuditService {
    /// Record an audit event. Failures are logged but never propagate to the caller.
    pub async fn record(
        db: &PgPool,
        actor_id: Option<Uuid>,
        actor_type: &str,
        action: &str,
        resource_type: &str,
        resource_id: Option<Uuid>,
        organization_id: Option<Uuid>,
        metadata: Option<serde_json::Value>,
        ip_address: Option<String>,
    ) {
        let entry = CreateAuditLog {
            actor_id,
            actor_type: actor_type.to_string(),
            action: action.to_string(),
            resource_type: resource_type.to_string(),
            resource_id,
            organization_id,
            metadata,
            ip_address,
        };

        if let Err(e) = AuditLogRepository::create(db, entry).await {
            tracing::error!(error = %e, action = action, "Failed to write audit log");
        }
    }

    /// Convenience: record a user-initiated action.
    pub async fn user_action(
        db: &PgPool,
        user_id: Uuid,
        action: &str,
        resource_type: &str,
        resource_id: Option<Uuid>,
        organization_id: Option<Uuid>,
        ip_address: Option<String>,
    ) {
        Self::record(
            db,
            Some(user_id),
            "user",
            action,
            resource_type,
            resource_id,
            organization_id,
            None,
            ip_address,
        )
        .await;
    }
}
