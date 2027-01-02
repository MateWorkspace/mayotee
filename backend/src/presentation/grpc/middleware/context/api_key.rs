use std::sync::Arc;

use crate::{
    domain::{
        models::{AccessClaims, AppContext, UsecaseError},
        usecases::auth::ApiKeyAuth,
    },
    presentation::grpc::mapper::error,
};

pub(super) async fn claims(
    api_keys: Arc<dyn ApiKeyAuth>,
    context: &AppContext,
    raw_key: &str,
) -> Result<AccessClaims, tonic::Status> {
    match api_keys.validate_api_key(context, raw_key).await {
        Ok(claims) => Ok(claims),
        Err(UsecaseError::Unauthorized) => Err(error::unauthorized(
            "API_KEY_INVALID",
            "The API key is invalid, disabled, or its owner may not authenticate.",
        )),
        Err(other) => Err(error::internal(
            "API_KEY_VALIDATION_FAILED",
            format!("Your API key could not be verified. ({})", other.code()),
        )),
    }
}
