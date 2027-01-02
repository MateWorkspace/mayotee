use crate::domain::models::UsecaseError;
use crate::presentation::grpc::mapper::error;
use crate::presentation::http::handler::profile::email_verify_err as http_err;

pub(crate) fn send_error(error: UsecaseError) -> tonic::Status {
    error::from_api_error(http_err::send_error(error))
}

pub(crate) fn verify_error(error: UsecaseError) -> tonic::Status {
    error::from_api_error(http_err::verify_error(error))
}
