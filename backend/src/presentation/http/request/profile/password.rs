use serde::Deserialize;

use crate::domain::usecases::profile::password::ChangePasswordInput;

#[derive(utoipa::ToSchema, Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChangePasswordRequest {
    pub current_password: String,
    pub new_password: String,
}

impl From<ChangePasswordRequest> for ChangePasswordInput {
    fn from(value: ChangePasswordRequest) -> Self {
        Self {
            current_password: value.current_password,
            new_password: value.new_password,
        }
    }
}
