use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    errors::{AppError, AppResult},
    models::organization::{CreateOrganizationRequest, Organization, PaginatedOrganizations, UpdateOrganizationRequest},
    repositories::{membership::MembershipRepository, organization::OrganizationRepository},
};

pub struct OrganizationService;

impl OrganizationService {
    pub async fn create(
        db: &PgPool,
        req: CreateOrganizationRequest,
        owner_id: Uuid,
    ) -> AppResult<Organization> {
        let slug = req.slug.unwrap_or_else(|| slugify(&req.name));

        if OrganizationRepository::slug_exists(db, &slug).await? {
            return Err(AppError::Conflict(format!(
                "An organization with slug '{}' already exists",
                slug
            )));
        }

        let org = OrganizationRepository::create(
            db,
            &req.name,
            &slug,
            req.description.as_deref(),
            owner_id,
        )
        .await?;

        // Auto-enroll the creator as a member
        MembershipRepository::add_member(db, owner_id, org.id).await?;

        // Create default system roles
        Self::create_default_roles(db, org.id).await?;

        Ok(org)
    }

    pub async fn list(
        db: &PgPool,
        page: u32,
        per_page: u32,
        search: Option<&str>,
    ) -> AppResult<PaginatedOrganizations> {
        OrganizationRepository::list(db, page, per_page, search).await
    }

    pub async fn get(db: &PgPool, id: Uuid) -> AppResult<Organization> {
        OrganizationRepository::find_by_id(db, id)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("Organization {} not found", id)))
    }

    pub async fn update(
        db: &PgPool,
        id: Uuid,
        req: UpdateOrganizationRequest,
    ) -> AppResult<Organization> {
        OrganizationRepository::update(db, id, req.name.as_deref(), None).await
    }

    /// Seed an organization with standard system roles.
    async fn create_default_roles(db: &PgPool, org_id: Uuid) -> AppResult<()> {
        for (name, desc) in [
            ("Owner", "Full access to everything"),
            ("Admin", "Manage members and roles"),
            ("Member", "Read-only access"),
        ] {
            // Mark as system so they can't be deleted by users
            sqlx::query!(
                r#"INSERT INTO roles (organization_id, name, description, is_system)
                   VALUES ($1, $2, $3, TRUE)
                   ON CONFLICT (organization_id, LOWER(name)) DO NOTHING"#,
                org_id,
                name,
                desc
            )
            .execute(db)
            .await?;
        }
        Ok(())
    }
}

fn slugify(name: &str) -> String {
    name.to_lowercase()
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '-' })
        .collect::<String>()
        .split('-')
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}
