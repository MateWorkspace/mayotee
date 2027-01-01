use std::sync::Arc;

use crate::{
    domain::{contracts::utility::Logger, models::AppEnv},
    infrastructure::messaging::{self, MailerBuildError, Mailers},
};

/// Build the configured mailers, or the disabled adapters when SMTP is absent.
pub fn build(env: &AppEnv, logger: Arc<dyn Logger>) -> Result<Mailers, MailerBuildError> {
    messaging::build(env, logger)
}
