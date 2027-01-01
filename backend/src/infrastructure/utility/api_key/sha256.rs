use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use sha2::{Digest, Sha256};

use crate::domain::{
    contracts::utility::api_key::{ApiKey, GeneratedApiKey},
    models::ApiKeyError,
};

pub(crate) const KEY_PREFIX: &str = "may-";
const KEY_RANDOM_BYTES: usize = 32;
const REDACT_PREFIX_CHARS: usize = 8;
const REDACT_SUFFIX_CHARS: usize = 4;

#[derive(Clone, Copy, Debug, Default)]
pub struct Sha256ApiKey;

impl Sha256ApiKey {
    pub const fn new() -> Self {
        Self
    }
}

impl ApiKey for Sha256ApiKey {
    fn generate(&self) -> Result<GeneratedApiKey, ApiKeyError> {
        let mut bytes = [0_u8; KEY_RANDOM_BYTES];
        getrandom::fill(&mut bytes).map_err(|_| ApiKeyError::GenerationFailed)?;

        let raw = format!("{KEY_PREFIX}{}", URL_SAFE_NO_PAD.encode(bytes));
        let hash = self.hash(&raw)?;
        let redacted = redact(&raw)?;

        Ok(GeneratedApiKey {
            raw,
            hash,
            redacted,
        })
    }

    fn hash(&self, raw: &str) -> Result<String, ApiKeyError> {
        if raw.is_empty() {
            return Err(ApiKeyError::HashFailed);
        }

        let digest = Sha256::digest(raw.as_bytes());
        Ok(digest.iter().map(|byte| format!("{byte:02x}")).collect())
    }

    fn is_well_formed(&self, raw: &str) -> bool {
        let Some(body) = raw.strip_prefix(KEY_PREFIX) else {
            return false;
        };

        body.len() == 43
            && body.chars().all(|character| {
                character.is_ascii_alphanumeric() || character == '-' || character == '_'
            })
    }
}

fn redact(raw: &str) -> Result<String, ApiKeyError> {
    if raw.chars().count() <= REDACT_PREFIX_CHARS + REDACT_SUFFIX_CHARS {
        return Err(ApiKeyError::GenerationFailed);
    }

    let prefix: String = raw.chars().take(REDACT_PREFIX_CHARS).collect();
    let suffix: String = raw
        .chars()
        .rev()
        .take(REDACT_SUFFIX_CHARS)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();

    Ok(format!("{prefix}\u{2026}{suffix}"))
}
