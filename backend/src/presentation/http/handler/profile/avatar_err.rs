use crate::domain::models::{StorageError, UsecaseError};
use crate::presentation::http::response::error::ApiError;

pub(crate) fn upload_avatar_error(error: impl Into<AvatarFailure>) -> ApiError {
    match error.into() {
        AvatarFailure::Rejected => {
            ApiError::bad_request("AVATAR_INVALID", "Use a JPEG or PNG image up to 5 MB.")
        }
        AvatarFailure::Unauthorized => ApiError::unauthorized(
            "AUTHENTICATION_REQUIRED",
            "You must be signed in to change your avatar.",
        ),
        AvatarFailure::NotConfigured => ApiError::bad_request(
            "AVATAR_UNAVAILABLE",
            "Avatars are not available on this installation.",
        ),
        AvatarFailure::Failed => {
            ApiError::internal("AVATAR_UPLOAD_FAILED", "avatar could not be stored")
        }
    }
}

pub(crate) fn remove_avatar_error(error: impl Into<AvatarFailure>) -> ApiError {
    match error.into() {
        AvatarFailure::Unauthorized => ApiError::unauthorized(
            "AUTHENTICATION_REQUIRED",
            "You must be signed in to change your avatar.",
        ),
        AvatarFailure::NotConfigured => ApiError::bad_request(
            "AVATAR_UNAVAILABLE",
            "Avatars are not available on this installation.",
        ),
        _ => ApiError::internal("AVATAR_REMOVE_FAILED", "avatar could not be removed"),
    }
}

/// The handful of ways an avatar request can fail, flattened from the error
/// types the handler meets: multipart, storage, and usecase.
pub(crate) enum AvatarFailure {
    /// The body was not a usable image.
    Rejected,
    Unauthorized,
    NotConfigured,
    Failed,
}

impl From<UsecaseError> for AvatarFailure {
    fn from(error: UsecaseError) -> Self {
        match error {
            UsecaseError::Unauthorized => Self::Unauthorized,
            UsecaseError::Storage(StorageError::NotConfigured) => Self::NotConfigured,
            // A rejected image and a failed write are both "the store would not take
            // it"; only the not-configured case is worth telling apart.
            UsecaseError::Storage(_) => Self::Rejected,
            _ => Self::Failed,
        }
    }
}

impl From<axum::extract::multipart::MultipartError> for AvatarFailure {
    fn from(_: axum::extract::multipart::MultipartError) -> Self {
        Self::Rejected
    }
}
