use crate::domain::models::ApiKeyError;

/// Generated key material. `raw` is shown once and never stored.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GeneratedApiKey {
    pub raw: String,
    pub hash: String,
    pub redacted: String,
}

/// Long-lived API key generation and hashing.
pub trait ApiKey: Send + Sync {
    fn generate(&self) -> Result<GeneratedApiKey, ApiKeyError>;
    fn hash(&self, raw: &str) -> Result<String, ApiKeyError>;
    fn is_well_formed(&self, raw: &str) -> bool;
}
