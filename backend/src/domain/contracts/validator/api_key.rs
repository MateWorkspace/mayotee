use crate::domain::models::{AppContext, ValidatorError};

pub trait ApiKeyValidator: Send + Sync {
    fn name(&self, context: &AppContext, value: &str) -> Result<(), ValidatorError>;
    fn description(&self, context: &AppContext, value: &str) -> Result<(), ValidatorError>;
}
