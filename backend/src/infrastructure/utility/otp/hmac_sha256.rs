use hmac::{Hmac, Mac};
use sha2::Sha256;
use uuid::Uuid;

use crate::domain::{
    contracts::utility::otp::{GeneratedOtp, Otp},
    models::EmailVerificationError,
};

const OTP_DIGITS: u32 = 6;
const OTP_MODULUS: u32 = 1_000_000;

pub struct HmacSha256Otp {
    secret: Vec<u8>,
}

impl HmacSha256Otp {
    pub fn new(secret: impl Into<String>) -> Self {
        Self {
            secret: secret.into().into_bytes(),
        }
    }
}

impl Otp for HmacSha256Otp {
    fn generate(&self) -> Result<GeneratedOtp, EmailVerificationError> {
        let mut bytes = [0_u8; 4];
        getrandom::fill(&mut bytes).map_err(|_| EmailVerificationError::GenerationFailed)?;
        let value = u32::from_be_bytes(bytes) % OTP_MODULUS;
        let code = format!("{value:0width$}", width = OTP_DIGITS as usize);
        let hash = self.hash(&code)?;
        let session_id = Uuid::new_v4().to_string();

        Ok(GeneratedOtp {
            code,
            hash,
            session_id,
        })
    }

    fn hash(&self, code: &str) -> Result<String, EmailVerificationError> {
        let mut mac = Hmac::<Sha256>::new_from_slice(&self.secret)
            .map_err(|_| EmailVerificationError::HashFailed)?;
        mac.update(code.as_bytes());
        let bytes = mac.finalize().into_bytes();

        Ok(bytes.iter().map(|byte| format!("{byte:02x}")).collect())
    }

    fn is_well_formed(&self, code: &str) -> bool {
        code.len() == OTP_DIGITS as usize && code.bytes().all(|byte| byte.is_ascii_digit())
    }
}
