use crate::domain::models::UsecaseError;
use crate::presentation::grpc::mapper::error;
use crate::presentation::http::handler::profile::password_err as http_err;

pub(crate) fn change_password_error(error: UsecaseError) -> tonic::Status {
    error::from_api_error(http_err::change_password_error(error))
}
