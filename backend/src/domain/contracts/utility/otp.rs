use crate::domain::models::EmailVerificationError;

/// A generated verification code and the values derived from it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GeneratedOtp {
    pub code: String,
    pub hash: String,
    pub session_id: String,
}

/// Short-lived verification code generation and hashing.
pub trait Otp: Send + Sync {
    fn generate(&self) -> Result<GeneratedOtp, EmailVerificationError>;
    fn hash(&self, code: &str) -> Result<String, EmailVerificationError>;
    fn is_well_formed(&self, code: &str) -> bool;
}
