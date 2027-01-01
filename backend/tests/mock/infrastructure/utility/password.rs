use std::sync::{Arc, Mutex};

use backend::domain::{contracts::utility::Password, models::PasswordError};

#[derive(Clone)]
pub struct MockPassword {
    hash: Arc<Mutex<Option<Result<String, PasswordError>>>>,
    compare: Arc<Mutex<Option<Result<(), PasswordError>>>>,
    calls: Arc<Mutex<Vec<(String, String)>>>,
}

impl Default for MockPassword {
    fn default() -> Self {
        Self {
            hash: Arc::new(Mutex::new(None)),
            compare: Arc::new(Mutex::new(None)),
            calls: Arc::new(Mutex::new(Vec::new())),
        }
    }
}

impl MockPassword {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn hash_result(&self, value: Result<String, PasswordError>) -> &Self {
        *self.hash.lock().unwrap() = Some(value);
        self
    }

    pub fn compare_result(&self, value: Result<(), PasswordError>) -> &Self {
        *self.compare.lock().unwrap() = Some(value);
        self
    }

    pub fn calls(&self) -> Vec<(String, String)> {
        self.calls.lock().unwrap().clone()
    }
}

impl Password for MockPassword {
    fn hash(&self, password: &str) -> Result<String, PasswordError> {
        self.calls
            .lock()
            .unwrap()
            .push(("hash".into(), password.into()));
        self.hash
            .lock()
            .unwrap()
            .take()
            .unwrap_or_else(|| Ok("hashed-password".into()))
    }

    fn compare(&self, stored_hash: &str, password: &str) -> Result<(), PasswordError> {
        self.calls
            .lock()
            .unwrap()
            .push((format!("compare:{stored_hash}"), password.into()));
        self.compare.lock().unwrap().take().unwrap_or(Ok(()))
    }
}
