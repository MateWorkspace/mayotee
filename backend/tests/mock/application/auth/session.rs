use backend::domain::{
    models::{AccessClaims, AppContext, RepositoryError, UsecaseError},
    usecases::{
        UsecaseFuture,
        auth::session::{RefreshInput, Session, SessionSnapshot, SessionTokens, SignInInput},
    },
};
use std::{
    collections::VecDeque,
    sync::{Arc, Mutex},
};

#[derive(Default)]
struct State {
    sign_in: Option<Result<SessionTokens, UsecaseError>>,
    validate_access: Option<Result<AccessClaims, UsecaseError>>,
    refresh: Option<Result<SessionTokens, UsecaseError>>,
    whoami: VecDeque<Result<SessionSnapshot, UsecaseError>>,
    calls: Vec<String>,
}
#[derive(Clone, Default)]
pub struct MockSession {
    state: Arc<Mutex<State>>,
}
impl MockSession {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn sign_in_result(&self, value: Result<SessionTokens, UsecaseError>) -> &Self {
        self.state.lock().unwrap().sign_in = Some(value);
        self
    }
    pub fn validate_access_result(&self, value: Result<AccessClaims, UsecaseError>) -> &Self {
        self.state.lock().unwrap().validate_access = Some(value);
        self
    }
    pub fn refresh_result(&self, value: Result<SessionTokens, UsecaseError>) -> &Self {
        self.state.lock().unwrap().refresh = Some(value);
        self
    }
    pub fn whoami_result(&self, value: Result<SessionSnapshot, UsecaseError>) -> &Self {
        self.state.lock().unwrap().whoami.push_back(value);
        self
    }
    pub fn calls(&self) -> Vec<String> {
        self.state.lock().unwrap().calls.clone()
    }
}
impl Session for MockSession {
    fn sign_in<'a>(
        &'a self,
        _context: &'a AppContext,
        _input: SignInInput,
    ) -> UsecaseFuture<'a, SessionTokens> {
        let result = {
            let mut s = self.state.lock().unwrap();
            s.calls.push("sign_in".into());
            s.sign_in.take()
        };
        Box::pin(async move {
            result.unwrap_or(Err(UsecaseError::Repository(
                RepositoryError::Unimplemented,
            )))
        })
    }
    fn validate_access<'a>(
        &'a self,
        _context: &'a AppContext,
        access_token: &'a str,
    ) -> UsecaseFuture<'a, AccessClaims> {
        let token = access_token.to_owned();
        let result = {
            let mut s = self.state.lock().unwrap();
            s.calls.push(format!("validate_access:{token}"));
            s.validate_access.take()
        };
        Box::pin(async move {
            result.unwrap_or(Err(UsecaseError::Repository(
                RepositoryError::Unimplemented,
            )))
        })
    }
    fn refresh<'a>(
        &'a self,
        _context: &'a AppContext,
        _input: RefreshInput,
    ) -> UsecaseFuture<'a, SessionTokens> {
        let result = {
            let mut s = self.state.lock().unwrap();
            s.calls.push("refresh".into());
            s.refresh.take()
        };
        Box::pin(async move {
            result.unwrap_or(Err(UsecaseError::Repository(
                RepositoryError::Unimplemented,
            )))
        })
    }
    fn whoami<'a>(&'a self, _context: &'a AppContext) -> UsecaseFuture<'a, SessionSnapshot> {
        let result = {
            let mut s = self.state.lock().unwrap();
            s.calls.push("whoami".into());
            s.whoami.pop_front()
        };
        Box::pin(async move {
            result.unwrap_or(Err(UsecaseError::Repository(
                RepositoryError::Unimplemented,
            )))
        })
    }
}
