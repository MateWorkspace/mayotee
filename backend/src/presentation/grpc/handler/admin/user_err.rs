use crate::domain::models::UsecaseError;
use crate::presentation::grpc::mapper::error;
use crate::presentation::http::handler::admin::user_err as http_err;

pub(crate) fn create_user_error(error: UsecaseError) -> tonic::Status {
    error::from_api_error(http_err::create_user_error(error))
}

pub(crate) fn update_user_error(error: UsecaseError) -> tonic::Status {
    error::from_api_error(http_err::update_user_error(error))
}

pub(crate) fn delete_user_error(error: UsecaseError) -> tonic::Status {
    error::from_api_error(http_err::delete_user_error(error))
}

pub(crate) fn list_users_error(error: UsecaseError) -> tonic::Status {
    error::from_api_error(http_err::list_users_error(error))
}

pub(crate) fn get_user_error(error: UsecaseError) -> tonic::Status {
    error::from_api_error(http_err::get_user_error(error))
}

pub(crate) fn reset_password_error(error: UsecaseError) -> tonic::Status {
    error::from_api_error(http_err::reset_password_error(error))
}
