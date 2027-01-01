use backend::domain::{
    models::{AppContext, RepositoryError, UsecaseError},
    usecases::{
        UsecaseFuture,
        profile::account::{AccountDetail, ManageAccount, UpdateAccount},
    },
};
use std::sync::{Arc, Mutex};
#[derive(Default)]
struct State {
    get: Option<Result<AccountDetail, UsecaseError>>,
    update: Option<Result<AccountDetail, UsecaseError>>,
}
#[derive(Clone, Default)]
pub struct MockManageAccount {
    state: Arc<Mutex<State>>,
}
impl MockManageAccount {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn get_result(&self, value: Result<AccountDetail, UsecaseError>) -> &Self {
        self.state.lock().unwrap().get = Some(value);
        self
    }
}
impl ManageAccount for MockManageAccount {
    fn get_account<'a>(&'a self, _context: &'a AppContext) -> UsecaseFuture<'a, AccountDetail> {
        let r = self.state.lock().unwrap().get.take();
        Box::pin(async move {
            r.unwrap_or(Err(UsecaseError::Repository(
                RepositoryError::Unimplemented,
            )))
        })
    }
    fn update_account<'a>(
        &'a self,
        _context: &'a AppContext,
        _input: UpdateAccount,
    ) -> UsecaseFuture<'a, AccountDetail> {
        let r = self.state.lock().unwrap().update.take();
        Box::pin(async move {
            r.unwrap_or(Err(UsecaseError::Repository(
                RepositoryError::Unimplemented,
            )))
        })
    }
}
