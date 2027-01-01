use backend::domain::{
    models::{AppContext, RepositoryError, UsecaseError, entity::Permission},
    usecases::{
        PageSlice, UsecaseFuture,
        admin::permission::{ListPermissions, ManagePermission, PermissionGroup},
    },
};
#[derive(Clone, Default)]
pub struct MockManagePermission;
impl MockManagePermission {
    pub fn new() -> Self {
        Self
    }
}
impl ManagePermission for MockManagePermission {
    fn list_permissions<'a>(
        &'a self,
        _context: &'a AppContext,
        _request: ListPermissions,
    ) -> UsecaseFuture<'a, PageSlice<Permission>> {
        Box::pin(async { Err(UsecaseError::Repository(RepositoryError::Unimplemented)) })
    }
    fn list_grouped_permissions<'a>(
        &'a self,
        _context: &'a AppContext,
    ) -> UsecaseFuture<'a, Vec<PermissionGroup>> {
        Box::pin(async { Err(UsecaseError::Repository(RepositoryError::Unimplemented)) })
    }
}
