use std::sync::{Arc, Mutex};

use backend::domain::{
    contracts::validator::AuthValidator,
    models::{AppContext, ValidatorError},
};

#[derive(Clone, Default)]
pub struct MockAuthValidator {
    username_error: Arc<Mutex<Option<ValidatorError>>>,
    password_error: Arc<Mutex<Option<ValidatorError>>>,
}

impl MockAuthValidator {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn fail_username(&self, error: ValidatorError) -> &Self {
        *self.username_error.lock().unwrap() = Some(error);
        self
    }

    pub fn fail_password(&self, error: ValidatorError) -> &Self {
        *self.password_error.lock().unwrap() = Some(error);
        self
    }
}

impl AuthValidator for MockAuthValidator {
    fn username(&self, _context: &AppContext, _value: &str) -> Result<(), ValidatorError> {
        match *self.username_error.lock().unwrap() {
            Some(error) => Err(error),
            None => Ok(()),
        }
    }

    fn password(&self, _context: &AppContext, _value: &str) -> Result<(), ValidatorError> {
        match *self.password_error.lock().unwrap() {
            Some(error) => Err(error),
            None => Ok(()),
        }
    }
}
