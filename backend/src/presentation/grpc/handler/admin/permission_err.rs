use crate::domain::models::UsecaseError;
use crate::presentation::grpc::mapper::error;
use crate::presentation::http::handler::admin::permission_err as http_err;

pub(crate) fn list_permissions_error(error: UsecaseError) -> tonic::Status {
    error::from_api_error(http_err::list_permissions_error(error))
}

pub(crate) fn list_grouped_permissions_error(error: UsecaseError) -> tonic::Status {
    error::from_api_error(http_err::list_grouped_permissions_error(error))
}
