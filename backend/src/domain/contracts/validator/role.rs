use crate::domain::models::{AppContext, ValidatorError};

pub trait RoleValidator: Send + Sync {
    fn slug(&self, context: &AppContext, value: &str) -> Result<(), ValidatorError>;
    fn name(&self, context: &AppContext, value: &str) -> Result<(), ValidatorError>;
    fn description(&self, context: &AppContext, value: &str) -> Result<(), ValidatorError>;
}
