use crate::domain::models::{AppContext, ValidatorError};

pub trait AuthValidator: Send + Sync {
    fn username(&self, context: &AppContext, value: &str) -> Result<(), ValidatorError>;
    fn password(&self, context: &AppContext, value: &str) -> Result<(), ValidatorError>;
}
