use backend::domain::{
    models::{AppContext, RepositoryError, UsecaseError},
    usecases::{
        UsecaseFuture,
        auth::{
            PasswordReset, PasswordResetChallenge,
            password_reset::{
                CompletePasswordReset, RequestPasswordReset, ResendPasswordReset,
                VerifyPasswordReset,
            },
        },
    },
};
use std::sync::{Arc, Mutex};

#[derive(Default)]
struct State {
    request: Option<Result<PasswordResetChallenge, UsecaseError>>,
    resend: Option<Result<PasswordResetChallenge, UsecaseError>>,
    verify: Option<Result<(), UsecaseError>>,
    complete: Option<Result<(), UsecaseError>>,
}
#[derive(Clone, Default)]
pub struct MockPasswordReset {
    state: Arc<Mutex<State>>,
}
impl MockPasswordReset {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn request_result(&self, value: Result<PasswordResetChallenge, UsecaseError>) -> &Self {
        self.state.lock().unwrap().request = Some(value);
        self
    }
    pub fn resend_result(&self, value: Result<PasswordResetChallenge, UsecaseError>) -> &Self {
        self.state.lock().unwrap().resend = Some(value);
        self
    }
    pub fn verify_result(&self, value: Result<(), UsecaseError>) -> &Self {
        self.state.lock().unwrap().verify = Some(value);
        self
    }
    pub fn complete_result(&self, value: Result<(), UsecaseError>) -> &Self {
        self.state.lock().unwrap().complete = Some(value);
        self
    }
}
impl PasswordReset for MockPasswordReset {
    fn request_reset<'a>(
        &'a self,
        _context: &'a AppContext,
        _input: RequestPasswordReset,
    ) -> UsecaseFuture<'a, PasswordResetChallenge> {
        let result = self.state.lock().unwrap().request.take();
        Box::pin(async move {
            result.unwrap_or(Err(UsecaseError::Repository(
                RepositoryError::Unimplemented,
            )))
        })
    }
    fn resend_reset<'a>(
        &'a self,
        _context: &'a AppContext,
        _input: ResendPasswordReset,
    ) -> UsecaseFuture<'a, PasswordResetChallenge> {
        let result = self.state.lock().unwrap().resend.take();
        Box::pin(async move {
            result.unwrap_or(Err(UsecaseError::Repository(
                RepositoryError::Unimplemented,
            )))
        })
    }
    fn verify_reset<'a>(
        &'a self,
        _context: &'a AppContext,
        _input: VerifyPasswordReset,
    ) -> UsecaseFuture<'a, ()> {
        let result = self.state.lock().unwrap().verify.take();
        Box::pin(async move {
            result.unwrap_or(Err(UsecaseError::Repository(
                RepositoryError::Unimplemented,
            )))
        })
    }
    fn complete_reset<'a>(
        &'a self,
        _context: &'a AppContext,
        _input: CompletePasswordReset,
    ) -> UsecaseFuture<'a, ()> {
        let result = self.state.lock().unwrap().complete.take();
        Box::pin(async move {
            result.unwrap_or(Err(UsecaseError::Repository(
                RepositoryError::Unimplemented,
            )))
        })
    }
}
