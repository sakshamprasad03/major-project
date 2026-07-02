use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    errors::AppResult,
    models::api_key::{ApiKey, ApiKeyView},
};

pub struct ApiKeyRepository;

impl ApiKeyRepository {
    pub async fn create(
        db: &PgPool,
        organization_id: Uuid,
        created_by: Uuid,
        name: &str,
        description: Option<&str>,
        key_prefix: &str,
        key_hash: &str,
        scopes: &[String],
        expires_at: Option<chrono::DateTime<chrono::Utc>>,
    ) -> AppResult<ApiKey> {
        let key = sqlx::query_as!(
            ApiKey,
            r#"INSERT INTO api_keys
                 (organization_id, created_by, name, description, key_prefix, key_hash, scopes, expires_at)
               VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
               RETURNING id, organization_id, created_by, name, description, key_prefix, key_hash,
                         scopes, is_active, expires_at, last_used_at, created_at"#,
            organization_id,
            created_by,
            name,
            description,
            key_prefix,
            key_hash,
            scopes,
            expires_at
        )
        .fetch_one(db)
        .await?;
        Ok(key)
    }

    pub async fn find_by_hash(db: &PgPool, key_hash: &str) -> AppResult<Option<ApiKey>> {
        let key = sqlx::query_as!(
            ApiKey,
            r#"SELECT id, organization_id, created_by, name, description, key_prefix, key_hash,
                      scopes, is_active, expires_at, last_used_at, created_at
               FROM api_keys
               WHERE key_hash = $1
                 AND is_active = TRUE
                 AND (expires_at IS NULL OR expires_at > NOW())"#,
            key_hash
        )
        .fetch_optional(db)
        .await?;
        Ok(key)
    }

    pub async fn list_for_org(db: &PgPool, organization_id: Uuid) -> AppResult<Vec<ApiKeyView>> {
        let keys = sqlx::query_as!(
            ApiKeyView,
            r#"SELECT id, organization_id, created_by, name, description, key_prefix,
                      scopes, is_active, expires_at, last_used_at, created_at
               FROM api_keys
               WHERE organization_id = $1
               ORDER BY created_at DESC"#,
            organization_id
        )
        .fetch_all(db)
        .await?;
        Ok(keys)
    }

    pub async fn revoke(
        db: &PgPool,
        id: Uuid,
        organization_id: Uuid,
    ) -> AppResult<bool> {
        let result = sqlx::query!(
            "UPDATE api_keys SET is_active = FALSE WHERE id = $1 AND organization_id = $2",
            id,
            organization_id
        )
        .execute(db)
        .await?;
        Ok(result.rows_affected() > 0)
    }

    pub async fn touch_last_used(db: &PgPool, id: Uuid) -> AppResult<()> {
        sqlx::query!("UPDATE api_keys SET last_used_at = NOW() WHERE id = $1", id)
            .execute(db)
            .await?;
        Ok(())
    }
}
