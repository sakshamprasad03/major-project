use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    errors::AppResult,
    models::permission::Permission,
};

pub struct PermissionRepository;

impl PermissionRepository {
    pub async fn create(
        db: &PgPool,
        name: &str,
        description: Option<&str>,
        resource: &str,
        action: &str,
    ) -> AppResult<Permission> {
        let perm = sqlx::query_as!(
            Permission,
            r#"INSERT INTO permissions (name, description, resource, action)
               VALUES ($1, $2, $3, $4)
               RETURNING id, name, description, resource, action, created_at"#,
            name,
            description,
            resource,
            action
        )
        .fetch_one(db)
        .await?;
        Ok(perm)
    }

    pub async fn find_by_id(db: &PgPool, id: Uuid) -> AppResult<Option<Permission>> {
        let perm = sqlx::query_as!(
            Permission,
            "SELECT id, name, description, resource, action, created_at FROM permissions WHERE id = $1",
            id
        )
        .fetch_optional(db)
        .await?;
        Ok(perm)
    }

    pub async fn list(db: &PgPool) -> AppResult<Vec<Permission>> {
        let perms = sqlx::query_as!(
            Permission,
            "SELECT id, name, description, resource, action, created_at FROM permissions ORDER BY resource, action"
        )
        .fetch_all(db)
        .await?;
        Ok(perms)
    }

    /// Core authorization check: does user have permission in org via any of their roles?
    pub async fn user_has_permission(
        db: &PgPool,
        user_id: Uuid,
        organization_id: Uuid,
        permission_name: &str,
    ) -> AppResult<bool> {
        let result = sqlx::query_scalar!(
            r#"SELECT EXISTS (
               SELECT 1
               FROM memberships m
               JOIN member_roles mr ON mr.membership_id = m.id
               JOIN role_permissions rp ON rp.role_id = mr.role_id
               JOIN permissions p ON p.id = rp.permission_id
               WHERE m.user_id = $1
                 AND m.organization_id = $2
                 AND p.name = $3
            ) AS "exists!""#,
            user_id,
            organization_id,
            permission_name
        )
        .fetch_one(db)
        .await?;
        Ok(result)
    }

    /// Returns all permissions a user holds in an org (for JWT/claims inspection)
    pub async fn get_user_permissions_in_org(
        db: &PgPool,
        user_id: Uuid,
        organization_id: Uuid,
    ) -> AppResult<Vec<Permission>> {
        let perms = sqlx::query_as!(
            Permission,
            r#"SELECT DISTINCT p.id, p.name, p.description, p.resource, p.action, p.created_at
               FROM memberships m
               JOIN member_roles mr ON mr.membership_id = m.id
               JOIN role_permissions rp ON rp.role_id = mr.role_id
               JOIN permissions p ON p.id = rp.permission_id
               WHERE m.user_id = $1
                 AND m.organization_id = $2
               ORDER BY p.resource, p.action"#,
            user_id,
            organization_id
        )
        .fetch_all(db)
        .await?;
        Ok(perms)
    }
}
