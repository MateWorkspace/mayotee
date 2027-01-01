use std::sync::Arc;

use axum::{
    Json,
    extract::{State, rejection::JsonRejection},
    http::StatusCode,
    response::IntoResponse,
};
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::presentation::http::{
    Dependencies,
    middleware::RequestContext,
    request::profile::password::ChangePasswordRequest,
    response::error::{ApiError, ErrorResponse},
};

use super::password_err::change_password_error;

pub(crate) fn routes() -> OpenApiRouter<Arc<Dependencies>> {
    OpenApiRouter::new().routes(routes!(change_password))
}

#[utoipa::path(
    put,
    path = "/v1/profile/password",
    tag = "Profile",
    operation_id = "changePassword",
    summary = "Change the caller's own password",
    description = "Self-service. Requires the current password and applies the \
                   password policy. Error codes: AUTHENTICATION_REQUIRED, \
                   PASSWORD_TOO_SHORT, PASSWORD_TOO_LONG, PASSWORD_MISSING_UPPERCASE, \
                   PASSWORD_MISSING_LOWERCASE, PASSWORD_MISSING_DIGIT, \
                   PASSWORD_MISSING_SYMBOL, CURRENT_PASSWORD_INCORRECT, \
                   CREDENTIALS_NOT_FOUND, PASSWORD_CHANGE_FAILED.",
    request_body = ChangePasswordRequest,
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 204, description = "The password was changed"),
        (status = 400, description = "The current or new password is invalid", body = ErrorResponse),
        (status = 401, description = "No authenticated caller", body = ErrorResponse),
        (status = 404, description = "The credentials no longer exist", body = ErrorResponse),
        (status = 500, description = "The password could not be changed", body = ErrorResponse)
    )
)]
async fn change_password(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    payload: Result<Json<ChangePasswordRequest>, JsonRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Json(request) = payload?;

    dependencies
        .change_password
        .change_password(&context, request.into())
        .await
        .map_err(change_password_error)?;

    Ok(StatusCode::NO_CONTENT)
}
