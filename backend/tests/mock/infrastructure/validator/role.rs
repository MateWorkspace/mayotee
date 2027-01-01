use std::sync::{Arc, Mutex};

use backend::domain::{
    contracts::validator::RoleValidator,
    models::{AppContext, ValidatorError},
};

#[derive(Clone, Default)]
pub struct MockRoleValidator {
    slug_error: Arc<Mutex<Option<ValidatorError>>>,
    name_error: Arc<Mutex<Option<ValidatorError>>>,
    description_error: Arc<Mutex<Option<ValidatorError>>>,
}

impl MockRoleValidator {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn fail_slug(&self, error: ValidatorError) -> &Self {
        *self.slug_error.lock().unwrap() = Some(error);
        self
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

impl RoleValidator for MockRoleValidator {
    fn slug(&self, _context: &AppContext, _value: &str) -> Result<(), ValidatorError> {
        match *self.slug_error.lock().unwrap() {
            Some(error) => Err(error),
            None => Ok(()),
        }
    }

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
