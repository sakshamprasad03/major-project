// Thin service shims — business logic lives here, repositories handle SQL.
// These exist so handlers never call repositories directly.
pub use crate::repositories::user::UserRepository as UserService;
