use crate::domain::models::{PasswordError, RepositoryError, UsecaseError, ValidatorError};
use crate::presentation::http::response::error::ApiError;

pub(crate) fn change_password_error(error: UsecaseError) -> ApiError {
    match error {
        UsecaseError::Unauthorized => ApiError::unauthorized(
            "AUTHENTICATION_REQUIRED",
            "You must be signed in to change your password.",
        ),
        UsecaseError::Validation(ValidatorError::PasswordTooShort) => {
            ApiError::bad_request("PASSWORD_TOO_SHORT", "at least 8 characters")
        }
        UsecaseError::Validation(ValidatorError::PasswordTooLong) => {
            ApiError::bad_request("PASSWORD_TOO_LONG", "at most 72 characters")
        }
        UsecaseError::Validation(ValidatorError::PasswordMissingUppercase) => {
            ApiError::bad_request("PASSWORD_MISSING_UPPERCASE", "needs an uppercase letter")
        }
        UsecaseError::Validation(ValidatorError::PasswordMissingLowercase) => {
            ApiError::bad_request("PASSWORD_MISSING_LOWERCASE", "needs a lowercase letter")
        }
        UsecaseError::Validation(ValidatorError::PasswordMissingDigit) => {
            ApiError::bad_request("PASSWORD_MISSING_DIGIT", "needs a number")
        }
        UsecaseError::Validation(ValidatorError::PasswordMissingSymbol) => {
            ApiError::bad_request("PASSWORD_MISSING_SYMBOL", "needs a symbol")
        }
        UsecaseError::Password(PasswordError::Mismatch) => ApiError::bad_request(
            "CURRENT_PASSWORD_INCORRECT",
            "The current password you entered is incorrect.",
        ),
        UsecaseError::Repository(RepositoryError::BaseAuthNotFound) => ApiError::not_found(
            "CREDENTIALS_NOT_FOUND",
            "Your sign-in credentials could not be found.",
        ),
        UsecaseError::Password(PasswordError::HashFailed)
        | UsecaseError::Password(PasswordError::CompareFailed) => ApiError::internal(
            "PASSWORD_CHANGE_FAILED",
            "We could not secure the new password right now. Please try again.",
        ),
        UsecaseError::Repository(_) => ApiError::internal(
            "PASSWORD_CHANGE_FAILED",
            "Your password could not be changed right now. Please try again.",
        ),
        other => ApiError::internal(
            "PASSWORD_CHANGE_FAILED",
            format!("Your password could not be changed. ({})", other.code()),
        ),
    }
}
