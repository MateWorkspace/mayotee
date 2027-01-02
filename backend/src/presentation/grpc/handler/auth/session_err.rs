use crate::domain::models::UsecaseError;
use crate::presentation::grpc::mapper::error;
use crate::presentation::http::handler::auth::session_err as http_err;

pub(crate) fn sign_in_error(error: UsecaseError) -> tonic::Status {
    error::from_api_error(http_err::sign_in_error(error))
}

pub(crate) fn whoami_error(error: UsecaseError) -> tonic::Status {
    error::from_api_error(http_err::whoami_error(error))
}

pub(crate) fn refresh_error(error: UsecaseError) -> tonic::Status {
    error::from_api_error(http_err::refresh_error(error))
}
