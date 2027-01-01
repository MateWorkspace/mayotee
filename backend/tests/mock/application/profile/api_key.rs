use backend::domain::{
    models::{AppContext, RepositoryError, UsecaseError, entity::ApiKey},
    usecases::{
        Page, PageSlice, UsecaseFuture,
        auth::api_key::IssuedApiKey,
        profile::api_key::{CreateOwnApiKey, ManageOwnApiKey},
    },
};
#[derive(Clone, Default)]
pub struct MockManageOwnApiKey;
impl MockManageOwnApiKey {
    pub fn new() -> Self {
        Self
    }
}
impl ManageOwnApiKey for MockManageOwnApiKey {
    fn list_own_api_keys<'a>(
        &'a self,
        _context: &'a AppContext,
        _page: Page,
    ) -> UsecaseFuture<'a, PageSlice<ApiKey>> {
        Box::pin(async { Err(UsecaseError::Repository(RepositoryError::Unimplemented)) })
    }
    fn create_own_api_key<'a>(
        &'a self,
        _context: &'a AppContext,
        _input: CreateOwnApiKey,
    ) -> UsecaseFuture<'a, IssuedApiKey> {
        Box::pin(async { Err(UsecaseError::Repository(RepositoryError::Unimplemented)) })
    }
    fn rotate_own_api_key<'a>(
        &'a self,
        _context: &'a AppContext,
        _id: i64,
    ) -> UsecaseFuture<'a, IssuedApiKey> {
        Box::pin(async { Err(UsecaseError::Repository(RepositoryError::Unimplemented)) })
    }
    fn set_own_api_key_active<'a>(
        &'a self,
        _context: &'a AppContext,
        _id: i64,
        _is_active: bool,
    ) -> UsecaseFuture<'a, ApiKey> {
        Box::pin(async { Err(UsecaseError::Repository(RepositoryError::Unimplemented)) })
    }
    fn delete_own_api_key<'a>(
        &'a self,
        _context: &'a AppContext,
        _id: i64,
    ) -> UsecaseFuture<'a, ()> {
        Box::pin(async { Err(UsecaseError::Repository(RepositoryError::Unimplemented)) })
    }
}
