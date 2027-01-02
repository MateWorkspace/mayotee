use crate::domain::models::UsecaseError;
use crate::presentation::grpc::mapper::error;
use crate::presentation::http::handler::profile::avatar_err as http_err;

pub(crate) fn upload_avatar_error(error: UsecaseError) -> tonic::Status {
    error::from_api_error(http_err::upload_avatar_error(error))
}

pub(crate) fn remove_avatar_error(error: UsecaseError) -> tonic::Status {
    error::from_api_error(http_err::remove_avatar_error(error))
}
