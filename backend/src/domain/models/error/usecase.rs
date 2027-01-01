use std::{error::Error as StdError, fmt};

use super::{PasswordError, RepositoryError, TokenError};

/// Application failures preserve the classification of the capability that failed.
#[derive(Debug)]
pub enum UsecaseError {
    BadArgs,
    Repository(RepositoryError),
    Password(PasswordError),
    Token(TokenError),
    Forbidden,
    Unauthorized,
    Database(sqlx::Error),
}

impl UsecaseError {
    pub const fn code(&self) -> &'static str {
        match self {
            Self::BadArgs => "BAD_ARGS",
            Self::Repository(error) => error.code(),
            Self::Password(error) => error.code(),
            Self::Token(error) => error.code(),
            Self::Forbidden => "FORBIDDEN",
            Self::Unauthorized => "UNAUTHORIZED",
            Self::Database(_) => "DATABASE_FAILURE",
        }
    }
}

impl fmt::Display for UsecaseError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadArgs => formatter.write_str("invalid arguments"),
            Self::Repository(error) => error.fmt(formatter),
            Self::Password(error) => error.fmt(formatter),
            Self::Token(error) => error.fmt(formatter),
            Self::Forbidden => formatter.write_str("permission is required for this operation"),
            Self::Unauthorized => formatter.write_str("the request is not authenticated"),
            Self::Database(error) => write!(formatter, "database operation failed: {error}"),
        }
    }
}

impl StdError for UsecaseError {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        match self {
            Self::Repository(error) => Some(error),
            Self::Password(error) => Some(error),
            Self::Token(error) => Some(error),
            Self::Database(error) => Some(error),
            Self::BadArgs | Self::Forbidden | Self::Unauthorized => None,
        }
    }
}

impl From<RepositoryError> for UsecaseError {
    fn from(error: RepositoryError) -> Self {
        Self::Repository(error)
    }
}

impl From<PasswordError> for UsecaseError {
    fn from(error: PasswordError) -> Self {
        Self::Password(error)
    }
}

impl From<TokenError> for UsecaseError {
    fn from(error: TokenError) -> Self {
        Self::Token(error)
    }
}

impl From<sqlx::Error> for UsecaseError {
    fn from(error: sqlx::Error) -> Self {
        Self::Database(error)
    }
}
