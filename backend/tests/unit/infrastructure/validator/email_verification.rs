use crate::mock::infrastructure::utility::logger::MockLogger;
use crate::mock::support::fixtures::open_context;
use backend::domain::{contracts::validator::EmailVerificationValidator, models::ValidatorError};
use backend::infrastructure::validator::RegexEmailVerificationValidator;

#[test]
fn otp_must_be_exactly_six_ascii_digits() {
    let validator = RegexEmailVerificationValidator::new(std::sync::Arc::new(MockLogger::new()));
    let context = open_context();
    assert!(validator.otp(&context, "012345").is_ok());
    assert_eq!(
        validator.otp(&context, "12345"),
        Err(ValidatorError::EmailOtpFormatInvalid)
    );
    assert_eq!(
        validator.otp(&context, "12345a"),
        Err(ValidatorError::EmailOtpFormatInvalid)
    );
    assert_eq!(
        validator.otp(&context, "١٢٣٤٥٦"),
        Err(ValidatorError::EmailOtpFormatInvalid)
    );
}
