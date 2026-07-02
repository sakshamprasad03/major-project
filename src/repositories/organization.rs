use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    errors::AppResult,
    models::organization::{Organization, PaginatedOrganizations},
};

pub struct OrganizationRepository;

impl OrganizationRepository {
    pub async fn create(
        db: &PgPool,
        name: &str,
        slug: &str,
        description: Option<&str>,
        owner_id: Uuid,
    ) -> AppResult<Organization> {
        let org = sqlx::query_as!(
            Organization,
            r#"INSERT INTO organizations (name, slug, description, owner_id)
               VALUES ($1, $2, $3, $4)
               RETURNING id, name, slug, description, owner_id, is_active, created_at, updated_at"#,
            name,
            slug,
            description,
            owner_id
        )
        .fetch_one(db)
        .await?;
        Ok(org)
    }

    pub async fn find_by_id(db: &PgPool, id: Uuid) -> AppResult<Option<Organization>> {
        let org = sqlx::query_as!(
            Organization,
            r#"SELECT id, name, slug, description, owner_id, is_active, created_at, updated_at
               FROM organizations WHERE id = $1"#,
            id
        )
        .fetch_optional(db)
        .await?;
        Ok(org)
    }

    pub async fn list(
        db: &PgPool,
        page: u32,
        per_page: u32,
        search: Option<&str>,
    ) -> AppResult<PaginatedOrganizations> {
        let offset = ((page - 1) * per_page) as i64;
        let limit = per_page as i64;
        let pattern = search.map(|s| format!("%{}%", s));

        let orgs = sqlx::query_as!(
            Organization,
            r#"SELECT id, name, slug, description, owner_id, is_active, created_at, updated_at
               FROM organizations
               WHERE ($1::text IS NULL OR name ILIKE $1 OR slug ILIKE $1)
               ORDER BY created_at DESC
               LIMIT $2 OFFSET $3"#,
            pattern,
            limit,
            offset
        )
        .fetch_all(db)
        .await?;

        let total = sqlx::query_scalar!(
            "SELECT COUNT(*) FROM organizations WHERE ($1::text IS NULL OR name ILIKE $1 OR slug ILIKE $1)",
            pattern
        )
        .fetch_one(db)
        .await?
        .unwrap_or(0);

        let total_pages = ((total as f64) / (per_page as f64)).ceil() as u32;

        Ok(PaginatedOrganizations {
            data: orgs,
            total,
            page,
            per_page,
            total_pages,
        })
    }

    pub async fn update(
        db: &PgPool,
        id: Uuid,
        name: Option<&str>,
        description: Option<Option<&str>>,
    ) -> AppResult<Organization> {
        let org = sqlx::query_as!(
            Organization,
            r#"UPDATE organizations
               SET name        = COALESCE($2, name),
                   description = COALESCE($3, description),
                   updated_at  = NOW()
               WHERE id = $1
               RETURNING id, name, slug, description, owner_id, is_active, created_at, updated_at"#,
            id,
            name,
            description.flatten()
        )
        .fetch_one(db)
        .await?;
        Ok(org)
    }

    pub async fn slug_exists(db: &PgPool, slug: &str) -> AppResult<bool> {
        let row = sqlx::query!("SELECT COUNT(*) as count FROM organizations WHERE slug = $1", slug)
            .fetch_one(db)
            .await?;
        Ok(row.count.unwrap_or(0) > 0)
    }
}
