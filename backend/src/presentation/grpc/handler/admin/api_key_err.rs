use crate::domain::models::UsecaseError;
use crate::presentation::grpc::mapper::error;
use crate::presentation::http::handler::admin::api_key_err as http_err;

pub(crate) fn list_error(error: UsecaseError) -> tonic::Status {
    error::from_api_error(http_err::list_error(error))
}

pub(crate) fn list_user_error(error: UsecaseError) -> tonic::Status {
    error::from_api_error(http_err::list_user_error(error))
}

pub(crate) fn create_error(error: UsecaseError) -> tonic::Status {
    error::from_api_error(http_err::create_error(error))
}

pub(crate) fn rotate_error(error: UsecaseError) -> tonic::Status {
    error::from_api_error(http_err::rotate_error(error))
}

pub(crate) fn set_active_error(error: UsecaseError) -> tonic::Status {
    error::from_api_error(http_err::set_active_error(error))
}

pub(crate) fn delete_error(error: UsecaseError) -> tonic::Status {
    error::from_api_error(http_err::delete_error(error))
}
