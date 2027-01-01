use backend::domain::{
    models::{AppContext, RepositoryError, UsecaseError},
    usecases::{
        UsecaseFuture,
        admin::role_permission::{GrantPermission, ManageRolePermission},
    },
};
#[derive(Clone, Default)]
pub struct MockManageRolePermission;
impl MockManageRolePermission {
    pub fn new() -> Self {
        Self
    }
}
impl ManageRolePermission for MockManageRolePermission {
    fn get_role_permissions<'a>(
        &'a self,
        _context: &'a AppContext,
        _id: i64,
    ) -> UsecaseFuture<'a, Vec<String>> {
        Box::pin(async { Err(UsecaseError::Repository(RepositoryError::Unimplemented)) })
    }
    fn grant_permission<'a>(
        &'a self,
        _context: &'a AppContext,
        _input: GrantPermission,
    ) -> UsecaseFuture<'a, ()> {
        Box::pin(async { Err(UsecaseError::Repository(RepositoryError::Unimplemented)) })
    }
    fn revoke_permission<'a>(
        &'a self,
        _context: &'a AppContext,
        _input: GrantPermission,
    ) -> UsecaseFuture<'a, ()> {
        Box::pin(async { Err(UsecaseError::Repository(RepositoryError::Unimplemented)) })
    }
}
