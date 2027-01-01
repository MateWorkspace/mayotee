use std::time::Duration;

use crate::domain::models::AppContext;

use super::MessagingFuture;

pub trait EmailVerificationMailer: Send + Sync {
    fn is_configured(&self) -> bool;
    fn send_code<'a>(
        &'a self,
        context: &'a AppContext,
        to: &'a str,
        code: &'a str,
        expires_in: Duration,
    ) -> MessagingFuture<'a, ()>;
}
