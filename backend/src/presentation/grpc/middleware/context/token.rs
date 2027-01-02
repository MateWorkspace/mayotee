use std::sync::Arc;

use crate::{
    domain::{
        models::{AccessClaims, AppContext, UsecaseError},
        usecases::auth::Session,
    },
    presentation::grpc::mapper::error,
};

pub(super) async fn claims(
    session: Arc<dyn Session>,
    context: &AppContext,
    raw_token: &str,
) -> Result<AccessClaims, tonic::Status> {
    match session.validate_access(context, raw_token).await {
        Ok(claims) => Ok(claims),
        Err(UsecaseError::Token(_)) => Err(error::unauthorized(
            "ACCESS_TOKEN_INVALID",
            "Your session has expired or is not valid. Please sign in again.",
        )),
        Err(other) => Err(error::internal(
            "ACCESS_VALIDATION_FAILED",
            format!("Your session could not be verified. ({})", other.code()),
        )),
    }
}
