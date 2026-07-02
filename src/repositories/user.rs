use sqlx::PgPool;
use uuid::Uuid;

use crate::{errors::AppResult, models::user::User};

pub struct UserRepository;

impl UserRepository {
    pub async fn find_by_id(db: &PgPool, id: Uuid) -> AppResult<Option<User>> {
        let user = sqlx::query_as!(
            User,
            r#"SELECT id, email, username, password_hash, first_name, last_name,
                      is_active, created_at, updated_at
               FROM users WHERE id = $1"#,
            id
        )
        .fetch_optional(db)
        .await?;
        Ok(user)
    }

    pub async fn find_by_email(db: &PgPool, email: &str) -> AppResult<Option<User>> {
        let user = sqlx::query_as!(
            User,
            r#"SELECT id, email, username, password_hash, first_name, last_name,
                      is_active, created_at, updated_at
               FROM users WHERE email = $1"#,
            email
        )
        .fetch_optional(db)
        .await?;
        Ok(user)
    }

    pub async fn create(
        db: &PgPool,
        email: &str,
        username: &str,
        password_hash: &str,
        first_name: Option<&str>,
        last_name: Option<&str>,
    ) -> AppResult<User> {
        let user = sqlx::query_as!(
            User,
            r#"INSERT INTO users (email, username, password_hash, first_name, last_name)
               VALUES ($1, $2, $3, $4, $5)
               RETURNING id, email, username, password_hash, first_name, last_name,
                         is_active, created_at, updated_at"#,
            email,
            username,
            password_hash,
            first_name,
            last_name
        )
        .fetch_one(db)
        .await?;
        Ok(user)
    }

    pub async fn update(
        db: &PgPool,
        id: Uuid,
        first_name: Option<Option<&str>>,
        last_name: Option<Option<&str>>,
        username: Option<&str>,
    ) -> AppResult<User> {
        let user = sqlx::query_as!(
            User,
            r#"UPDATE users
               SET first_name   = COALESCE($2, first_name),
                   last_name    = COALESCE($3, last_name),
                   username     = COALESCE($4, username),
                   updated_at   = NOW()
               WHERE id = $1
               RETURNING id, email, username, password_hash, first_name, last_name,
                         is_active, created_at, updated_at"#,
            id,
            first_name.flatten(),
            last_name.flatten(),
            username
        )
        .fetch_one(db)
        .await?;
        Ok(user)
    }

    pub async fn email_exists(db: &PgPool, email: &str) -> AppResult<bool> {
        let row = sqlx::query!("SELECT COUNT(*) as count FROM users WHERE email = $1", email)
            .fetch_one(db)
            .await?;
        Ok(row.count.unwrap_or(0) > 0)
    }

    pub async fn username_exists(db: &PgPool, username: &str) -> AppResult<bool> {
        let row =
            sqlx::query!("SELECT COUNT(*) as count FROM users WHERE username = $1", username)
                .fetch_one(db)
                .await?;
        Ok(row.count.unwrap_or(0) > 0)
    }
}
