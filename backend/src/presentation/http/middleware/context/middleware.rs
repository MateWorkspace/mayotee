use std::sync::Arc;

use axum::{
    extract::{FromRequestParts, Request},
    http::request::Parts,
    middleware::Next,
    response::{IntoResponse, Response},
};

use crate::{
    domain::{
        models::{AppContext, UsecaseError},
        usecases::{
            auth::{ApiKeyAuth, Session},
            misc::CreateAppContext,
        },
    },
    presentation::http::response::error::ApiError,
};

use super::{api_key, header, token};

/// The authenticated request context extracted by handlers.
#[derive(Clone)]
pub struct RequestContext(pub AppContext);

const CREATE_CONTEXT_FAILED: &str =
    "The request context could not be prepared. Please try again later.";

fn context_error(error: UsecaseError) -> ApiError {
    ApiError::internal(
        "REQUEST_CONTEXT_FAILED",
        format!("{CREATE_CONTEXT_FAILED} ({})", error.code()),
    )
}

fn access_error(error: UsecaseError) -> ApiError {
    match error {
        UsecaseError::Unauthorized => ApiError::unauthorized(
            "ACCOUNT_UNAVAILABLE",
            "This account is inactive or suspended and cannot continue.",
        ),
        other => ApiError::internal(
            "ACCESS_VALIDATION_FAILED",
            format!("Your session could not be verified. ({})", other.code()),
        ),
    }
}

/// Builds an open context for unauthenticated routes such as sign-in.
pub(crate) async fn open(
    create_app_context: Arc<dyn CreateAppContext>,
    mut request: Request,
    next: Next,
) -> Response {
    let headers = match header::extract(request.headers()) {
        Ok(headers) => headers,
        Err(error) => return error.into_response(),
    };

    match create_app_context.create_open(headers.request_id).await {
        Ok(context) => {
            request.extensions_mut().insert(context);
            next.run(request).await
        }
        Err(error) => context_error(error).into_response(),
    }
}

/// Resolves the caller's credentials and builds an authenticated context.
///
/// A bearer token takes precedence over an API key when both are present. The
/// claims are resolved under a system context, because there is no identity
/// until validation succeeds. The live session snapshot then supplies the
/// effective permissions carried by the final context.
pub(crate) async fn authenticated(
    create_app_context: Arc<dyn CreateAppContext>,
    session: Arc<dyn Session>,
    api_keys: Arc<dyn ApiKeyAuth>,
    mut request: Request,
    next: Next,
) -> Response {
    let headers = match header::extract(request.headers()) {
        Ok(headers) => headers,
        Err(error) => return error.into_response(),
    };

    if headers.token.is_none() && headers.api_key.is_none() {
        return ApiError::unauthorized(
            "AUTHORIZATION_REQUIRED",
            "A bearer token or API key is required to access this resource.",
        )
        .into_response();
    }

    let request_id = headers.request_id;
    let system = match create_app_context.create_system(request_id).await {
        Ok(context) => context,
        Err(error) => return context_error(error).into_response(),
    };

    let claims = if let Some(raw_token) = headers.token {
        match token::claims(Arc::clone(&session), &system, &raw_token).await {
            Ok(claims) => claims,
            Err(error) => return error.into_response(),
        }
    } else {
        let raw_key = headers.api_key.unwrap_or_default();
        match api_key::claims(api_keys, &system, &raw_key).await {
            Ok(claims) => claims,
            Err(error) => return error.into_response(),
        }
    };

    let provisional = match create_app_context
        .create_authenticated(claims, request_id, None)
        .await
    {
        Ok(context) => context,
        Err(error) => return context_error(error).into_response(),
    };

    let snapshot = match session.whoami(&provisional).await {
        Ok(snapshot) => snapshot,
        Err(error) => return access_error(error).into_response(),
    };

    let claims = snapshot.user.claims();
    let permissions = snapshot.permissions;
    match create_app_context
        .create_authenticated(claims, request_id, Some(permissions))
        .await
    {
        Ok(context) => {
            request.extensions_mut().insert(context);
            next.run(request).await
        }
        Err(error) => context_error(error).into_response(),
    }
}

impl<S> FromRequestParts<S> for RequestContext
where
    S: Send + Sync,
{
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, _: &S) -> Result<Self, Self::Rejection> {
        parts
            .extensions
            .get::<AppContext>()
            .cloned()
            .map(Self)
            .ok_or_else(|| {
                ApiError::internal(
                    "REQUEST_CONTEXT_MISSING",
                    "The request context is missing from this route.",
                )
            })
    }
}
