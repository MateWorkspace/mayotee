use std::sync::Arc;

use axum::{
    Json,
    extract::{State, rejection::JsonRejection},
    response::IntoResponse,
};
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::presentation::http::{
    Dependencies,
    middleware::RequestContext,
    request::profile::account::UpdateAccountRequest,
    response::{
        error::{ApiError, ErrorResponse},
        profile::account::{AccountResponse, account},
    },
};

use super::account_err::{get_account_error, update_account_error};

pub(crate) fn routes() -> OpenApiRouter<Arc<Dependencies>> {
    OpenApiRouter::new()
        .routes(routes!(get_account))
        .routes(routes!(update_account))
}

#[utoipa::path(
    get,
    path = "/v1/profile",
    tag = "Profile",
    operation_id = "getAccount",
    summary = "Read the caller's own account",
    description = "Self-service; ownership is the caller. `avatar_url` is presigned \
                   and short-lived. Error codes: AUTHENTICATION_REQUIRED, \
                   PROFILE_NOT_FOUND, PROFILE_READ_FAILED.",
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 200, description = "The caller's account and credentials", body = AccountResponse),
        (status = 401, description = "No authenticated caller", body = ErrorResponse),
        (status = 404, description = "The account no longer exists", body = ErrorResponse),
        (status = 500, description = "The account could not be read", body = ErrorResponse)
    )
)]
async fn get_account(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
) -> Result<impl IntoResponse, ApiError> {
    let detail = dependencies
        .manage_account
        .get_account(&context)
        .await
        .map_err(get_account_error)?;

    Ok(Json(account(
        detail.user,
        detail.credentials,
        detail.avatar_url,
    )))
}

#[utoipa::path(
    patch,
    path = "/v1/profile",
    tag = "Profile",
    operation_id = "updateAccount",
    summary = "Update the caller's own name, bio, or contact fields",
    description = "Self-service. An absent or null field is unchanged; an empty \
                   string or `clear_email` clears the contact field. Changing the \
                   email clears its verification and any pending reset. Error codes: \
                   AUTHENTICATION_REQUIRED, USER_NAME_TOO_SHORT, USER_NAME_TOO_LONG, \
                   USER_BIO_TOO_LONG, USERNAME_TOO_SHORT, USERNAME_TOO_LONG, \
                   USERNAME_INVALID, USERNAME_TAKEN, EMAIL_TAKEN, PROFILE_NOT_FOUND, \
                   PROFILE_UPDATE_FAILED.",
    request_body = UpdateAccountRequest,
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 200, description = "The updated account", body = AccountResponse),
        (status = 400, description = "A field is invalid", body = ErrorResponse),
        (status = 401, description = "No authenticated caller", body = ErrorResponse),
        (status = 404, description = "The account no longer exists", body = ErrorResponse),
        (status = 409, description = "The username or email is already taken", body = ErrorResponse),
        (status = 500, description = "The account could not be updated", body = ErrorResponse)
    )
)]
async fn update_account(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    payload: Result<Json<UpdateAccountRequest>, JsonRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Json(request) = payload?;

    let detail = dependencies
        .manage_account
        .update_account(&context, request.into())
        .await
        .map_err(update_account_error)?;

    Ok(Json(account(
        detail.user,
        detail.credentials,
        detail.avatar_url,
    )))
}
