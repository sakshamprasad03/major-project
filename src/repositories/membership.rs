use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    errors::AppResult,
    models::membership::{MemberRole, Membership, MembershipWithUser},
};

pub struct MembershipRepository;

impl MembershipRepository {
    pub async fn add_member(
        db: &PgPool,
        user_id: Uuid,
        organization_id: Uuid,
    ) -> AppResult<Membership> {
        let membership = sqlx::query_as!(
            Membership,
            r#"INSERT INTO memberships (user_id, organization_id)
               VALUES ($1, $2)
               RETURNING id, user_id, organization_id, created_at"#,
            user_id,
            organization_id
        )
        .fetch_one(db)
        .await?;
        Ok(membership)
    }

    pub async fn find(
        db: &PgPool,
        user_id: Uuid,
        organization_id: Uuid,
    ) -> AppResult<Option<Membership>> {
        let membership = sqlx::query_as!(
            Membership,
            r#"SELECT id, user_id, organization_id, created_at
               FROM memberships
               WHERE user_id = $1 AND organization_id = $2"#,
            user_id,
            organization_id
        )
        .fetch_optional(db)
        .await?;
        Ok(membership)
    }

    pub async fn list_members(
        db: &PgPool,
        organization_id: Uuid,
    ) -> AppResult<Vec<MembershipWithUser>> {
        // Returns members with their aggregated roles as a JSON array
        let members = sqlx::query_as!(
            MembershipWithUser,
            r#"SELECT
                 m.id            AS membership_id,
                 u.id            AS user_id,
                 u.email,
                 u.username,
                 u.first_name,
                 u.last_name,
                 m.created_at    AS joined_at,
                 COALESCE(
                   json_agg(
                     json_build_object('id', r.id, 'name', r.name)
                   ) FILTER (WHERE r.id IS NOT NULL),
                   '[]'::json
                 )               AS "roles!: serde_json::Value"
               FROM memberships m
               JOIN users u ON u.id = m.user_id
               LEFT JOIN member_roles mr ON mr.membership_id = m.id
               LEFT JOIN roles r ON r.id = mr.role_id
               WHERE m.organization_id = $1
               GROUP BY m.id, u.id
               ORDER BY m.created_at DESC"#,
            organization_id
        )
        .fetch_all(db)
        .await?;
        Ok(members)
    }

    pub async fn remove_member(
        db: &PgPool,
        user_id: Uuid,
        organization_id: Uuid,
    ) -> AppResult<bool> {
        let result = sqlx::query!(
            "DELETE FROM memberships WHERE user_id = $1 AND organization_id = $2",
            user_id,
            organization_id
        )
        .execute(db)
        .await?;
        Ok(result.rows_affected() > 0)
    }

    pub async fn assign_role(
        db: &PgPool,
        membership_id: Uuid,
        role_id: Uuid,
    ) -> AppResult<()> {
        sqlx::query!(
            r#"INSERT INTO member_roles (membership_id, role_id)
               VALUES ($1, $2)
               ON CONFLICT (membership_id, role_id) DO NOTHING"#,
            membership_id,
            role_id
        )
        .execute(db)
        .await?;
        Ok(())
    }

    pub async fn remove_role(
        db: &PgPool,
        membership_id: Uuid,
        role_id: Uuid,
    ) -> AppResult<bool> {
        let result = sqlx::query!(
            "DELETE FROM member_roles WHERE membership_id = $1 AND role_id = $2",
            membership_id,
            role_id
        )
        .execute(db)
        .await?;
        Ok(result.rows_affected() > 0)
    }

    pub async fn list_member_roles(
        db: &PgPool,
        membership_id: Uuid,
    ) -> AppResult<Vec<MemberRole>> {
        let roles = sqlx::query_as!(
            MemberRole,
            r#"SELECT mr.id as member_role_id, mr.membership_id, mr.role_id,
                      r.name as role_name, mr.assigned_at
               FROM member_roles mr
               JOIN roles r ON r.id = mr.role_id
               WHERE mr.membership_id = $1"#,
            membership_id
        )
        .fetch_all(db)
        .await?;
        Ok(roles)
    }
}
