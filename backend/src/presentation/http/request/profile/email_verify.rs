use serde::Deserialize;

use crate::domain::usecases::profile::email_verify::VerifyEmail;

#[derive(utoipa::ToSchema, Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VerifyEmailRequest {
    pub session_id: String,
    pub otp: String,
}

impl From<VerifyEmailRequest> for VerifyEmail {
    fn from(value: VerifyEmailRequest) -> Self {
        Self {
            session_id: value.session_id,
            otp: value.otp,
        }
    }
}
