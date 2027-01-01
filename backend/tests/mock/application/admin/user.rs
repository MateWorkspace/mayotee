use backend::domain::{
    contracts::repository::user::UserView,
    models::{AppContext, RepositoryError, UsecaseError, entity::User},
    usecases::{
        PageSlice, UsecaseFuture,
        admin::user::{CreateUser, ListUsers, ManageUser, UpdateUser},
    },
};
use std::sync::{Arc, Mutex};
#[derive(Default)]
struct State {
    list: Option<Result<PageSlice<UserView>, UsecaseError>>,
    get: Option<Result<UserView, UsecaseError>>,
}
#[derive(Clone, Default)]
pub struct MockManageUser {
    state: Arc<Mutex<State>>,
}
impl MockManageUser {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn list_result(&self, value: Result<PageSlice<UserView>, UsecaseError>) -> &Self {
        self.state.lock().unwrap().list = Some(value);
        self
    }
    pub fn get_result(&self, value: Result<UserView, UsecaseError>) -> &Self {
        self.state.lock().unwrap().get = Some(value);
        self
    }
}
impl ManageUser for MockManageUser {
    fn create_user<'a>(
        &'a self,
        _context: &'a AppContext,
        _input: CreateUser,
    ) -> UsecaseFuture<'a, User> {
        Box::pin(async { Err(UsecaseError::Repository(RepositoryError::Unimplemented)) })
    }
    fn update_user<'a>(
        &'a self,
        _context: &'a AppContext,
        _input: UpdateUser,
    ) -> UsecaseFuture<'a, User> {
        Box::pin(async { Err(UsecaseError::Repository(RepositoryError::Unimplemented)) })
    }
    fn delete_user<'a>(&'a self, _context: &'a AppContext, _id: i64) -> UsecaseFuture<'a, ()> {
        Box::pin(async { Err(UsecaseError::Repository(RepositoryError::Unimplemented)) })
    }
    fn reset_password<'a>(
        &'a self,
        _context: &'a AppContext,
        _id: i64,
        _new_password: String,
    ) -> UsecaseFuture<'a, ()> {
        Box::pin(async { Err(UsecaseError::Repository(RepositoryError::Unimplemented)) })
    }
    fn list_users<'a>(
        &'a self,
        _context: &'a AppContext,
        _request: ListUsers,
    ) -> UsecaseFuture<'a, PageSlice<UserView>> {
        let r = self.state.lock().unwrap().list.take();
        Box::pin(async move {
            r.unwrap_or(Err(UsecaseError::Repository(
                RepositoryError::Unimplemented,
            )))
        })
    }
    fn get_user<'a>(&'a self, _context: &'a AppContext, _id: i64) -> UsecaseFuture<'a, UserView> {
        let r = self.state.lock().unwrap().get.take();
        Box::pin(async move {
            r.unwrap_or(Err(UsecaseError::Repository(
                RepositoryError::Unimplemented,
            )))
        })
    }
}
