use axum::http::StatusCode;
use mayotee_proto::mayotee::v1::Error as ErrorDetail;
use prost::Message;
use tonic::{Code, Status};

use crate::presentation::http::response::error::ApiError;

pub(crate) fn status(code: Code, error_code: &str, message: impl Into<String>) -> Status {
    let message = message.into();
    let detail = ErrorDetail {
        code: error_code.to_owned(),
        message: message.clone(),
    };
    Status::with_details(code, message, detail.encode_to_vec().into())
}

pub(crate) fn bad_request(error_code: &str, message: impl Into<String>) -> Status {
    status(Code::InvalidArgument, error_code, message)
}

pub(crate) fn unauthorized(error_code: &str, message: impl Into<String>) -> Status {
    status(Code::Unauthenticated, error_code, message)
}

pub(crate) fn internal(error_code: &str, message: impl Into<String>) -> Status {
    status(Code::Internal, error_code, message)
}

/// Turns the HTTP error catalog into the matching tonic status and typed detail.
pub(crate) fn from_api_error(error: ApiError) -> Status {
    let (status, body) = error.into_parts();
    let code = match status {
        StatusCode::BAD_REQUEST => Code::InvalidArgument,
        StatusCode::UNAUTHORIZED => Code::Unauthenticated,
        StatusCode::FORBIDDEN => Code::PermissionDenied,
        StatusCode::NOT_FOUND => Code::NotFound,
        StatusCode::CONFLICT => Code::AlreadyExists,
        StatusCode::TOO_MANY_REQUESTS => Code::ResourceExhausted,
        StatusCode::SERVICE_UNAVAILABLE => Code::Unavailable,
        StatusCode::INTERNAL_SERVER_ERROR => Code::Internal,
        _ => Code::Unknown,
    };
    self::status(code, &body.code, body.message)
}
