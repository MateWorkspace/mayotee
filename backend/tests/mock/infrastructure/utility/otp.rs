use std::sync::{Arc, Mutex};

use backend::domain::{
    contracts::utility::{GeneratedOtp, Otp},
    models::EmailVerificationError,
};

#[derive(Clone)]
pub struct MockOtp {
    generated: Arc<Mutex<Option<Result<GeneratedOtp, EmailVerificationError>>>>,
    hash: Arc<Mutex<Option<Result<String, EmailVerificationError>>>>,
    well_formed: Arc<Mutex<bool>>,
    calls: Arc<Mutex<Vec<String>>>,
}

impl Default for MockOtp {
    fn default() -> Self {
        Self {
            generated: Arc::new(Mutex::new(None)),
            hash: Arc::new(Mutex::new(None)),
            well_formed: Arc::new(Mutex::new(true)),
            calls: Arc::new(Mutex::new(Vec::new())),
        }
    }
}

impl MockOtp {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn generated(&self, value: Result<GeneratedOtp, EmailVerificationError>) -> &Self {
        *self.generated.lock().unwrap() = Some(value);
        self
    }

    pub fn hash_result(&self, value: Result<String, EmailVerificationError>) -> &Self {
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

impl Otp for MockOtp {
    fn generate(&self) -> Result<GeneratedOtp, EmailVerificationError> {
        self.record("generate");
        self.generated.lock().unwrap().take().unwrap_or_else(|| {
            Ok(GeneratedOtp {
                code: "123456".into(),
                hash: "otp-hash".into(),
                session_id: "session-1".into(),
            })
        })
    }

    fn hash(&self, code: &str) -> Result<String, EmailVerificationError> {
        self.record("hash");
        self.hash
            .lock()
            .unwrap()
            .take()
            .unwrap_or_else(|| Ok(format!("hash:{code}")))
    }

    fn is_well_formed(&self, _code: &str) -> bool {
        self.record("is_well_formed");
        *self.well_formed.lock().unwrap()
    }
}
