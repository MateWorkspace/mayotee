use crate::domain::{
    contracts::validator::env::{EnvValidationError, EnvValidator},
    models::AppEnv,
};

/// Validates the runtime environment after loading and fills normalized values
/// such as URL origins and folder prefixes.
#[derive(Clone, Copy, Debug, Default)]
pub struct EnvironmentValidator;

impl EnvironmentValidator {
    pub const fn new() -> Self {
        Self
    }

    fn error(field: &'static str, reason: &'static str) -> EnvValidationError {
        EnvValidationError { field, reason }
    }

    fn nonblank<'a>(
        &self,
        field: &'static str,
        value: &'a str,
    ) -> Result<&'a str, EnvValidationError> {
        let value = value.trim();
        if value.is_empty() {
            Err(Self::error(field, "must not be blank"))
        } else {
            Ok(value)
        }
    }

    fn positive_duration(
        field: &'static str,
        value: std::time::Duration,
    ) -> Result<(), EnvValidationError> {
        if value.is_zero() {
            Err(Self::error(field, "must be greater than zero"))
        } else {
            Ok(())
        }
    }

    fn host_url(&self, field: &'static str, value: &str) -> Result<String, EnvValidationError> {
        let parsed = url::Url::parse(value.trim())
            .map_err(|_| Self::error(field, "must be an absolute http(s) URL"))?;
        if !matches!(parsed.scheme(), "http" | "https")
            || parsed.host_str().is_none()
            || parsed.cannot_be_a_base()
        {
            return Err(Self::error(field, "must be an absolute http(s) URL"));
        }
        if parsed.path() != "/" || parsed.query().is_some() || parsed.fragment().is_some() {
            return Err(Self::error(
                field,
                "must not carry a path, query, or fragment",
            ));
        }
        Ok(parsed.origin().ascii_serialization())
    }

    fn public_url(&self, field: &'static str, value: &str) -> Result<String, EnvValidationError> {
        if value.trim().is_empty() {
            return Ok(String::new());
        }
        let parsed = url::Url::parse(value.trim())
            .map_err(|_| Self::error(field, "must be an absolute http(s) URL"))?;
        if !matches!(parsed.scheme(), "http" | "https")
            || parsed.host_str().is_none()
            || parsed.cannot_be_a_base()
            || !parsed.username().is_empty()
            || parsed.password().is_some()
            || parsed.query().is_some()
            || parsed.fragment().is_some()
        {
            return Err(Self::error(field, "must be an absolute http(s) URL"));
        }
        Ok(parsed.as_str().trim_end_matches('/').to_owned())
    }

    fn base_url(
        &self,
        field: &'static str,
        value: &str,
    ) -> Result<(String, String), EnvValidationError> {
        if value.trim().is_empty() {
            return Ok((String::new(), String::new()));
        }
        let parsed = url::Url::parse(value.trim())
            .map_err(|_| Self::error(field, "must be an absolute http(s) URL"))?;
        if !matches!(parsed.scheme(), "http" | "https")
            || parsed.host_str().is_none()
            || !parsed.username().is_empty()
            || parsed.password().is_some()
        {
            return Err(Self::error(field, "must be an absolute http(s) URL"));
        }
        if parsed.query().is_some() || parsed.fragment().is_some() {
            return Err(Self::error(field, "must not carry a query or fragment"));
        }
        Ok((
            parsed.origin().ascii_serialization(),
            parsed.path().trim_end_matches('/').to_owned(),
        ))
    }

    fn cors_origins(&self, values: Vec<String>) -> Result<Vec<String>, EnvValidationError> {
        let mut origins = Vec::new();
        for raw in values {
            let raw = raw.trim();
            if raw.is_empty() {
                continue;
            }
            let parsed = url::Url::parse(raw).map_err(|_| {
                Self::error(
                    "http_cors_origins",
                    "must be comma-separated absolute origins such as https://example.test",
                )
            })?;
            if !matches!(parsed.scheme(), "http" | "https")
                || parsed.host_str().is_none()
                || parsed.path() != "/"
                || parsed.query().is_some()
                || parsed.fragment().is_some()
                || !parsed.username().is_empty()
                || parsed.password().is_some()
            {
                return Err(Self::error(
                    "http_cors_origins",
                    "must be comma-separated absolute origins such as https://example.test",
                ));
            }
            let origin = parsed.origin().ascii_serialization();
            if !origins.contains(&origin) {
                origins.push(origin);
            }
        }
        Ok(origins)
    }

    fn folder(field: &'static str, value: &str) -> Result<String, EnvValidationError> {
        let value = value.trim_matches('/').to_owned();
        if value.is_empty() {
            Err(Self::error(field, "must name a folder such as avatars"))
        } else {
            Ok(value)
        }
    }

    fn bucket_name(value: &str) -> Result<String, EnvValidationError> {
        if value.is_empty() {
            return Ok(String::new());
        }
        let length_ok = (3..=63).contains(&value.len());
        let chars_ok = value.chars().all(|character| {
            character.is_ascii_lowercase() || character.is_ascii_digit() || character == '-'
        });
        let ends_ok = |character: Option<char>| matches!(character, Some(character) if character.is_ascii_alphanumeric());
        if !length_ok
            || !chars_ok
            || !ends_ok(value.chars().next())
            || !ends_ok(value.chars().last())
        {
            return Err(Self::error(
                "s3_bucket",
                "must be 3-63 lowercase letters, digits, or hyphens, starting and ending alphanumeric",
            ));
        }
        Ok(value.to_owned())
    }

    fn mailbox(field: &'static str, value: &str) -> Result<String, EnvValidationError> {
        let value = value.trim();
        let mut parts = value.split('@');
        let local = parts.next().unwrap_or_default();
        let domain = parts.next().unwrap_or_default();
        if local.is_empty()
            || domain.is_empty()
            || parts.next().is_some()
            || value.chars().any(char::is_whitespace)
            || !domain.contains('.')
        {
            return Err(Self::error(
                field,
                "must be an email address such as noreply@example.com",
            ));
        }
        Ok(value.to_owned())
    }
}

impl EnvValidator for EnvironmentValidator {
    fn validate(&self, env: AppEnv) -> Result<AppEnv, EnvValidationError> {
        let mut env = env;

        self.nonblank("postgres_host", &env.postgres_host)?;
        if env.postgres_port == 0 {
            return Err(Self::error(
                "postgres_port",
                "must be an integer from 1 to 65535",
            ));
        }
        self.nonblank("postgres_username", &env.postgres_username)?;
        self.nonblank("postgres_password", &env.postgres_password)?;
        self.nonblank("postgres_database", &env.postgres_database)?;
        if !matches!(
            env.postgres_ssl_mode.as_str(),
            "disable" | "allow" | "prefer" | "require" | "verify-ca" | "verify-full"
        ) {
            return Err(Self::error(
                "postgres_ssl_mode",
                "must be disable, allow, prefer, require, verify-ca, or verify-full",
            ));
        }
        if env.postgres_max_connections == 0 {
            return Err(Self::error(
                "postgres_max_connections",
                "must be a positive integer",
            ));
        }
        for (field, duration) in [
            ("postgres_connect_timeout", env.postgres_connect_timeout),
            ("cache_individual_ttl", env.cache_individual_ttl),
            ("cache_list_ttl", env.cache_list_ttl),
            ("auth_access_ttl", env.auth_access_ttl),
            ("auth_refresh_ttl", env.auth_refresh_ttl),
            ("auth_api_key_cache_ttl", env.auth_api_key_cache_ttl),
            ("shutdown_timeout", env.shutdown_timeout),
            ("s3_presign_ttl", env.s3_presign_ttl),
        ] {
            Self::positive_duration(field, duration)?;
        }
        if env.cache_max_capacity == 0 {
            return Err(Self::error(
                "cache_max_capacity",
                "must be a positive integer",
            ));
        }
        self.nonblank("auth_access_secret", &env.auth_access_secret)?;
        self.nonblank("cache_namespace", &env.cache_namespace)?;
        if env.auth_bcrypt_cost == 0 {
            return Err(Self::error(
                "auth_bcrypt_cost",
                "must be a positive integer",
            ));
        }
        if env.cache_backend == crate::domain::models::CacheBackend::Redis {
            self.nonblank("redis_url", &env.redis_url)?;
        }

        env.public_api_base_url =
            self.public_url("public_api_base_url", &env.public_api_base_url)?;
        env.http_cors_origins = self.cors_origins(env.http_cors_origins)?;

        let s3_enabled = !env.s3_uri.trim().is_empty();
        if s3_enabled {
            env.s3_uri = self.host_url("s3_uri", &env.s3_uri)?;
            self.nonblank("s3_access_key", &env.s3_access_key)?;
            self.nonblank("s3_secret_key", &env.s3_secret_key)?;
            self.nonblank("s3_bucket", &env.s3_bucket)?;
            env.s3_bucket = Self::bucket_name(env.s3_bucket.trim())?;
            self.nonblank("s3_region", &env.s3_region)?;
            let (base, prefix) = self.base_url("s3_base_url_replace", &env.s3_base_url_replace)?;
            env.s3_base_url_replace = base;
            if !prefix.is_empty() {
                env.s3_base_prefix = prefix;
            }
            env.s3_avatar_prefix = Self::folder("s3_avatar_prefix", &env.s3_avatar_prefix)?;
        }

        if !env.smtp_relays.is_empty() {
            for relay in &env.smtp_relays {
                self.nonblank("smtp_server", &relay.server)?;
                if relay.port == 0 {
                    return Err(Self::error(
                        "smtp_port",
                        "must be an integer from 1 to 65535",
                    ));
                }
                self.nonblank("smtp_login", &relay.login)?;
                if relay.password.is_empty() {
                    return Err(Self::error(
                        "smtp_password",
                        "must be supplied when the relay has a server",
                    ));
                }
            }
            env.smtp_from = Self::mailbox("smtp_from", &env.smtp_from)?;
            self.nonblank("email_verif_otp_secret", &env.email_verif_otp_secret)?;
        }

        Self::positive_duration("email_verif_otp_expiry", env.email_verif_otp_expiry)?;
        Self::positive_duration(
            "email_verif_otp_resend_after",
            env.email_verif_otp_resend_after,
        )?;
        if env.email_verif_otp_resend_after >= env.email_verif_otp_expiry {
            return Err(Self::error(
                "email_verif_otp_resend_after",
                "must be shorter than the OTP expiry",
            ));
        }
        Self::positive_duration("password_reset_otp_expiry", env.password_reset_otp_expiry)?;
        Self::positive_duration(
            "password_reset_otp_resend_after",
            env.password_reset_otp_resend_after,
        )?;
        if env.password_reset_otp_resend_after >= env.password_reset_otp_expiry {
            return Err(Self::error(
                "password_reset_otp_resend_after",
                "must be shorter than the password-reset expiry",
            ));
        }

        Ok(env)
    }
}
