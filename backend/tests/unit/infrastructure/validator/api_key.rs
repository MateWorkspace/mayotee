use crate::mock::infrastructure::utility::logger::MockLogger;
use crate::mock::support::fixtures::open_context;
use backend::domain::{contracts::validator::ApiKeyValidator, models::ValidatorError};
use backend::infrastructure::validator::RegexApiKeyValidator;

#[test]
fn api_key_fields_enforce_limits() {
    let logger = MockLogger::new();
    let validator = RegexApiKeyValidator::new(std::sync::Arc::new(logger.clone()));
    let context = open_context();
    assert_eq!(
        validator.name(&context, "  "),
        Err(ValidatorError::ApiKeyNameTooShort)
    );
    assert_eq!(
        validator.name(&context, &"a".repeat(101)),
        Err(ValidatorError::ApiKeyNameTooLong)
    );
    assert_eq!(
        validator.description(&context, &"a".repeat(501)),
        Err(ValidatorError::ApiKeyDescriptionTooLong)
    );
    assert!(validator.name(&context, "production").is_ok());
    assert!(logger.has(
        backend::domain::models::logger::Level::Error,
        "validator/api_key/name"
    ));
}
