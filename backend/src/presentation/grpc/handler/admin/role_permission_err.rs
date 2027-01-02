use crate::domain::models::UsecaseError;
use crate::presentation::grpc::mapper::error;
use crate::presentation::http::handler::admin::role_permission_err as http_err;

pub(crate) fn get_role_permissions_error(error: UsecaseError) -> tonic::Status {
    error::from_api_error(http_err::get_role_permissions_error(error))
}

pub(crate) fn grant_permission_error(error: UsecaseError) -> tonic::Status {
    error::from_api_error(http_err::grant_permission_error(error))
}

pub(crate) fn revoke_permission_error(error: UsecaseError) -> tonic::Status {
    error::from_api_error(http_err::revoke_permission_error(error))
}
