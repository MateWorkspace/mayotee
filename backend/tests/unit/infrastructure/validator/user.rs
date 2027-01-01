use crate::mock::infrastructure::utility::logger::MockLogger;
use crate::mock::support::fixtures::open_context;
use backend::domain::{contracts::validator::UserValidator, models::ValidatorError};
use backend::infrastructure::validator::RegexUserValidator;

#[test]
fn user_name_and_bio_limits_are_enforced() {
    let validator = RegexUserValidator::new(std::sync::Arc::new(MockLogger::new()));
    let context = open_context();
    assert_eq!(
        validator.name(&context, "ab"),
        Err(ValidatorError::UserNameTooShort)
    );
    assert_eq!(
        validator.name(&context, &"a".repeat(101)),
        Err(ValidatorError::UserNameTooLong)
    );
    assert!(validator.name(&context, "Ada").is_ok());
    assert_eq!(
        validator.bio(&context, &"a".repeat(1001)),
        Err(ValidatorError::UserBioTooLong)
    );
    assert!(validator.bio(&context, &"a".repeat(1000)).is_ok());
}
