use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    errors::AppResult,
    models::audit_log::{AuditLog, AuditLogListParams, CreateAuditLog, PaginatedAuditLogs},
};

pub struct AuditLogRepository;

impl AuditLogRepository {
    pub async fn create(db: &PgPool, entry: CreateAuditLog) -> AppResult<AuditLog> {
        let log = sqlx::query_as!(
            AuditLog,
            r#"INSERT INTO audit_logs
                 (actor_id, actor_type, action, resource_type, resource_id,
                  organization_id, metadata, ip_address)
               VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
               RETURNING id, actor_id, actor_type, action, resource_type, resource_id,
                         organization_id, metadata, ip_address, created_at"#,
            entry.actor_id,
            entry.actor_type,
            entry.action,
            entry.resource_type,
            entry.resource_id,
            entry.organization_id,
            entry.metadata,
            entry.ip_address
        )
        .fetch_one(db)
        .await?;
        Ok(log)
    }

    pub async fn list_for_org(
        db: &PgPool,
        organization_id: Uuid,
        params: &AuditLogListParams,
    ) -> AppResult<PaginatedAuditLogs> {
        let page = params.page.unwrap_or(1).max(1);
        let per_page = params.per_page.unwrap_or(20).min(100);
        let offset = ((page - 1) * per_page) as i64;
        let limit = per_page as i64;

        let logs = sqlx::query_as!(
            AuditLog,
            r#"SELECT id, actor_id, actor_type, action, resource_type, resource_id,
                      organization_id, metadata, ip_address, created_at
               FROM audit_logs
               WHERE organization_id = $1
                 AND ($2::uuid IS NULL OR actor_id = $2)
                 AND ($3::text IS NULL OR action = $3)
                 AND ($4::text IS NULL OR resource_type = $4)
               ORDER BY created_at DESC
               LIMIT $5 OFFSET $6"#,
            organization_id,
            params.actor_id,
            params.action,
            params.resource_type,
            limit,
            offset
        )
        .fetch_all(db)
        .await?;

        let total = sqlx::query_scalar!(
            r#"SELECT COUNT(*) FROM audit_logs
               WHERE organization_id = $1
                 AND ($2::uuid IS NULL OR actor_id = $2)
                 AND ($3::text IS NULL OR action = $3)
                 AND ($4::text IS NULL OR resource_type = $4)"#,
            organization_id,
            params.actor_id,
            params.action,
            params.resource_type
        )
        .fetch_one(db)
        .await?
        .unwrap_or(0);

        let total_pages = ((total as f64) / (per_page as f64)).ceil() as u32;

        Ok(PaginatedAuditLogs { data: logs, total, page, per_page, total_pages })
    }
}
