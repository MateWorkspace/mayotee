use std::sync::Arc;

use crate::domain::{
    contracts::{utility::Logger, validator::EmailVerificationValidator},
    models::{AppContext, ValidatorError},
};

use super::shared::reject;

pub struct RegexEmailVerificationValidator {
    logger: Arc<dyn Logger>,
}

impl RegexEmailVerificationValidator {
    pub fn new(logger: Arc<dyn Logger>) -> Self {
        Self { logger }
    }
}

impl EmailVerificationValidator for RegexEmailVerificationValidator {
    fn otp(&self, context: &AppContext, value: &str) -> Result<(), ValidatorError> {
        let valid = value.len() == 6 && value.bytes().all(|byte| byte.is_ascii_digit());
        if valid {
            return Ok(());
        }

        reject(
            self.logger.as_ref(),
            context,
            "validator/email_verification/otp",
            ValidatorError::EmailOtpFormatInvalid,
        )
    }
}
