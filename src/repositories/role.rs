use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    errors::AppResult,
    models::role::{Role, RoleWithPermissions},
};

pub struct RoleRepository;

impl RoleRepository {
    pub async fn create(
        db: &PgPool,
        organization_id: Uuid,
        name: &str,
        description: Option<&str>,
    ) -> AppResult<Role> {
        let role = sqlx::query_as!(
            Role,
            r#"INSERT INTO roles (organization_id, name, description)
               VALUES ($1, $2, $3)
               RETURNING id, organization_id, name, description, is_system, created_at, updated_at"#,
            organization_id,
            name,
            description
        )
        .fetch_one(db)
        .await?;
        Ok(role)
    }

    pub async fn find_by_id(db: &PgPool, id: Uuid) -> AppResult<Option<Role>> {
        let role = sqlx::query_as!(
            Role,
            r#"SELECT id, organization_id, name, description, is_system, created_at, updated_at
               FROM roles WHERE id = $1"#,
            id
        )
        .fetch_optional(db)
        .await?;
        Ok(role)
    }

    pub async fn find_by_id_with_permissions(
        db: &PgPool,
        id: Uuid,
    ) -> AppResult<Option<RoleWithPermissions>> {
        let role = sqlx::query_as!(
            RoleWithPermissions,
            r#"SELECT
                 r.id, r.organization_id, r.name, r.description, r.is_system,
                 r.created_at, r.updated_at,
                 COALESCE(
                   json_agg(
                     json_build_object('id', p.id, 'name', p.name, 'resource', p.resource, 'action', p.action)
                   ) FILTER (WHERE p.id IS NOT NULL),
                   '[]'::json
                 ) AS "permissions!: serde_json::Value"
               FROM roles r
               LEFT JOIN role_permissions rp ON rp.role_id = r.id
               LEFT JOIN permissions p ON p.id = rp.permission_id
               WHERE r.id = $1
               GROUP BY r.id"#,
            id
        )
        .fetch_optional(db)
        .await?;
        Ok(role)
    }

    pub async fn list_for_org(db: &PgPool, organization_id: Uuid) -> AppResult<Vec<Role>> {
        let roles = sqlx::query_as!(
            Role,
            r#"SELECT id, organization_id, name, description, is_system, created_at, updated_at
               FROM roles
               WHERE organization_id = $1
               ORDER BY is_system DESC, name ASC"#,
            organization_id
        )
        .fetch_all(db)
        .await?;
        Ok(roles)
    }

    pub async fn update(
        db: &PgPool,
        id: Uuid,
        name: Option<&str>,
        description: Option<Option<&str>>,
    ) -> AppResult<Role> {
        let role = sqlx::query_as!(
            Role,
            r#"UPDATE roles
               SET name        = COALESCE($2, name),
                   description = COALESCE($3, description),
                   updated_at  = NOW()
               WHERE id = $1 AND is_system = FALSE
               RETURNING id, organization_id, name, description, is_system, created_at, updated_at"#,
            id,
            name,
            description.flatten()
        )
        .fetch_one(db)
        .await?;
        Ok(role)
    }

    pub async fn delete(db: &PgPool, id: Uuid) -> AppResult<bool> {
        let result = sqlx::query!(
            "DELETE FROM roles WHERE id = $1 AND is_system = FALSE",
            id
        )
        .execute(db)
        .await?;
        Ok(result.rows_affected() > 0)
    }

    pub async fn assign_permissions(
        db: &PgPool,
        role_id: Uuid,
        permission_ids: &[Uuid],
    ) -> AppResult<()> {
        // Use unnest for efficient bulk insert
        sqlx::query!(
            r#"INSERT INTO role_permissions (role_id, permission_id)
               SELECT $1, unnest($2::uuid[])
               ON CONFLICT (role_id, permission_id) DO NOTHING"#,
            role_id,
            permission_ids
        )
        .execute(db)
        .await?;
        Ok(())
    }

    pub async fn remove_permission(
        db: &PgPool,
        role_id: Uuid,
        permission_id: Uuid,
    ) -> AppResult<bool> {
        let result = sqlx::query!(
            "DELETE FROM role_permissions WHERE role_id = $1 AND permission_id = $2",
            role_id,
            permission_id
        )
        .execute(db)
        .await?;
        Ok(result.rows_affected() > 0)
    }
}
