use std::sync::{Arc, Mutex};

use backend::domain::{
    contracts::utility::{ApiKey, GeneratedApiKey},
    models::ApiKeyError,
};

#[derive(Clone)]
pub struct MockApiKey {
    generated: Arc<Mutex<Option<Result<GeneratedApiKey, ApiKeyError>>>>,
    hash: Arc<Mutex<Option<Result<String, ApiKeyError>>>>,
    well_formed: Arc<Mutex<bool>>,
    calls: Arc<Mutex<Vec<String>>>,
}

impl Default for MockApiKey {
    fn default() -> Self {
        Self {
            generated: Arc::new(Mutex::new(None)),
            hash: Arc::new(Mutex::new(None)),
            well_formed: Arc::new(Mutex::new(true)),
            calls: Arc::new(Mutex::new(Vec::new())),
        }
    }
}

impl MockApiKey {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn generated(&self, value: Result<GeneratedApiKey, ApiKeyError>) -> &Self {
        *self.generated.lock().unwrap() = Some(value);
        self
    }

    pub fn hash_result(&self, value: Result<String, ApiKeyError>) -> &Self {
        *self.hash.lock().unwrap() = Some(value);
        self
    }

    pub fn well_formed(&self, value: bool) -> &Self {
        *self.well_formed.lock().unwrap() = value;
        self
    }

    pub fn calls(&self) -> Vec<String> {
        self.calls.lock().unwrap().clone()
    }

    fn record(&self, call: &str) {
        self.calls.lock().unwrap().push(call.to_owned());
    }
}

impl ApiKey for MockApiKey {
    fn generate(&self) -> Result<GeneratedApiKey, ApiKeyError> {
        self.record("generate");
        self.generated.lock().unwrap().take().unwrap_or_else(|| {
            Ok(GeneratedApiKey {
                raw: "may-raw-secret".into(),
                hash: "hash-new".into(),
                redacted: "may-raw…cret".into(),
            })
        })
    }

    fn hash(&self, raw: &str) -> Result<String, ApiKeyError> {
        self.record("hash");
        self.hash
            .lock()
            .unwrap()
            .take()
            .unwrap_or_else(|| Ok(format!("hash:{raw}")))
    }

    fn is_well_formed(&self, _raw: &str) -> bool {
        self.record("is_well_formed");
        *self.well_formed.lock().unwrap()
    }
}
