use crate::domain::models::{RepositoryError, UsecaseError, ValidatorError};
use crate::presentation::http::response::error::ApiError;

pub(crate) fn create_role_error(error: UsecaseError) -> ApiError {
    match error {
        UsecaseError::Forbidden => ApiError::forbidden(
            "PERMISSION_DENIED",
            "You do not have permission to create roles.",
        ),
        UsecaseError::Validation(ValidatorError::RoleSlugTooShort) => {
            ApiError::bad_request("ROLE_SLUG_TOO_SHORT", "at least 2 characters")
        }
        UsecaseError::Validation(ValidatorError::RoleSlugTooLong) => {
            ApiError::bad_request("ROLE_SLUG_TOO_LONG", "at most 64 characters")
        }
        UsecaseError::Validation(ValidatorError::RoleSlugInvalid) => {
            ApiError::bad_request("ROLE_SLUG_INVALID", "lowercase words with single dashes")
        }
        UsecaseError::Validation(ValidatorError::RoleNameTooShort) => {
            ApiError::bad_request("ROLE_NAME_TOO_SHORT", "at least 3 characters")
        }
        UsecaseError::Validation(ValidatorError::RoleNameTooLong) => {
            ApiError::bad_request("ROLE_NAME_TOO_LONG", "at most 100 characters")
        }
        UsecaseError::Validation(ValidatorError::RoleNameInvalid) => {
            ApiError::bad_request("ROLE_NAME_INVALID", "contains unsupported characters")
        }
        UsecaseError::Validation(ValidatorError::RoleDescriptionTooLong) => {
            ApiError::bad_request("ROLE_DESCRIPTION_TOO_LONG", "at most 500 characters")
        }
        UsecaseError::Repository(RepositoryError::RoleSlugConflict) => {
            ApiError::conflict("ROLE_SLUG_TAKEN", "Another role already uses this slug.")
        }
        UsecaseError::Repository(RepositoryError::Conflict) => {
            ApiError::conflict("ROLE_CONFLICT", "Only one role can be the default role.")
        }
        UsecaseError::Repository(_) => ApiError::internal(
            "ROLE_CREATE_FAILED",
            "The role could not be created right now. Please try again.",
        ),
        other => ApiError::internal(
            "ROLE_CREATE_FAILED",
            format!("The role could not be created. ({})", other.code()),
        ),
    }
}

pub(crate) fn update_role_error(error: UsecaseError) -> ApiError {
    match error {
        UsecaseError::Forbidden => ApiError::forbidden(
            "PERMISSION_DENIED",
            "You do not have permission to update roles.",
        ),
        UsecaseError::Validation(ValidatorError::RoleNameTooShort) => {
            ApiError::bad_request("ROLE_NAME_TOO_SHORT", "at least 3 characters")
        }
        UsecaseError::Validation(ValidatorError::RoleNameTooLong) => {
            ApiError::bad_request("ROLE_NAME_TOO_LONG", "at most 100 characters")
        }
        UsecaseError::Validation(ValidatorError::RoleNameInvalid) => {
            ApiError::bad_request("ROLE_NAME_INVALID", "contains unsupported characters")
        }
        UsecaseError::Validation(ValidatorError::RoleDescriptionTooLong) => {
            ApiError::bad_request("ROLE_DESCRIPTION_TOO_LONG", "at most 500 characters")
        }
        UsecaseError::Repository(RepositoryError::RoleNotFound) => ApiError::not_found(
            "ROLE_NOT_FOUND",
            "The role you tried to update does not exist.",
        ),
        UsecaseError::Repository(RepositoryError::Conflict) => {
            ApiError::conflict("ROLE_CONFLICT", "Only one role can be the default role.")
        }
        UsecaseError::Repository(_) => ApiError::internal(
            "ROLE_UPDATE_FAILED",
            "The role could not be updated right now. Please try again.",
        ),
        other => ApiError::internal(
            "ROLE_UPDATE_FAILED",
            format!("The role could not be updated. ({})", other.code()),
        ),
    }
}

pub(crate) fn delete_role_error(error: UsecaseError) -> ApiError {
    match error {
        UsecaseError::Forbidden => ApiError::forbidden(
            "PERMISSION_DENIED",
            "You do not have permission to delete roles.",
        ),
        UsecaseError::Repository(RepositoryError::RoleNotFound) => ApiError::not_found(
            "ROLE_NOT_FOUND",
            "The role you tried to delete does not exist.",
        ),
        UsecaseError::Repository(RepositoryError::Conflict) => ApiError::conflict(
            "ROLE_IN_USE",
            "This role is still assigned to users and cannot be deleted.",
        ),
        UsecaseError::Repository(_) => ApiError::internal(
            "ROLE_DELETE_FAILED",
            "The role could not be deleted right now. Please try again.",
        ),
        other => ApiError::internal(
            "ROLE_DELETE_FAILED",
            format!("The role could not be deleted. ({})", other.code()),
        ),
    }
}

pub(crate) fn list_roles_error(error: UsecaseError) -> ApiError {
    match error {
        UsecaseError::Forbidden => ApiError::forbidden(
            "PERMISSION_DENIED",
            "You do not have permission to view roles.",
        ),
        UsecaseError::Repository(_) => ApiError::internal(
            "ROLE_LIST_FAILED",
            "The roles could not be listed right now. Please try again.",
        ),
        other => ApiError::internal(
            "ROLE_LIST_FAILED",
            format!("The roles could not be listed. ({})", other.code()),
        ),
    }
}
