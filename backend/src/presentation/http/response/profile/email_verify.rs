use serde::Serialize;

use crate::domain::usecases::profile::email_verify::EmailVerificationChallenge;

/// The code that was sent and the two server-owned clocks the page counts down.
#[derive(utoipa::ToSchema, Clone, Debug, Serialize)]
pub struct EmailVerificationChallengeResponse {
    pub email: String,
    pub session_id: String,
    pub expires_at: String,
    pub expires_in_seconds: u64,
    pub resend_after_seconds: u64,
}

pub(crate) fn email_verification_challenge(
    value: EmailVerificationChallenge,
) -> EmailVerificationChallengeResponse {
    EmailVerificationChallengeResponse {
        email: value.email,
        session_id: value.session_id,
        expires_at: value.expires_at.to_rfc3339(),
        expires_in_seconds: value.expires_in_seconds,
        resend_after_seconds: value.resend_after_seconds,
    }
}
