use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    errors::AppResult,
    models::session::{Session, SessionView},
};

pub struct SessionRepository;

impl SessionRepository {
    pub async fn create(
        db: &PgPool,
        user_id: Uuid,
        refresh_token_hash: &str,
        user_agent: Option<&str>,
        ip_address: Option<&str>,
        expires_at: DateTime<Utc>,
    ) -> AppResult<Session> {
        let session = sqlx::query_as!(
            Session,
            r#"INSERT INTO sessions (user_id, refresh_token_hash, user_agent, ip_address, expires_at)
               VALUES ($1, $2, $3, $4, $5)
               RETURNING id, user_id, refresh_token_hash, user_agent, ip_address,
                         is_revoked, expires_at, created_at, last_used_at"#,
            user_id,
            refresh_token_hash,
            user_agent,
            ip_address,
            expires_at
        )
        .fetch_one(db)
        .await?;
        Ok(session)
    }

    pub async fn find_by_token_hash(
        db: &PgPool,
        hash: &str,
    ) -> AppResult<Option<Session>> {
        let session = sqlx::query_as!(
            Session,
            r#"SELECT id, user_id, refresh_token_hash, user_agent, ip_address,
                      is_revoked, expires_at, created_at, last_used_at
               FROM sessions
               WHERE refresh_token_hash = $1
                 AND is_revoked = FALSE
                 AND expires_at > NOW()"#,
            hash
        )
        .fetch_optional(db)
        .await?;
        Ok(session)
    }

    pub async fn list_active_for_user(
        db: &PgPool,
        user_id: Uuid,
    ) -> AppResult<Vec<SessionView>> {
        let sessions = sqlx::query_as!(
            SessionView,
            r#"SELECT id, user_id, user_agent, ip_address,
                      is_revoked, expires_at, created_at, last_used_at
               FROM sessions
               WHERE user_id = $1
                 AND is_revoked = FALSE
                 AND expires_at > NOW()
               ORDER BY last_used_at DESC"#,
            user_id
        )
        .fetch_all(db)
        .await?;
        Ok(sessions)
    }

    pub async fn revoke(db: &PgPool, session_id: Uuid, user_id: Uuid) -> AppResult<bool> {
        let result = sqlx::query!(
            "UPDATE sessions SET is_revoked = TRUE WHERE id = $1 AND user_id = $2",
            session_id,
            user_id
        )
        .execute(db)
        .await?;
        Ok(result.rows_affected() > 0)
    }

    pub async fn revoke_by_token_hash(db: &PgPool, hash: &str) -> AppResult<bool> {
        let result = sqlx::query!(
            "UPDATE sessions SET is_revoked = TRUE WHERE refresh_token_hash = $1",
            hash
        )
        .execute(db)
        .await?;
        Ok(result.rows_affected() > 0)
    }

    pub async fn touch_last_used(db: &PgPool, session_id: Uuid) -> AppResult<()> {
        sqlx::query!(
            "UPDATE sessions SET last_used_at = NOW() WHERE id = $1",
            session_id
        )
        .execute(db)
        .await?;
        Ok(())
    }

    pub async fn revoke_all_for_user(db: &PgPool, user_id: Uuid) -> AppResult<u64> {
        let result = sqlx::query!(
            "UPDATE sessions SET is_revoked = TRUE WHERE user_id = $1 AND is_revoked = FALSE",
            user_id
        )
        .execute(db)
        .await?;
        Ok(result.rows_affected())
    }
}
