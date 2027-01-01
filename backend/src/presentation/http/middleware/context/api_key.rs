use std::sync::Arc;

use crate::{
    domain::{
        models::{AccessClaims, AppContext, UsecaseError},
        usecases::auth::ApiKeyAuth,
    },
    presentation::http::response::error::ApiError,
};

/// Resolve a raw API key into validated access claims.
pub(crate) async fn claims(
    api_keys: Arc<dyn ApiKeyAuth>,
    context: &AppContext,
    raw_key: &str,
) -> Result<AccessClaims, ApiError> {
    match api_keys.validate_api_key(context, raw_key).await {
        Ok(claims) => Ok(claims),
        Err(UsecaseError::Unauthorized) => Err(ApiError::unauthorized(
            "API_KEY_INVALID",
            "The API key is invalid, disabled, or its owner may not authenticate.",
        )),
        Err(other) => Err(ApiError::internal(
            "API_KEY_VALIDATION_FAILED",
            format!("Your API key could not be verified. ({})", other.code()),
        )),
    }
}
