use std::{
    sync::{Arc, Mutex},
    time::Duration,
};

use backend::domain::{
    contracts::messaging::{EmailVerificationMailer, MessagingFuture},
    models::{AppContext, EmailVerificationError},
};

#[derive(Clone)]
pub struct MockEmailVerificationMailer {
    configured: Arc<Mutex<bool>>,
    result: Arc<Mutex<Option<Result<(), EmailVerificationError>>>>,
    calls: Arc<Mutex<Vec<(String, String, Duration)>>>,
}

impl Default for MockEmailVerificationMailer {
    fn default() -> Self {
        Self {
            configured: Arc::new(Mutex::new(false)),
            result: Arc::new(Mutex::new(None)),
            calls: Arc::new(Mutex::new(Vec::new())),
        }
    }
}

impl MockEmailVerificationMailer {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn configured(&self, value: bool) -> &Self {
        *self.configured.lock().unwrap() = value;
        self
    }

    pub fn send_result(&self, value: Result<(), EmailVerificationError>) -> &Self {
        *self.result.lock().unwrap() = Some(value);
        self
    }

    pub fn calls(&self) -> Vec<(String, String, Duration)> {
        self.calls.lock().unwrap().clone()
    }
}

impl EmailVerificationMailer for MockEmailVerificationMailer {
    fn is_configured(&self) -> bool {
        *self.configured.lock().unwrap()
    }

    fn send_code<'a>(
        &'a self,
        _context: &'a AppContext,
        to: &'a str,
        code: &'a str,
        expires_in: Duration,
    ) -> MessagingFuture<'a, ()> {
        let call = (to.to_owned(), code.to_owned(), expires_in);
        Box::pin(async move {
            self.calls.lock().unwrap().push(call);
            self.result.lock().unwrap().take().unwrap_or(Ok(()))
        })
    }
}
