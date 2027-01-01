use std::sync::{Arc, Mutex};

use backend::domain::{
    contracts::validator::ApiKeyValidator,
    models::{AppContext, ValidatorError},
};

#[derive(Clone, Default)]
pub struct MockApiKeyValidator {
    name_error: Arc<Mutex<Option<ValidatorError>>>,
    description_error: Arc<Mutex<Option<ValidatorError>>>,
}

impl MockApiKeyValidator {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn fail_name(&self, error: ValidatorError) -> &Self {
        *self.name_error.lock().unwrap() = Some(error);
        self
    }

    pub fn fail_description(&self, error: ValidatorError) -> &Self {
        *self.description_error.lock().unwrap() = Some(error);
        self
    }
}

impl ApiKeyValidator for MockApiKeyValidator {
    fn name(&self, _context: &AppContext, _value: &str) -> Result<(), ValidatorError> {
        match *self.name_error.lock().unwrap() {
            Some(error) => Err(error),
            None => Ok(()),
        }
    }

    fn description(&self, _context: &AppContext, _value: &str) -> Result<(), ValidatorError> {
        match *self.description_error.lock().unwrap() {
            Some(error) => Err(error),
            None => Ok(()),
        }
    }
}
