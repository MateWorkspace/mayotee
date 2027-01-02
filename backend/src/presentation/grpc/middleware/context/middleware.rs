use std::sync::Arc;

use tonic::{Request, Status, body::Body, codegen::http};

use crate::{
    domain::models::{AppContext, UsecaseError},
    presentation::{Dependencies, grpc::mapper::error},
};

use super::metadata;

const CREATE_CONTEXT_FAILED: &str =
    "The request context could not be prepared. Please try again later.";

#[derive(Clone)]
pub(crate) struct RequestContext(pub AppContext);

impl RequestContext {
    pub(crate) fn from_request<T>(request: &Request<T>) -> Result<Self, Status> {
        request
            .extensions()
            .get::<AppContext>()
            .cloned()
            .map(Self)
            .ok_or_else(|| {
                error::internal(
                    "REQUEST_CONTEXT_MISSING",
                    "The request context is missing from this route.",
                )
            })
    }
}

fn context_error(error: UsecaseError) -> Status {
    error::internal(
        "REQUEST_CONTEXT_FAILED",
        format!("{CREATE_CONTEXT_FAILED} ({})", error.code()),
    )
}

fn access_error(error: UsecaseError) -> Status {
    match error {
        UsecaseError::Unauthorized => error::unauthorized(
            "ACCOUNT_UNAVAILABLE",
            "This account is inactive or suspended and cannot continue.",
        ),
        other => error::internal(
            "ACCESS_VALIDATION_FAILED",
            format!("Your session could not be verified. ({})", other.code()),
        ),
    }
}

fn public_method(path: &str) -> bool {
    matches!(
        path,
        "/mayotee.v1.VersionService/Get"
            | "/mayotee.v1.AuthSessionService/SignIn"
            | "/mayotee.v1.AuthSessionService/Refresh"
            | "/mayotee.v1.AuthPasswordResetService/Request"
            | "/mayotee.v1.AuthPasswordResetService/Resend"
            | "/mayotee.v1.AuthPasswordResetService/Verify"
            | "/mayotee.v1.AuthPasswordResetService/Complete"
    )
}

pub(crate) async fn authenticate(
    dependencies: &Dependencies,
    request: &mut http::Request<Body>,
) -> Result<(), Status> {
    let headers = metadata::extract(request.headers())?;

    if public_method(request.uri().path()) {
        let context = dependencies
            .create_app_context
            .create_open(headers.request_id)
            .await
            .map_err(context_error)?;
        request.extensions_mut().insert(context);
        return Ok(());
    }

    if headers.token.is_none() && headers.api_key.is_none() {
        return Err(error::unauthorized(
            "AUTHORIZATION_REQUIRED",
            "A bearer token or API key is required to access this resource.",
        ));
    }

    let request_id = headers.request_id;
    let system = dependencies
        .create_app_context
        .create_system(request_id)
        .await
        .map_err(context_error)?;

    let claims = if let Some(raw_token) = headers.token {
        super::token::claims(Arc::clone(&dependencies.session), &system, &raw_token).await?
    } else {
        let raw_key = headers.api_key.unwrap_or_default();
        super::api_key::claims(
            Arc::clone(&dependencies.validate_api_key),
            &system,
            &raw_key,
        )
        .await?
    };

    let provisional = dependencies
        .create_app_context
        .create_authenticated(claims, request_id, None)
        .await
        .map_err(context_error)?;
    let snapshot = dependencies
        .session
        .whoami(&provisional)
        .await
        .map_err(access_error)?;

    let claims = snapshot.user.claims();
    let permissions = snapshot.permissions;
    let context = dependencies
        .create_app_context
        .create_authenticated(claims, request_id, Some(permissions))
        .await
        .map_err(context_error)?;
    request.extensions_mut().insert(context);
    Ok(())
}
