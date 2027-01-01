use std::sync::{Arc, Mutex};

use backend::domain::{
    contracts::validator::EmailVerificationValidator,
    models::{AppContext, ValidatorError},
};

#[derive(Clone, Default)]
pub struct MockEmailVerificationValidator {
    otp_error: Arc<Mutex<Option<ValidatorError>>>,
}

impl MockEmailVerificationValidator {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn fail_otp(&self, error: ValidatorError) -> &Self {
        *self.otp_error.lock().unwrap() = Some(error);
        self
    }
}

impl EmailVerificationValidator for MockEmailVerificationValidator {
    fn otp(&self, _context: &AppContext, _value: &str) -> Result<(), ValidatorError> {
        match *self.otp_error.lock().unwrap() {
            Some(error) => Err(error),
            None => Ok(()),
        }
    }
}
