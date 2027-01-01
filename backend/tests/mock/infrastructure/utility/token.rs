use std::sync::{Arc, Mutex};

use backend::domain::{
    contracts::utility::Token,
    models::{AccessClaims, RefreshClaims, TokenError},
};

#[derive(Clone)]
pub struct MockToken {
    generate_access: Arc<Mutex<Option<Result<String, TokenError>>>>,
    validate_access: Arc<Mutex<Option<Result<AccessClaims, TokenError>>>>,
    generate_refresh: Arc<Mutex<Option<Result<String, TokenError>>>>,
    validate_refresh: Arc<Mutex<Option<Result<RefreshClaims, TokenError>>>>,
    calls: Arc<Mutex<Vec<String>>>,
}

impl Default for MockToken {
    fn default() -> Self {
        Self {
            generate_access: Arc::new(Mutex::new(None)),
            validate_access: Arc::new(Mutex::new(None)),
            generate_refresh: Arc::new(Mutex::new(None)),
            validate_refresh: Arc::new(Mutex::new(None)),
            calls: Arc::new(Mutex::new(Vec::new())),
        }
    }
}

impl MockToken {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn generate_access_result(&self, value: Result<String, TokenError>) -> &Self {
        *self.generate_access.lock().unwrap() = Some(value);
        self
    }

    pub fn validate_access_result(&self, value: Result<AccessClaims, TokenError>) -> &Self {
        *self.validate_access.lock().unwrap() = Some(value);
        self
    }

    pub fn generate_refresh_result(&self, value: Result<String, TokenError>) -> &Self {
        *self.generate_refresh.lock().unwrap() = Some(value);
        self
    }

    pub fn validate_refresh_result(&self, value: Result<RefreshClaims, TokenError>) -> &Self {
        *self.validate_refresh.lock().unwrap() = Some(value);
        self
    }

    pub fn calls(&self) -> Vec<String> {
        self.calls.lock().unwrap().clone()
    }
}

impl Token for MockToken {
    fn generate_access(&self, _claims: &AccessClaims) -> Result<String, TokenError> {
        self.calls.lock().unwrap().push("generate_access".into());
        self.generate_access
            .lock()
            .unwrap()
            .take()
            .unwrap_or_else(|| Ok("access-token".into()))
    }

    fn validate_access(&self, _token: &str) -> Result<AccessClaims, TokenError> {
        self.calls.lock().unwrap().push("validate_access".into());
        self.validate_access
            .lock()
            .unwrap()
            .take()
            .unwrap_or(Err(TokenError::Invalid))
    }

    fn generate_refresh(&self, _claims: &RefreshClaims) -> Result<String, TokenError> {
        self.calls.lock().unwrap().push("generate_refresh".into());
        self.generate_refresh
            .lock()
            .unwrap()
            .take()
            .unwrap_or_else(|| Ok("refresh-token".into()))
    }

    fn validate_refresh(&self, _token: &str) -> Result<RefreshClaims, TokenError> {
        self.calls.lock().unwrap().push("validate_refresh".into());
        self.validate_refresh
            .lock()
            .unwrap()
            .take()
            .unwrap_or(Err(TokenError::Invalid))
    }
}
