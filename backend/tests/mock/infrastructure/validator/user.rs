use std::sync::{Arc, Mutex};

use backend::domain::{
    contracts::validator::UserValidator,
    models::{AppContext, ValidatorError},
};

#[derive(Clone, Default)]
pub struct MockUserValidator {
    name_error: Arc<Mutex<Option<ValidatorError>>>,
    bio_error: Arc<Mutex<Option<ValidatorError>>>,
}

impl MockUserValidator {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn fail_name(&self, error: ValidatorError) -> &Self {
        *self.name_error.lock().unwrap() = Some(error);
        self
    }

    pub fn fail_bio(&self, error: ValidatorError) -> &Self {
        *self.bio_error.lock().unwrap() = Some(error);
        self
    }
}

impl UserValidator for MockUserValidator {
    fn name(&self, _context: &AppContext, _value: &str) -> Result<(), ValidatorError> {
        match *self.name_error.lock().unwrap() {
            Some(error) => Err(error),
            None => Ok(()),
        }
    }

    fn bio(&self, _context: &AppContext, _value: &str) -> Result<(), ValidatorError> {
        match *self.bio_error.lock().unwrap() {
            Some(error) => Err(error),
            None => Ok(()),
        }
    }
}
