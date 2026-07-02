use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    errors::AppResult,
    models::api_key::{ApiKeyCreated, ApiKeyView, CreateApiKeyRequest},
    repositories::api_key::ApiKeyRepository,
    services::auth::{generate_api_key, hash_token},
};

pub struct ApiKeyService;

impl ApiKeyService {
    pub async fn create(
        db: &PgPool,
        organization_id: Uuid,
        created_by: Uuid,
        req: CreateApiKeyRequest,
    ) -> AppResult<ApiKeyCreated> {
        let plaintext = generate_api_key();
        let key_hash = hash_token(&plaintext);
        let key_prefix = plaintext[..12].to_string(); // "iam_" + first 8 hex chars

        let api_key = ApiKeyRepository::create(
            db,
            organization_id,
            created_by,
            &req.name,
            req.description.as_deref(),
            &key_prefix,
            &key_hash,
            &req.scopes,
            req.expires_at,
        )
        .await?;

        // Convert ApiKey → ApiKeyView (drops key_hash)
        let view = ApiKeyView {
            id: api_key.id,
            organization_id: api_key.organization_id,
            created_by: api_key.created_by,
            name: api_key.name,
            description: api_key.description,
            key_prefix: api_key.key_prefix,
            scopes: api_key.scopes,
            is_active: api_key.is_active,
            expires_at: api_key.expires_at,
            last_used_at: api_key.last_used_at,
            created_at: api_key.created_at,
        };

        Ok(ApiKeyCreated { api_key: view, key: plaintext })
    }

    pub async fn list(db: &PgPool, organization_id: Uuid) -> AppResult<Vec<ApiKeyView>> {
        ApiKeyRepository::list_for_org(db, organization_id).await
    }

    pub async fn revoke(db: &PgPool, id: Uuid, organization_id: Uuid) -> AppResult<bool> {
        ApiKeyRepository::revoke(db, id, organization_id).await
    }
}
