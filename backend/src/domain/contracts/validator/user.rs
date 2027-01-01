use crate::domain::models::{AppContext, ValidatorError};

pub trait UserValidator: Send + Sync {
    fn name(&self, context: &AppContext, value: &str) -> Result<(), ValidatorError>;
    fn bio(&self, context: &AppContext, value: &str) -> Result<(), ValidatorError>;
}
