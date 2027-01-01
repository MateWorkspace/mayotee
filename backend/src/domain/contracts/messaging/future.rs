use std::{future::Future, pin::Pin};

use crate::domain::models::{EmailVerificationError, PasswordResetError};

pub type MessagingFuture<'a, T> =
    Pin<Box<dyn Future<Output = Result<T, EmailVerificationError>> + Send + 'a>>;

pub type PasswordResetMessagingFuture<'a, T> =
    Pin<Box<dyn Future<Output = Result<T, PasswordResetError>> + Send + 'a>>;
