use std::time::Duration;

use crate::domain::{
    contracts::messaging::{
        EmailVerificationMailer, MessagingFuture, PasswordResetMailer, PasswordResetMessagingFuture,
    },
    models::{AppContext, EmailVerificationError, PasswordResetError},
};

/// A mailer that was never configured.
#[derive(Clone, Copy, Debug, Default)]
pub struct DisabledMailer;

impl DisabledMailer {
    pub const fn new() -> Self {
        Self
    }
}

impl EmailVerificationMailer for DisabledMailer {
    fn is_configured(&self) -> bool {
        false
    }

    fn send_code<'a>(
        &'a self,
        _context: &'a AppContext,
        _to: &'a str,
        _code: &'a str,
        _expires_in: Duration,
    ) -> MessagingFuture<'a, ()> {
        Box::pin(async move { Err(EmailVerificationError::NotConfigured) })
    }
}

impl PasswordResetMailer for DisabledMailer {
    fn is_configured(&self) -> bool {
        false
    }

    fn send_code<'a>(
        &'a self,
        _context: &'a AppContext,
        _to: &'a str,
        _code: &'a str,
        _expires_in: Duration,
    ) -> PasswordResetMessagingFuture<'a, ()> {
        Box::pin(async move { Err(PasswordResetError::NotConfigured) })
    }
}
