use crate::mock::infrastructure::utility::logger::MockLogger;
use crate::mock::support::fixtures::open_context;
use backend::domain::{contracts::validator::AuthValidator, models::ValidatorError};
use backend::infrastructure::validator::RegexAuthValidator;

fn validator() -> (RegexAuthValidator, MockLogger) {
    let logger = MockLogger::new();
    (
        RegexAuthValidator::new(std::sync::Arc::new(logger.clone())),
        logger,
    )
}

#[test]
fn username_checks_byte_length_and_charset() {
    let (validator, _) = validator();
    let context = open_context();
    assert_eq!(
        validator.username(&context, "ab"),
        Err(ValidatorError::UsernameTooShort)
    );
    assert_eq!(
        validator.username(&context, &"a".repeat(33)),
        Err(ValidatorError::UsernameTooLong)
    );
    assert_eq!(
        validator.username(&context, "ada lovelace"),
        Err(ValidatorError::UsernameInvalid)
    );
    assert!(validator.username(&context, "ada_lovelace-1").is_ok());
}

#[test]
fn password_requires_length_and_each_character_class() {
    let (validator, _) = validator();
    let context = open_context();
    assert_eq!(
        validator.password(&context, "Aa1!"),
        Err(ValidatorError::PasswordTooShort)
    );
    assert_eq!(
        validator.password(&context, &format!("Aa1!{}", "a".repeat(69))),
        Err(ValidatorError::PasswordTooLong)
    );
    assert_eq!(
        validator.password(&context, "aaaaaaaa1!"),
        Err(ValidatorError::PasswordMissingUppercase)
    );
    assert_eq!(
        validator.password(&context, "AAAAAAAA1!"),
        Err(ValidatorError::PasswordMissingLowercase)
    );
    assert_eq!(
        validator.password(&context, "Aaaaaaaa!"),
        Err(ValidatorError::PasswordMissingDigit)
    );
    assert_eq!(
        validator.password(&context, "Aaaaaaa1"),
        Err(ValidatorError::PasswordMissingSymbol)
    );
    assert!(validator.password(&context, "Aaaaaaa1!").is_ok());
}
