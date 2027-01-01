use crate::domain::models::{AppContext, ValidatorError};

pub trait EmailVerificationValidator: Send + Sync {
    fn otp(&self, context: &AppContext, value: &str) -> Result<(), ValidatorError>;
}
