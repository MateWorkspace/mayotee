use crate::domain::models::{RepositoryError, UsecaseError};
use crate::presentation::http::response::error::ApiError;

pub(crate) fn get_role_permissions_error(error: UsecaseError) -> ApiError {
    match error {
        UsecaseError::Forbidden => ApiError::forbidden(
            "PERMISSION_DENIED",
            "You do not have permission to view role permissions.",
        ),
        UsecaseError::Repository(_) => ApiError::internal(
            "ROLE_PERMISSIONS_FAILED",
            "The role permissions could not be read right now. Please try again.",
        ),
        other => ApiError::internal(
            "ROLE_PERMISSIONS_FAILED",
            format!("The role permissions could not be read. ({})", other.code()),
        ),
    }
}

pub(crate) fn grant_permission_error(error: UsecaseError) -> ApiError {
    match error {
        UsecaseError::Forbidden => ApiError::forbidden(
            "PERMISSION_DENIED",
            "You do not have permission to grant permissions to roles.",
        ),
        UsecaseError::Repository(RepositoryError::RolePermissionConflict) => ApiError::conflict(
            "PERMISSION_ALREADY_GRANTED",
            "This role already has that permission.",
        ),
        UsecaseError::Repository(RepositoryError::RoleNotFound) => ApiError::not_found(
            "ROLE_NOT_FOUND",
            "The role you tried to grant a permission to does not exist.",
        ),
        UsecaseError::Repository(RepositoryError::PermissionNotFound) => ApiError::not_found(
            "PERMISSION_NOT_FOUND",
            "The permission you tried to grant does not exist.",
        ),
        UsecaseError::Repository(_) => ApiError::internal(
            "PERMISSION_GRANT_FAILED",
            "The permission could not be granted right now. Please try again.",
        ),
        other => ApiError::internal(
            "PERMISSION_GRANT_FAILED",
            format!("The permission could not be granted. ({})", other.code()),
        ),
    }
}

pub(crate) fn revoke_permission_error(error: UsecaseError) -> ApiError {
    match error {
        UsecaseError::Forbidden => ApiError::forbidden(
            "PERMISSION_DENIED",
            "You do not have permission to revoke permissions from roles.",
        ),
        UsecaseError::Repository(RepositoryError::RolePermissionNotFound) => ApiError::not_found(
            "PERMISSION_GRANT_NOT_FOUND",
            "This role does not currently have that permission.",
        ),
        UsecaseError::Repository(_) => ApiError::internal(
            "PERMISSION_REVOKE_FAILED",
            "The permission could not be revoked right now. Please try again.",
        ),
        other => ApiError::internal(
            "PERMISSION_REVOKE_FAILED",
            format!("The permission could not be revoked. ({})", other.code()),
        ),
    }
}
