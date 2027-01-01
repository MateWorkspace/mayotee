use crate::domain::{
    contracts::utility::{Logger, permission_guard::PermissionGuard},
    models::{
        AppContext, PasswordError, RepositoryError, TokenError, UsecaseError, ValidatorError,
        logger::Meta,
    },
};

pub(crate) fn validate<T>(
    logger: &dyn Logger,
    context: &AppContext,
    tag: &str,
    result: Result<T, ValidatorError>,
) -> Result<T, UsecaseError> {
    result.map_err(|error| {
        let meta = Meta::from([("error_code".into(), error.code().into())]);
        logger.error(context, tag, &error.to_string(), Some(&meta));
        UsecaseError::Validation(error)
    })
}

pub(crate) fn authorization_error(
    guard: &dyn PermissionGuard,
    logger: &dyn Logger,
    context: &AppContext,
    required: &[&str],
    tag: &str,
) -> Result<(), UsecaseError> {
    if guard.check_slugs(context, required) {
        return Ok(());
    }

    let meta = Meta::from([("required_permissions".into(), required.join(",").into())]);
    logger.error(
        context,
        tag,
        "operation rejected because a required permission is missing",
        Some(&meta),
    );
    Err(UsecaseError::Forbidden)
}

pub(crate) fn log_repository_error(
    logger: &dyn Logger,
    context: &AppContext,
    tag: &str,
    error: &RepositoryError,
) {
    let meta = Meta::from([("error_code".into(), error.code().into())]);
    logger.error(context, tag, &error.to_string(), Some(&meta));
}

pub(crate) fn log_usecase_error(
    logger: &dyn Logger,
    context: &AppContext,
    tag: &str,
    error: &UsecaseError,
) {
    let meta = Meta::from([("error_code".into(), error.code().into())]);
    logger.error(context, tag, &error.to_string(), Some(&meta));
}

pub(crate) fn log_password_error(
    logger: &dyn Logger,
    context: &AppContext,
    tag: &str,
    error: &PasswordError,
) {
    let meta = Meta::from([("error_code".into(), error.code().into())]);
    logger.error(context, tag, &error.to_string(), Some(&meta));
}

pub(crate) fn log_token_error(
    logger: &dyn Logger,
    context: &AppContext,
    tag: &str,
    error: &TokenError,
) {
    let meta = Meta::from([("error_code".into(), error.code().into())]);
    logger.error(context, tag, &error.to_string(), Some(&meta));
}

pub(crate) fn log_storage_error(
    logger: &dyn Logger,
    context: &AppContext,
    tag: &str,
    error: &crate::domain::models::StorageError,
) {
    let meta = Meta::from([("error_code".into(), error.code().into())]);
    logger.error(context, tag, &error.to_string(), Some(&meta));
}

pub(crate) fn log_api_key_error(
    logger: &dyn Logger,
    context: &AppContext,
    tag: &str,
    error: &crate::domain::models::ApiKeyError,
) {
    let meta = Meta::from([("error_code".into(), error.code().into())]);
    logger.error(context, tag, &error.to_string(), Some(&meta));
}

pub(crate) fn log_email_verification_error(
    logger: &dyn Logger,
    context: &AppContext,
    tag: &str,
    error: &crate::domain::models::EmailVerificationError,
) {
    let meta = Meta::from([("error_code".into(), error.code().into())]);
    logger.error(context, tag, &error.to_string(), Some(&meta));
}

pub(crate) fn log_password_reset_error(
    logger: &dyn Logger,
    context: &AppContext,
    tag: &str,
    error: &crate::domain::models::PasswordResetError,
) {
    let meta = Meta::from([("error_code".into(), error.code().into())]);
    logger.error(context, tag, &error.to_string(), Some(&meta));
}
