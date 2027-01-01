use crate::domain::models::AppContext;

use super::CacheFuture;

/// Caches the effective permission-slug list for one role.
///
/// The key is the role slug. Grant and revoke operations invalidate the whole
/// namespace because they carry a role id rather than a slug.
pub trait PermissionListCache: Send + Sync {
    fn get<'a>(
        &'a self,
        context: &'a AppContext,
        role_slug: &'a str,
    ) -> CacheFuture<'a, Option<Vec<String>>>;

    fn set<'a>(
        &'a self,
        context: &'a AppContext,
        role_slug: &'a str,
        permissions: &'a [String],
    ) -> CacheFuture<'a, ()>;

    /// Drop every cached role permission list after a grant or revocation.
    fn invalidate<'a>(&'a self, context: &'a AppContext) -> CacheFuture<'a, ()>;
}
