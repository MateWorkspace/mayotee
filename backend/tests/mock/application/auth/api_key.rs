use backend::domain::{
    models::{AccessClaims, AppContext, RepositoryError, UsecaseError},
    usecases::{UsecaseFuture, auth::ApiKeyAuth},
};
use std::sync::{Arc, Mutex};

#[derive(Default)]
struct State {
    result: Option<Result<AccessClaims, UsecaseError>>,
    calls: Vec<String>,
}
#[derive(Clone, Default)]
pub struct MockApiKeyAuth {
    state: Arc<Mutex<State>>,
}
impl MockApiKeyAuth {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn result(&self, value: Result<AccessClaims, UsecaseError>) -> &Self {
        self.state.lock().unwrap().result = Some(value);
        self
    }
    pub fn calls(&self) -> Vec<String> {
        self.state.lock().unwrap().calls.clone()
    }
}
impl ApiKeyAuth for MockApiKeyAuth {
    fn validate_api_key<'a>(
        &'a self,
        _context: &'a AppContext,
        raw_key: &'a str,
    ) -> UsecaseFuture<'a, AccessClaims> {
        let raw = raw_key.to_owned();
        let result = {
            let mut s = self.state.lock().unwrap();
            s.calls.push(raw);
            s.result.take()
        };
        Box::pin(async move {
            result.unwrap_or(Err(UsecaseError::Repository(
                RepositoryError::Unimplemented,
            )))
        })
    }
}
