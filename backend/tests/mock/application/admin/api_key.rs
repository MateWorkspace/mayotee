use backend::domain::{
    models::{AppContext, RepositoryError, UsecaseError, entity::ApiKey},
    usecases::{
        PageSlice, UsecaseFuture,
        admin::api_key::{
            CreateApiKey, ListApiKeys, ListUserApiKeys, ManageApiKey, SetApiKeyActive,
        },
        auth::api_key::IssuedApiKey,
    },
};
use std::sync::{Arc, Mutex};

#[derive(Default)]
struct State {
    list_api_keys: Option<Result<PageSlice<ApiKey>, UsecaseError>>,
    list_user_api_keys: Option<Result<PageSlice<ApiKey>, UsecaseError>>,
    create_api_key: Option<Result<IssuedApiKey, UsecaseError>>,
    rotate_api_key: Option<Result<IssuedApiKey, UsecaseError>>,
    set_api_key_active: Option<Result<ApiKey, UsecaseError>>,
    delete_api_key: Option<Result<(), UsecaseError>>,
    calls: Vec<String>,
}
#[derive(Clone, Default)]
pub struct MockManageApiKey {
    state: Arc<Mutex<State>>,
}
impl MockManageApiKey {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn list_result(&self, value: Result<PageSlice<ApiKey>, UsecaseError>) -> &Self {
        self.state.lock().unwrap().list_api_keys = Some(value);
        self
    }
    pub fn create_result(&self, value: Result<IssuedApiKey, UsecaseError>) -> &Self {
        self.state.lock().unwrap().create_api_key = Some(value);
        self
    }
    pub fn rotate_result(&self, value: Result<IssuedApiKey, UsecaseError>) -> &Self {
        self.state.lock().unwrap().rotate_api_key = Some(value);
        self
    }
    pub fn set_active_result(&self, value: Result<ApiKey, UsecaseError>) -> &Self {
        self.state.lock().unwrap().set_api_key_active = Some(value);
        self
    }
    pub fn delete_result(&self, value: Result<(), UsecaseError>) -> &Self {
        self.state.lock().unwrap().delete_api_key = Some(value);
        self
    }
    pub fn calls(&self) -> Vec<String> {
        self.state.lock().unwrap().calls.clone()
    }
}
impl ManageApiKey for MockManageApiKey {
    fn list_api_keys<'a>(
        &'a self,
        _context: &'a AppContext,
        _input: ListApiKeys,
    ) -> UsecaseFuture<'a, PageSlice<ApiKey>> {
        let result = {
            let mut s = self.state.lock().unwrap();
            s.calls.push("list_api_keys".into());
            s.list_api_keys.take()
        };
        Box::pin(async move {
            result.unwrap_or(Err(UsecaseError::Repository(
                RepositoryError::Unimplemented,
            )))
        })
    }
    fn list_user_api_keys<'a>(
        &'a self,
        _context: &'a AppContext,
        _input: ListUserApiKeys,
    ) -> UsecaseFuture<'a, PageSlice<ApiKey>> {
        let result = {
            let mut s = self.state.lock().unwrap();
            s.calls.push("list_user_api_keys".into());
            s.list_user_api_keys.take()
        };
        Box::pin(async move {
            result.unwrap_or(Err(UsecaseError::Repository(
                RepositoryError::Unimplemented,
            )))
        })
    }
    fn create_api_key<'a>(
        &'a self,
        _context: &'a AppContext,
        _input: CreateApiKey,
    ) -> UsecaseFuture<'a, IssuedApiKey> {
        let result = {
            let mut s = self.state.lock().unwrap();
            s.calls.push("create_api_key".into());
            s.create_api_key.take()
        };
        Box::pin(async move {
            result.unwrap_or(Err(UsecaseError::Repository(
                RepositoryError::Unimplemented,
            )))
        })
    }
    fn rotate_api_key<'a>(
        &'a self,
        _context: &'a AppContext,
        _id: i64,
    ) -> UsecaseFuture<'a, IssuedApiKey> {
        let result = {
            let mut s = self.state.lock().unwrap();
            s.calls.push("rotate_api_key".into());
            s.rotate_api_key.take()
        };
        Box::pin(async move {
            result.unwrap_or(Err(UsecaseError::Repository(
                RepositoryError::Unimplemented,
            )))
        })
    }
    fn set_api_key_active<'a>(
        &'a self,
        _context: &'a AppContext,
        _input: SetApiKeyActive,
    ) -> UsecaseFuture<'a, ApiKey> {
        let result = {
            let mut s = self.state.lock().unwrap();
            s.calls.push("set_api_key_active".into());
            s.set_api_key_active.take()
        };
        Box::pin(async move {
            result.unwrap_or(Err(UsecaseError::Repository(
                RepositoryError::Unimplemented,
            )))
        })
    }
    fn delete_api_key<'a>(&'a self, _context: &'a AppContext, _id: i64) -> UsecaseFuture<'a, ()> {
        let result = {
            let mut s = self.state.lock().unwrap();
            s.calls.push("delete_api_key".into());
            s.delete_api_key.take()
        };
        Box::pin(async move {
            result.unwrap_or(Err(UsecaseError::Repository(
                RepositoryError::Unimplemented,
            )))
        })
    }
}
