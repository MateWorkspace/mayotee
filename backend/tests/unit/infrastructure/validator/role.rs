use crate::mock::infrastructure::utility::logger::MockLogger;
use crate::mock::support::fixtures::open_context;
use backend::domain::{contracts::validator::RoleValidator, models::ValidatorError};
use backend::infrastructure::validator::RegexRoleValidator;

fn validator() -> RegexRoleValidator {
    RegexRoleValidator::new(std::sync::Arc::new(MockLogger::new()))
}

#[test]
fn role_fields_enforce_lengths_and_slug_format() {
    let validator = validator();
    let context = open_context();
    assert_eq!(
        validator.slug(&context, "a"),
        Err(ValidatorError::RoleSlugTooShort)
    );
    assert_eq!(
        validator.slug(&context, "Admin"),
        Err(ValidatorError::RoleSlugInvalid)
    );
    assert_eq!(
        validator.slug(&context, "admin--role"),
        Err(ValidatorError::RoleSlugInvalid)
    );
    assert!(validator.slug(&context, "admin-role").is_ok());
    assert_eq!(
        validator.name(&context, "  "),
        Err(ValidatorError::RoleNameTooShort)
    );
    assert_eq!(
        validator.name(&context, &"a".repeat(101)),
        Err(ValidatorError::RoleNameTooLong)
    );
    assert_eq!(
        validator.description(&context, &"a".repeat(501)),
        Err(ValidatorError::RoleDescriptionTooLong)
    );
    assert!(validator.description(&context, "").is_ok());
}
