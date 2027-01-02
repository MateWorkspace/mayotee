use crate::domain::models::UsecaseError;
use crate::presentation::grpc::mapper::error;
use crate::presentation::http::handler::profile::account_err as http_err;

pub(crate) fn get_account_error(error: UsecaseError) -> tonic::Status {
    error::from_api_error(http_err::get_account_error(error))
}

pub(crate) fn update_account_error(error: UsecaseError) -> tonic::Status {
    error::from_api_error(http_err::update_account_error(error))
}
