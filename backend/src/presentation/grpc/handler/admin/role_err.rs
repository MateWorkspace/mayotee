use crate::domain::models::UsecaseError;
use crate::presentation::grpc::mapper::error;
use crate::presentation::http::handler::admin::role_err as http_err;

pub(crate) fn create_role_error(error: UsecaseError) -> tonic::Status {
    error::from_api_error(http_err::create_role_error(error))
}

pub(crate) fn update_role_error(error: UsecaseError) -> tonic::Status {
    error::from_api_error(http_err::update_role_error(error))
}

pub(crate) fn delete_role_error(error: UsecaseError) -> tonic::Status {
    error::from_api_error(http_err::delete_role_error(error))
}

pub(crate) fn list_roles_error(error: UsecaseError) -> tonic::Status {
    error::from_api_error(http_err::list_roles_error(error))
}
