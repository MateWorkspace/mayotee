use crate::domain::models::UsecaseError;
use crate::presentation::grpc::mapper::error;
use crate::presentation::http::handler::auth::password_reset_err as http_err;

pub(crate) fn request_error(error: UsecaseError) -> tonic::Status {
    error::from_api_error(http_err::request_error(error))
}

pub(crate) fn resend_error(error: UsecaseError) -> tonic::Status {
    error::from_api_error(http_err::resend_error(error))
}

pub(crate) fn verify_error(error: UsecaseError) -> tonic::Status {
    error::from_api_error(http_err::verify_error(error))
}

pub(crate) fn complete_error(error: UsecaseError) -> tonic::Status {
    error::from_api_error(http_err::complete_error(error))
}
