use crate::domain::models::{RepositoryError, UsecaseError, ValidatorError};
use crate::presentation::http::response::error::ApiError;

pub(crate) fn get_account_error(error: UsecaseError) -> ApiError {
    match error {
        UsecaseError::Unauthorized => ApiError::unauthorized(
            "AUTHENTICATION_REQUIRED",
            "You must be signed in to view your profile.",
        ),
        UsecaseError::Repository(RepositoryError::UserNotFound) => {
            ApiError::not_found("PROFILE_NOT_FOUND", "Your profile could not be found.")
        }
        UsecaseError::Repository(_) => ApiError::internal(
            "PROFILE_READ_FAILED",
            "Your profile could not be read right now. Please try again.",
        ),
        other => ApiError::internal(
            "PROFILE_READ_FAILED",
            format!("Your profile could not be read. ({})", other.code()),
        ),
    }
}

pub(crate) fn update_account_error(error: UsecaseError) -> ApiError {
    match error {
        UsecaseError::Unauthorized => ApiError::unauthorized(
            "AUTHENTICATION_REQUIRED",
            "You must be signed in to update your profile.",
        ),
        UsecaseError::Validation(ValidatorError::UserNameTooShort) => {
            ApiError::bad_request("USER_NAME_TOO_SHORT", "at least 3 characters")
        }
        UsecaseError::Validation(ValidatorError::UserNameTooLong) => {
            ApiError::bad_request("USER_NAME_TOO_LONG", "at most 100 characters")
        }
        UsecaseError::Validation(ValidatorError::UserNameInvalid) => {
            ApiError::bad_request("USER_NAME_INVALID", "contains unsupported characters")
        }
        UsecaseError::Validation(ValidatorError::UserBioTooLong) => {
            ApiError::bad_request("USER_BIO_TOO_LONG", "at most 1000 characters")
        }
        UsecaseError::Validation(ValidatorError::UsernameTooShort) => {
            ApiError::bad_request("USERNAME_TOO_SHORT", "at least 3 characters")
        }
        UsecaseError::Validation(ValidatorError::UsernameTooLong) => {
            ApiError::bad_request("USERNAME_TOO_LONG", "at most 32 characters")
        }
        UsecaseError::Validation(ValidatorError::UsernameInvalid) => ApiError::bad_request(
            "USERNAME_INVALID",
            "letters, numbers, dots, dashes, underscores only",
        ),
        UsecaseError::Repository(RepositoryError::UserNotFound) => {
            ApiError::not_found("PROFILE_NOT_FOUND", "Your profile could not be found.")
        }
        UsecaseError::Repository(RepositoryError::BaseAuthNotFound) => ApiError::not_found(
            "CREDENTIALS_NOT_FOUND",
            "Your sign-in credentials could not be found.",
        ),
        UsecaseError::Repository(RepositoryError::BaseAuthUsernameConflict) => {
            ApiError::conflict("USERNAME_TAKEN", "That username is already in use.")
        }
        UsecaseError::Repository(RepositoryError::BaseAuthEmailConflict) => {
            ApiError::conflict("EMAIL_TAKEN", "That email address is already in use.")
        }
        UsecaseError::Repository(_) => ApiError::internal(
            "PROFILE_UPDATE_FAILED",
            "Your profile could not be updated right now. Please try again.",
        ),
        other => ApiError::internal(
            "PROFILE_UPDATE_FAILED",
            format!("Your profile could not be updated. ({})", other.code()),
        ),
    }
}
