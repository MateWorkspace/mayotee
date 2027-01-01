use crate::domain::models::AppContext;

use super::super::UsecaseFuture;

/// Administrative operations for role-to-permission grants.
pub trait ManageRolePermission: Send + Sync {
    fn get_role_permissions<'a>(
        &'a self,
        context: &'a AppContext,
        id: i64,
    ) -> UsecaseFuture<'a, Vec<String>>;

    fn grant_permission<'a>(
        &'a self,
        context: &'a AppContext,
        input: GrantPermission,
    ) -> UsecaseFuture<'a, ()>;

    fn revoke_permission<'a>(
        &'a self,
        context: &'a AppContext,
        input: GrantPermission,
    ) -> UsecaseFuture<'a, ()>;
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct GrantPermission {
    pub role_id: i64,
    pub permission_id: i64,
}
