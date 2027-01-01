use crate::domain::models::{AppContext, Permission};

/// Checks whether the active request context holds a required permission set.
///
/// Every required permission must be present in `context.permissions`; there is no
/// role-name or actor bypass.
pub trait PermissionGuard: Send + Sync {
    fn check(&self, context: &AppContext, permissions: &[Permission]) -> bool;

    fn check_slugs(&self, context: &AppContext, required: &[&str]) -> bool;
}
