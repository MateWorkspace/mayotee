use backend::domain::{
    models::{AppContext, RepositoryError, UsecaseError, entity::Role},
    usecases::{
        PageSlice, UsecaseFuture,
        admin::role::{CreateRole, ListRoles, ManageRole, UpdateRole},
    },
};
use std::sync::{Arc, Mutex};
#[derive(Default)]
struct State {
    create: Option<Result<Role, UsecaseError>>,
    update: Option<Result<Role, UsecaseError>>,
    delete: Option<Result<(), UsecaseError>>,
    list: Option<Result<PageSlice<Role>, UsecaseError>>,
}
#[derive(Clone, Default)]
pub struct MockManageRole {
    state: Arc<Mutex<State>>,
}
impl MockManageRole {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn list_result(&self, value: Result<PageSlice<Role>, UsecaseError>) -> &Self {
        self.state.lock().unwrap().list = Some(value);
        self
    }

    pub fn create_result(&self, value: Result<Role, UsecaseError>) -> &Self {
        self.state.lock().unwrap().create = Some(value);
        self
    }

    pub fn delete_result(&self, value: Result<(), UsecaseError>) -> &Self {
        self.state.lock().unwrap().delete = Some(value);
        self
    }
}
impl ManageRole for MockManageRole {
    fn create_role<'a>(
        &'a self,
        _context: &'a AppContext,
        _input: CreateRole,
    ) -> UsecaseFuture<'a, Role> {
        let r = self.state.lock().unwrap().create.take();
        Box::pin(async move {
            r.unwrap_or(Err(UsecaseError::Repository(
                RepositoryError::Unimplemented,
            )))
        })
    }
    fn update_role<'a>(
        &'a self,
        _context: &'a AppContext,
        _input: UpdateRole,
    ) -> UsecaseFuture<'a, Role> {
        let r = self.state.lock().unwrap().update.take();
        Box::pin(async move {
            r.unwrap_or(Err(UsecaseError::Repository(
                RepositoryError::Unimplemented,
            )))
        })
    }
    fn delete_role<'a>(&'a self, _context: &'a AppContext, _id: i64) -> UsecaseFuture<'a, ()> {
        let r = self.state.lock().unwrap().delete.take();
        Box::pin(async move {
            r.unwrap_or(Err(UsecaseError::Repository(
                RepositoryError::Unimplemented,
            )))
        })
    }
    fn list_roles<'a>(
        &'a self,
        _context: &'a AppContext,
        _request: ListRoles,
    ) -> UsecaseFuture<'a, PageSlice<Role>> {
        let r = self.state.lock().unwrap().list.take();
        Box::pin(async move {
            r.unwrap_or(Err(UsecaseError::Repository(
                RepositoryError::Unimplemented,
            )))
        })
    }
}
