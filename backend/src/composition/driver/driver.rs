use std::{error::Error, fmt, sync::Arc, time::Duration};

use crate::domain::{
    contracts::{
        caching::Cache,
        messaging::{EmailVerificationMailer, PasswordResetMailer},
        utility::Logger,
    },
    models::AppEnv,
};

use super::{
    cache, mailer,
    postgres::{PostgresDriver, PostgresError, PostgresShutdownError},
    s3::{self, BucketError, S3Driver},
};

/// Every connection to the outside world, built once at startup.
pub struct Drivers {
    pub logger: Arc<dyn Logger>,
    pub postgres: PostgresDriver,
    pub cache: Arc<dyn Cache>,
    pub object_storage: Option<S3Driver>,
    pub email_verification_mailer: Arc<dyn EmailVerificationMailer>,
    pub password_reset_mailer: Arc<dyn PasswordResetMailer>,
}

impl Drivers {
    /// Establish every configured external connection.
    pub async fn connect(env: &AppEnv, logger: Arc<dyn Logger>) -> Result<Self, DriverError> {
        let postgres = PostgresDriver::connect(env, logger.clone()).await?;
        let cache = cache::connect(env, logger.clone()).await?;
        let object_storage = s3::connect(env, logger.clone()).await?;
        let mailers = mailer::build(env, logger.clone())?;

        Ok(Self {
            logger,
            postgres,
            cache,
            object_storage,
            email_verification_mailer: mailers.email_verification,
            password_reset_mailer: mailers.password_reset,
        })
    }

    /// Close every driver that owns a connection or background resource.
    pub async fn shutdown(&self, deadline: Duration) -> Result<(), DriverError> {
        self.postgres
            .shutdown(deadline)
            .await
            .map_err(DriverError::Shutdown)
    }
}

/// A driver initialization or shutdown failure with a safe message.
#[derive(Debug)]
pub enum DriverError {
    Postgres(PostgresError),
    Cache(redis::RedisError),
    ObjectStorage(BucketError),
    Mailer(crate::infrastructure::messaging::MailerBuildError),
    Shutdown(PostgresShutdownError),
}

impl From<PostgresError> for DriverError {
    fn from(error: PostgresError) -> Self {
        Self::Postgres(error)
    }
}

impl From<redis::RedisError> for DriverError {
    fn from(error: redis::RedisError) -> Self {
        Self::Cache(error)
    }
}

impl From<BucketError> for DriverError {
    fn from(error: BucketError) -> Self {
        Self::ObjectStorage(error)
    }
}

impl From<crate::infrastructure::messaging::MailerBuildError> for DriverError {
    fn from(error: crate::infrastructure::messaging::MailerBuildError) -> Self {
        Self::Mailer(error)
    }
}

impl fmt::Display for DriverError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Postgres(error) => error.fmt(formatter),
            Self::Cache(_) => formatter.write_str("could not initialize the Redis cache"),
            Self::ObjectStorage(error) => error.fmt(formatter),
            Self::Mailer(error) => error.fmt(formatter),
            Self::Shutdown(error) => error.fmt(formatter),
        }
    }
}

impl Error for DriverError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Postgres(source) => Some(source),
            Self::Cache(source) => Some(source),
            Self::ObjectStorage(source) => Some(source),
            Self::Mailer(source) => Some(source),
            Self::Shutdown(source) => Some(source),
        }
    }
}
