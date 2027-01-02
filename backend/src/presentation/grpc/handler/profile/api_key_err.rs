use crate::domain::models::UsecaseError;
use crate::presentation::grpc::mapper::error;
use crate::presentation::http::handler::profile::api_key_err as http_err;

pub(crate) fn own_list_error(error: UsecaseError) -> tonic::Status {
    error::from_api_error(http_err::own_list_error(error))
}

pub(crate) fn own_create_error(error: UsecaseError) -> tonic::Status {
    error::from_api_error(http_err::own_create_error(error))
}

pub(crate) fn own_rotate_error(error: UsecaseError) -> tonic::Status {
    error::from_api_error(http_err::own_rotate_error(error))
}

pub(crate) fn own_set_active_error(error: UsecaseError) -> tonic::Status {
    error::from_api_error(http_err::own_set_active_error(error))
}

pub(crate) fn own_delete_error(error: UsecaseError) -> tonic::Status {
    error::from_api_error(http_err::own_delete_error(error))
}
