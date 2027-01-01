use std::{error::Error, fmt};

use crate::domain::models::AppEnv;

/// Runtime-environment validation failure with a stable field name.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct EnvValidationError {
    pub field: &'static str,
    pub reason: &'static str,
}

impl fmt::Display for EnvValidationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{} {}", self.field, self.reason)
    }
}

impl Error for EnvValidationError {}

/// Validates loaded runtime configuration and returns its normalized form.
pub trait EnvValidator: Send + Sync {
    fn validate(&self, env: AppEnv) -> Result<AppEnv, EnvValidationError>;
}
