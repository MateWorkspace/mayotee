use axum::http::HeaderMap;
use uuid::Uuid;

use crate::presentation::grpc::mapper::error;

const AUTHORIZATION_HEADER: &str = "authorization";
const API_KEY_HEADER: &str = "x-api-key";
const REQUEST_ID_HEADER: &str = "x-request-id";

pub(crate) struct RequestHeaders {
    pub token: Option<String>,
    pub api_key: Option<String>,
    pub request_id: Option<Uuid>,
}

pub(crate) fn extract(headers: &HeaderMap) -> Result<RequestHeaders, tonic::Status> {
    Ok(RequestHeaders {
        token: bearer_token(headers)?,
        api_key: single_header(headers, API_KEY_HEADER)?,
        request_id: request_id(headers)?,
    })
}

fn single_header(headers: &HeaderMap, key: &str) -> Result<Option<String>, tonic::Status> {
    let mut values = headers.get_all(key).iter();
    let Some(value) = values.next() else {
        return Ok(None);
    };
    if values.next().is_some() {
        return Err(error::bad_request(
            "REQUEST_HEADER_DUPLICATED",
            format!("The {key} header must appear exactly once."),
        ));
    }
    let value = value.to_str().map_err(|_| {
        error::bad_request(
            "REQUEST_HEADER_INVALID",
            format!("The {key} header must be plain ASCII text."),
        )
    })?;
    if value.trim().is_empty() {
        return Err(error::bad_request(
            "REQUEST_HEADER_INVALID",
            format!("The {key} header must not be empty."),
        ));
    }
    Ok(Some(value.to_owned()))
}

fn bearer_token(headers: &HeaderMap) -> Result<Option<String>, tonic::Status> {
    let Some(value) = single_header(headers, AUTHORIZATION_HEADER)? else {
        return Ok(None);
    };

    let mut parts = value.split_whitespace();
    let (Some(scheme), Some(token), None) = (parts.next(), parts.next(), parts.next()) else {
        return Err(error::unauthorized(
            "AUTHORIZATION_INVALID",
            "The Authorization header must use the form \"Bearer <token>\".",
        ));
    };

    if !scheme.eq_ignore_ascii_case("bearer") {
        return Err(error::unauthorized(
            "AUTHORIZATION_INVALID",
            "The Authorization header must use the Bearer scheme.",
        ));
    }

    Ok(Some(token.to_owned()))
}

fn request_id(headers: &HeaderMap) -> Result<Option<Uuid>, tonic::Status> {
    let Some(value) = single_header(headers, REQUEST_ID_HEADER)? else {
        return Ok(None);
    };

    let request_id = Uuid::parse_str(&value).map_err(|_| {
        error::bad_request(
            "REQUEST_ID_INVALID",
            "The x-request-id header must be a UUID.",
        )
    })?;

    if request_id.is_nil() {
        return Err(error::bad_request(
            "REQUEST_ID_INVALID",
            "The x-request-id header must not be the zero UUID.",
        ));
    }

    Ok(Some(request_id))
}
