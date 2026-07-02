use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    errors::{AppError, AppResult},
    models::permission::{PermissionCheck, PermissionCheckResult},
    repositories::permission::PermissionRepository,
};

/// The central authorization engine.
///
/// Call `has_permission` anywhere in the application to gate access.
/// The evaluation path is:
///   User → Membership → MemberRoles → RolePermissions → Permission.name
pub struct AuthorizationService;

impl AuthorizationService {
    /// Returns Ok(()) if the user has the permission, Err(Forbidden) otherwise.
    pub async fn require_permission(
        db: &PgPool,
        user_id: Uuid,
        organization_id: Uuid,
        permission: &str,
    ) -> AppResult<()> {
        let allowed =
            PermissionRepository::user_has_permission(db, user_id, organization_id, permission)
                .await?;

        if allowed {
            Ok(())
        } else {
            Err(AppError::Forbidden(format!(
                "You do not have the '{}' permission in this organization",
                permission
            )))
        }
    }

    /// Returns a result struct (for the check endpoint).
    pub async fn check_permission(
        db: &PgPool,
        check: PermissionCheck,
    ) -> AppResult<PermissionCheckResult> {
        let allowed = PermissionRepository::user_has_permission(
            db,
            check.user_id,
            check.organization_id,
            &check.permission,
        )
        .await?;

        Ok(PermissionCheckResult {
            allowed,
            user_id: check.user_id,
            organization_id: check.organization_id,
            permission: check.permission,
        })
    }

    /// Verify that a user is a member of an organization at all.
    pub async fn require_membership(
        db: &PgPool,
        user_id: Uuid,
        organization_id: Uuid,
    ) -> AppResult<()> {
        let exists = sqlx::query_scalar!(
            r#"SELECT EXISTS(
               SELECT 1 FROM memberships
               WHERE user_id = $1 AND organization_id = $2
            ) AS "exists!""#,
            user_id,
            organization_id
        )
        .fetch_one(db)
        .await?;

        if exists {
            Ok(())
        } else {
            Err(AppError::Forbidden(
                "You are not a member of this organization".to_string(),
            ))
        }
    }

    /// Verify user is the owner of the organization.
    pub async fn require_owner(
        db: &PgPool,
        user_id: Uuid,
        organization_id: Uuid,
    ) -> AppResult<()> {
        let is_owner = sqlx::query_scalar!(
            r#"SELECT EXISTS(
               SELECT 1 FROM organizations
               WHERE id = $1 AND owner_id = $2
            ) AS "exists!""#,
            organization_id,
            user_id
        )
        .fetch_one(db)
        .await?;

        if is_owner {
            Ok(())
        } else {
            Err(AppError::Forbidden("Only the organization owner can perform this action".to_string()))
        }
    }
}
