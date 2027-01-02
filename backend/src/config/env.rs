use std::{
    collections::HashMap,
    env::{self, VarError},
    error::Error,
    fmt,
    fs::File,
    io::{self, Read},
    net::SocketAddr,
    path::Path,
    str::FromStr,
    time::Duration,
};

use crate::domain::{
    contracts::validator::env::EnvValidator,
    models::{
        AppEnv, CacheBackend, SmtpRelay,
        logger::{Format, Level},
    },
};
use crate::infrastructure::validator::env::EnvironmentValidator;

const POSTGRES_HOST: &str = "MAYOTEE_BE_POSTGRES_HOST";
const POSTGRES_PORT: &str = "MAYOTEE_BE_POSTGRES_PORT";
const POSTGRES_USERNAME: &str = "MAYOTEE_BE_POSTGRES_USERNAME";
const POSTGRES_PASSWORD: &str = "MAYOTEE_BE_POSTGRES_PASSWORD";
const POSTGRES_DATABASE: &str = "MAYOTEE_BE_POSTGRES_DATABASE";
const POSTGRES_CREATE_DATABASE: &str = "MAYOTEE_BE_POSTGRES_CREATE_DATABASE";
const POSTGRES_SSL_MODE: &str = "MAYOTEE_BE_POSTGRES_SSL_MODE";
const POSTGRES_MAX_CONNECTIONS: &str = "MAYOTEE_BE_POSTGRES_MAX_CONNECTIONS";
const POSTGRES_CONNECT_TIMEOUT: &str = "MAYOTEE_BE_POSTGRES_CONNECT_TIMEOUT_MS";
const CACHE_BACKEND: &str = "MAYOTEE_BE_CACHE_BACKEND";
const CACHE_MAX_CAPACITY: &str = "MAYOTEE_BE_CACHE_MAX_CAPACITY";
const CACHE_INDIVIDUAL_TTL: &str = "MAYOTEE_BE_CACHE_INDIVIDUAL_TTL_MS";
const CACHE_LIST_TTL: &str = "MAYOTEE_BE_CACHE_LIST_TTL_MS";
const CACHE_NAMESPACE: &str = "MAYOTEE_BE_CACHE_NAMESPACE";
const REDIS_URL: &str = "MAYOTEE_BE_REDIS_URL";
const REDIS_PASSWORD: &str = "MAYOTEE_BE_REDIS_PASSWORD";
const REDIS_DATABASE: &str = "MAYOTEE_BE_REDIS_DATABASE";
const LOGGER_FORMAT: &str = "MAYOTEE_BE_LOGGER_FORMAT";
const LOGGER_LEVEL: &str = "MAYOTEE_BE_LOGGER_LEVEL";
const AUTH_ACCESS_SECRET: &str = "MAYOTEE_BE_AUTH_ACCESS_SECRET";
const AUTH_ACCESS_TTL: &str = "MAYOTEE_BE_AUTH_ACCESS_TTL_MS";
const AUTH_REFRESH_TTL: &str = "MAYOTEE_BE_AUTH_REFRESH_TTL_MS";
const AUTH_BCRYPT_COST: &str = "MAYOTEE_BE_AUTH_BCRYPT_COST";
const AUTH_API_KEY_CACHE_TTL: &str = "MAYOTEE_BE_AUTH_API_KEY_CACHE_TTL_MS";
const HTTP_ADDR: &str = "MAYOTEE_BE_HTTP_ADDR";
const GRPC_ADDR: &str = "MAYOTEE_BE_GRPC_ADDR";
const SHUTDOWN_TIMEOUT: &str = "MAYOTEE_BE_SHUTDOWN_TIMEOUT_MS";
const PUBLIC_API_BASE_URL: &str = "MAYOTEE_BE_PUBLIC_API_BASE_URL";
const HTTP_CORS_ORIGINS: &str = "MAYOTEE_BE_HTTP_CORS_ORIGINS";
const S3_URI: &str = "MAYOTEE_BE_S3_URI";
const S3_ACCESS_KEY: &str = "MAYOTEE_BE_S3_ACCESS_KEY";
const S3_SECRET_KEY: &str = "MAYOTEE_BE_S3_SECRET_KEY";
const S3_BUCKET: &str = "MAYOTEE_BE_S3_BUCKET";
const S3_REGION: &str = "MAYOTEE_BE_S3_REGION";
const S3_BASE_URL: &str = "MAYOTEE_BE_S3_BASE_URL_REPLACE";
const S3_AVATAR_PREFIX: &str = "MAYOTEE_BE_S3_AVATAR_PREFIX";
const S3_PRESIGN_TTL: &str = "MAYOTEE_BE_S3_PRESIGN_TTL_MS";
const SMTP_SERVER_0: &str = "MAYOTEE_BE_SMTP_SERVER_0";
const SMTP_PORT_0: &str = "MAYOTEE_BE_SMTP_PORT_0";
const SMTP_LOGIN_0: &str = "MAYOTEE_BE_SMTP_LOGIN_0";
const SMTP_PASSWORD_0: &str = "MAYOTEE_BE_SMTP_PASSWORD_0";
const SMTP_SERVER_1: &str = "MAYOTEE_BE_SMTP_SERVER_1";
const SMTP_PORT_1: &str = "MAYOTEE_BE_SMTP_PORT_1";
const SMTP_LOGIN_1: &str = "MAYOTEE_BE_SMTP_LOGIN_1";
const SMTP_PASSWORD_1: &str = "MAYOTEE_BE_SMTP_PASSWORD_1";
const SMTP_FROM: &str = "MAYOTEE_BE_SMTP_FROM";
const EMAIL_VERIF_OTP_EXPIRY: &str = "MAYOTEE_BE_EMAIL_VERIF_OTP_EXPIRY";
const EMAIL_VERIF_OTP_RESEND_AFTER: &str = "MAYOTEE_BE_EMAIL_VERIF_OTP_RESEND_AFTER";
const EMAIL_VERIF_OTP_SECRET: &str = "MAYOTEE_BE_EMAIL_VERIF_OTP_SECRET";
const PASSWORD_RESET_OTP_EXPIRY: &str = "MAYOTEE_BE_PASSWORD_RESET_OTP_EXPIRY";
const PASSWORD_RESET_OTP_RESEND_AFTER: &str = "MAYOTEE_BE_PASSWORD_RESET_OTP_RESEND_AFTER";

const DEFAULT_LOGGER_FORMAT: &str = "plain";
const DEFAULT_LOGGER_LEVEL: &str = "INFO";
const DEFAULT_POSTGRES_HOST: &str = "127.0.0.1";
const DEFAULT_POSTGRES_PORT: &str = "5432";
const DEFAULT_POSTGRES_DATABASE: &str = "mayotee";
const DEFAULT_POSTGRES_CREATE_DATABASE: &str = "false";
const DEFAULT_POSTGRES_SSL_MODE: &str = "prefer";
const DEFAULT_POSTGRES_MAX_CONNECTIONS: &str = "10";
const DEFAULT_POSTGRES_CONNECT_TIMEOUT: &str = "10000";
const DEFAULT_CACHE_BACKEND: &str = "moka";
const DEFAULT_CACHE_MAX_CAPACITY: &str = "10000";
const DEFAULT_CACHE_INDIVIDUAL_TTL: &str = "60000";
const DEFAULT_CACHE_LIST_TTL: &str = "10000";
const DEFAULT_CACHE_NAMESPACE: &str = "mayotee:v1";
const DEFAULT_REDIS_URL: &str = "redis://127.0.0.1:6379";
const DEFAULT_REDIS_PASSWORD: &str = "";
const DEFAULT_REDIS_DATABASE: &str = "0";
const DEFAULT_AUTH_ACCESS_TTL: &str = "900000";
const DEFAULT_AUTH_REFRESH_TTL: &str = "86400000";
const DEFAULT_AUTH_BCRYPT_COST: &str = "12";
const DEFAULT_AUTH_API_KEY_CACHE_TTL: &str = "60000";
const DEFAULT_HTTP_ADDR: &str = "0.0.0.0:8080";
const DEFAULT_GRPC_ADDR: &str = "0.0.0.0:9090";
const DEFAULT_SHUTDOWN_TIMEOUT: &str = "15000";
const DEFAULT_PUBLIC_API_BASE_URL: &str = "";
const DEFAULT_HTTP_CORS_ORIGINS: &str = "";
const DEFAULT_S3_URI: &str = "";
const DEFAULT_S3_ACCESS_KEY: &str = "";
const DEFAULT_S3_SECRET_KEY: &str = "";
const DEFAULT_S3_BUCKET: &str = "";
const DEFAULT_S3_REGION: &str = "us-east-1";
const DEFAULT_S3_BASE_URL: &str = "";
const DEFAULT_S3_AVATAR_PREFIX: &str = "avatars";
const DEFAULT_S3_PRESIGN_TTL: &str = "3600000";
const DEFAULT_SMTP_SERVER: &str = "";
const DEFAULT_SMTP_PORT: &str = "587";
const DEFAULT_SMTP_LOGIN: &str = "";
const DEFAULT_SMTP_PASSWORD: &str = "";
const DEFAULT_SMTP_FROM: &str = "";
const DEFAULT_EMAIL_VERIF_OTP_EXPIRY: &str = "5m";
const DEFAULT_EMAIL_VERIF_OTP_RESEND_AFTER: &str = "20s";
const DEFAULT_EMAIL_VERIF_OTP_SECRET: &str = "";
const DEFAULT_PASSWORD_RESET_OTP_EXPIRY: &str = "10m";
const DEFAULT_PASSWORD_RESET_OTP_RESEND_AFTER: &str = "30s";

/// Load an optional `.env` from the working directory.
pub fn load() -> Result<AppEnv, LoadError> {
    load_from_path(".env")
}

/// Parse only the supplied environment file, ignoring process environment values.
pub fn load_file(path: impl AsRef<Path>) -> Result<AppEnv, LoadError> {
    let values = read_dotenv(path.as_ref())?;
    from_sources(&values, |_| Ok(None))
}

/// Same as `load`, with an explicit optional `.env` path for tooling or deployment.
pub fn load_from_path(path: impl AsRef<Path>) -> Result<AppEnv, LoadError> {
    let values = read_dotenv(path.as_ref())?;
    from_sources(&values, |name| match env::var(name) {
        Ok(value) => Ok(Some(value)),
        Err(VarError::NotPresent) => Ok(None),
        Err(VarError::NotUnicode(_)) => Err(LoadError::Variable {
            name,
            reason: "must contain valid Unicode",
        }),
    })
}

fn read_dotenv(path: &Path) -> Result<HashMap<String, String>, LoadError> {
    match File::open(path) {
        Ok(file) => parse_dotenv(file),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(HashMap::new()),
        Err(source) => Err(LoadError::DotenvIo(source)),
    }
}

fn parse_dotenv(reader: impl Read) -> Result<HashMap<String, String>, LoadError> {
    dotenvy::from_read_iter(reader)
        .map(|entry| {
            entry.map_err(|error| match error {
                dotenvy::Error::Io(source) => LoadError::DotenvIo(source),
                _ => LoadError::DotenvSyntax,
            })
        })
        .collect()
}

/// Parse configuration from file values and an explicit process lookup.
///
/// Keeping the lookup injectable makes configuration parsing deterministic in
/// tests without mutating process-global environment variables.
pub fn from_sources(
    values: &HashMap<String, String>,
    process: impl Fn(&'static str) -> Result<Option<String>, LoadError>,
) -> Result<AppEnv, LoadError> {
    let get = |name: &'static str, default: &'static str| -> Result<String, LoadError> {
        Ok(process(name)?
            .or_else(|| values.get(name).cloned())
            .unwrap_or_else(|| default.to_owned()))
    };
    let flag = |name: &'static str, value: String| -> Result<bool, LoadError> {
        match value.trim() {
            "true" => Ok(true),
            "false" => Ok(false),
            _ => Err(LoadError::Variable {
                name,
                reason: "must be true or false",
            }),
        }
    };

    let logger_format = parse_enum::<Format>(
        LOGGER_FORMAT,
        get(LOGGER_FORMAT, DEFAULT_LOGGER_FORMAT)?,
        "must be plain or json",
    )?;
    let logger_level = parse_enum::<Level>(
        LOGGER_LEVEL,
        get(LOGGER_LEVEL, DEFAULT_LOGGER_LEVEL)?,
        "must be NONE, ERROR, WARN, INFO, or DEBUG",
    )?;

    let postgres_port = parse_u16(POSTGRES_PORT, get(POSTGRES_PORT, DEFAULT_POSTGRES_PORT)?)?;
    let postgres_create_database = flag(
        POSTGRES_CREATE_DATABASE,
        get(POSTGRES_CREATE_DATABASE, DEFAULT_POSTGRES_CREATE_DATABASE)?,
    )?;
    let postgres_max_connections = parse_u32(
        POSTGRES_MAX_CONNECTIONS,
        get(POSTGRES_MAX_CONNECTIONS, DEFAULT_POSTGRES_MAX_CONNECTIONS)?,
    )?;
    let postgres_connect_timeout = parse_ms_duration(
        POSTGRES_CONNECT_TIMEOUT,
        get(POSTGRES_CONNECT_TIMEOUT, DEFAULT_POSTGRES_CONNECT_TIMEOUT)?,
    )?;

    let cache_backend = parse_enum::<CacheBackend>(
        CACHE_BACKEND,
        get(CACHE_BACKEND, DEFAULT_CACHE_BACKEND)?,
        "must be moka or redis",
    )?;
    let cache_max_capacity = parse_u64(
        CACHE_MAX_CAPACITY,
        get(CACHE_MAX_CAPACITY, DEFAULT_CACHE_MAX_CAPACITY)?,
    )?;
    let cache_individual_ttl = parse_ms_duration(
        CACHE_INDIVIDUAL_TTL,
        get(CACHE_INDIVIDUAL_TTL, DEFAULT_CACHE_INDIVIDUAL_TTL)?,
    )?;
    let cache_list_ttl =
        parse_ms_duration(CACHE_LIST_TTL, get(CACHE_LIST_TTL, DEFAULT_CACHE_LIST_TTL)?)?;
    let redis_password_value = get(REDIS_PASSWORD, DEFAULT_REDIS_PASSWORD)?;
    let redis_database = parse_u32(REDIS_DATABASE, get(REDIS_DATABASE, DEFAULT_REDIS_DATABASE)?)?;

    let auth_access_ttl = parse_ms_duration(
        AUTH_ACCESS_TTL,
        get(AUTH_ACCESS_TTL, DEFAULT_AUTH_ACCESS_TTL)?,
    )?;
    let auth_refresh_ttl = parse_ms_duration(
        AUTH_REFRESH_TTL,
        get(AUTH_REFRESH_TTL, DEFAULT_AUTH_REFRESH_TTL)?,
    )?;
    let auth_bcrypt_cost = parse_u32(
        AUTH_BCRYPT_COST,
        get(AUTH_BCRYPT_COST, DEFAULT_AUTH_BCRYPT_COST)?,
    )?;
    let auth_api_key_cache_ttl = parse_ms_duration(
        AUTH_API_KEY_CACHE_TTL,
        get(AUTH_API_KEY_CACHE_TTL, DEFAULT_AUTH_API_KEY_CACHE_TTL)?,
    )?;

    let http_addr = parse_socket_addr(HTTP_ADDR, get(HTTP_ADDR, DEFAULT_HTTP_ADDR)?)?;
    let grpc_addr = parse_socket_addr(GRPC_ADDR, get(GRPC_ADDR, DEFAULT_GRPC_ADDR)?)?;
    let shutdown_timeout = parse_ms_duration(
        SHUTDOWN_TIMEOUT,
        get(SHUTDOWN_TIMEOUT, DEFAULT_SHUTDOWN_TIMEOUT)?,
    )?;
    let http_cors_origins = get(HTTP_CORS_ORIGINS, DEFAULT_HTTP_CORS_ORIGINS)?
        .split(',')
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
        .collect();

    let relay = |server_name: &'static str,
                 port_name: &'static str,
                 login_name: &'static str,
                 password_name: &'static str|
     -> Result<Option<SmtpRelay>, LoadError> {
        let server = get(server_name, DEFAULT_SMTP_SERVER)?;
        if server.trim().is_empty() {
            return Ok(None);
        }
        let port = parse_u16(port_name, get(port_name, DEFAULT_SMTP_PORT)?)?;
        let login = get(login_name, DEFAULT_SMTP_LOGIN)?;
        let password = get(password_name, DEFAULT_SMTP_PASSWORD)?;
        Ok(Some(SmtpRelay {
            server,
            port,
            login,
            password,
        }))
    };
    let primary = relay(SMTP_SERVER_0, SMTP_PORT_0, SMTP_LOGIN_0, SMTP_PASSWORD_0)?;
    let fallback = relay(SMTP_SERVER_1, SMTP_PORT_1, SMTP_LOGIN_1, SMTP_PASSWORD_1)?;
    let smtp_relays: Vec<SmtpRelay> = primary.into_iter().chain(fallback).collect();

    let email_verif_otp_expiry = parse_human_duration(
        EMAIL_VERIF_OTP_EXPIRY,
        get(EMAIL_VERIF_OTP_EXPIRY, DEFAULT_EMAIL_VERIF_OTP_EXPIRY)?,
    )?;
    let email_verif_otp_resend_after = parse_human_duration(
        EMAIL_VERIF_OTP_RESEND_AFTER,
        get(
            EMAIL_VERIF_OTP_RESEND_AFTER,
            DEFAULT_EMAIL_VERIF_OTP_RESEND_AFTER,
        )?,
    )?;
    let password_reset_otp_expiry = parse_human_duration(
        PASSWORD_RESET_OTP_EXPIRY,
        get(PASSWORD_RESET_OTP_EXPIRY, DEFAULT_PASSWORD_RESET_OTP_EXPIRY)?,
    )?;
    let password_reset_otp_resend_after = parse_human_duration(
        PASSWORD_RESET_OTP_RESEND_AFTER,
        get(
            PASSWORD_RESET_OTP_RESEND_AFTER,
            DEFAULT_PASSWORD_RESET_OTP_RESEND_AFTER,
        )?,
    )?;

    let env = AppEnv {
        logger_format,
        logger_level,
        postgres_host: get(POSTGRES_HOST, DEFAULT_POSTGRES_HOST)?,
        postgres_port,
        postgres_username: get(POSTGRES_USERNAME, "")?,
        postgres_password: get(POSTGRES_PASSWORD, "")?,
        postgres_database: get(POSTGRES_DATABASE, DEFAULT_POSTGRES_DATABASE)?,
        postgres_create_database,
        postgres_ssl_mode: get(POSTGRES_SSL_MODE, DEFAULT_POSTGRES_SSL_MODE)?,
        postgres_max_connections,
        postgres_connect_timeout,
        cache_backend,
        cache_max_capacity,
        cache_individual_ttl,
        cache_list_ttl,
        cache_namespace: get(CACHE_NAMESPACE, DEFAULT_CACHE_NAMESPACE)?,
        redis_url: get(REDIS_URL, DEFAULT_REDIS_URL)?,
        redis_password: (!redis_password_value.is_empty()).then_some(redis_password_value),
        redis_database,
        auth_access_secret: get(AUTH_ACCESS_SECRET, "")?,
        auth_access_ttl,
        auth_refresh_ttl,
        auth_bcrypt_cost,
        auth_api_key_cache_ttl,
        smtp_relays,
        smtp_from: get(SMTP_FROM, DEFAULT_SMTP_FROM)?,
        email_verif_otp_expiry,
        email_verif_otp_resend_after,
        email_verif_otp_secret: get(EMAIL_VERIF_OTP_SECRET, DEFAULT_EMAIL_VERIF_OTP_SECRET)?,
        password_reset_otp_expiry,
        password_reset_otp_resend_after,
        http_addr,
        grpc_addr,
        shutdown_timeout,
        public_api_base_url: get(PUBLIC_API_BASE_URL, DEFAULT_PUBLIC_API_BASE_URL)?,
        http_cors_origins,
        s3_uri: get(S3_URI, DEFAULT_S3_URI)?,
        s3_access_key: get(S3_ACCESS_KEY, DEFAULT_S3_ACCESS_KEY)?,
        s3_secret_key: get(S3_SECRET_KEY, DEFAULT_S3_SECRET_KEY)?,
        s3_bucket: get(S3_BUCKET, DEFAULT_S3_BUCKET)?,
        s3_region: get(S3_REGION, DEFAULT_S3_REGION)?,
        s3_base_url_replace: get(S3_BASE_URL, DEFAULT_S3_BASE_URL)?,
        s3_base_prefix: String::new(),
        s3_avatar_prefix: get(S3_AVATAR_PREFIX, DEFAULT_S3_AVATAR_PREFIX)?,
        s3_presign_ttl: parse_ms_duration(
            S3_PRESIGN_TTL,
            get(S3_PRESIGN_TTL, DEFAULT_S3_PRESIGN_TTL)?,
        )?,
    };

    EnvironmentValidator::new()
        .validate(env)
        .map_err(|error| LoadError::Variable {
            name: error.field,
            reason: error.reason,
        })
}

fn parse_enum<T: FromStr>(
    name: &'static str,
    value: String,
    reason: &'static str,
) -> Result<T, LoadError> {
    value
        .parse::<T>()
        .map_err(|_| LoadError::Variable { name, reason })
}

fn parse_u16(name: &'static str, value: String) -> Result<u16, LoadError> {
    value.parse::<u16>().map_err(|_| LoadError::Variable {
        name,
        reason: "must be an integer from 1 to 65535",
    })
}

fn parse_u32(name: &'static str, value: String) -> Result<u32, LoadError> {
    value.parse::<u32>().map_err(|_| LoadError::Variable {
        name,
        reason: "must be a positive integer fitting in 32 bits",
    })
}

fn parse_u64(name: &'static str, value: String) -> Result<u64, LoadError> {
    value.parse::<u64>().map_err(|_| LoadError::Variable {
        name,
        reason: "must be a positive integer",
    })
}

fn parse_ms_duration(name: &'static str, value: String) -> Result<Duration, LoadError> {
    let millis = parse_u64(name, value)?;
    Ok(Duration::from_millis(millis))
}

fn parse_human_duration(name: &'static str, value: String) -> Result<Duration, LoadError> {
    let value = value.trim();
    let (number, multiplier) = if let Some(number) = value.strip_suffix("ms") {
        (number, 1_u64)
    } else if let Some(number) = value.strip_suffix('s') {
        (number, 1_000)
    } else if let Some(number) = value.strip_suffix('m') {
        (number, 60_000)
    } else if let Some(number) = value.strip_suffix('h') {
        (number, 3_600_000)
    } else {
        return Err(LoadError::Variable {
            name,
            reason: "must use a duration such as 30s, 5m, or 1h",
        });
    };
    let millis = number
        .parse::<u64>()
        .ok()
        .and_then(|number| number.checked_mul(multiplier))
        .ok_or(LoadError::Variable {
            name,
            reason: "must be a positive duration such as 30s, 5m, or 1h",
        })?;
    Ok(Duration::from_millis(millis))
}

fn parse_socket_addr(name: &'static str, value: String) -> Result<SocketAddr, LoadError> {
    value
        .parse::<SocketAddr>()
        .map_err(|_| LoadError::Variable {
            name,
            reason: "must be a socket address such as 0.0.0.0:8080",
        })
}

/// Configuration errors never carry rejected values or raw `.env` source lines.
#[derive(Debug)]
pub enum LoadError {
    DotenvIo(io::Error),
    DotenvSyntax,
    Variable {
        name: &'static str,
        reason: &'static str,
    },
}

impl fmt::Display for LoadError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DotenvIo(_) => formatter.write_str("could not read the environment file"),
            Self::DotenvSyntax => formatter.write_str("environment file contains an invalid entry"),
            Self::Variable { name, reason } => write!(formatter, "{name} {reason}"),
        }
    }
}

impl Error for LoadError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::DotenvIo(source) => Some(source),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base() -> HashMap<String, String> {
        HashMap::from([
            (POSTGRES_USERNAME.to_owned(), "user".to_owned()),
            (POSTGRES_PASSWORD.to_owned(), "secret".to_owned()),
            (AUTH_ACCESS_SECRET.to_owned(), "secret".to_owned()),
        ])
    }

    fn parse(values: &HashMap<String, String>) -> Result<AppEnv, LoadError> {
        from_sources(values, |_| Ok(None))
    }

    #[test]
    fn defaults_are_typed_and_storage_is_optional() {
        let env = parse(&base()).expect("default configuration");
        assert_eq!(env.logger_format, Format::Plain);
        assert_eq!(env.logger_level, Level::Info);
        assert_eq!(env.postgres_port, 5432);
        assert_eq!(env.postgres_database, "mayotee");
        assert_eq!(env.cache_backend, CacheBackend::Moka);
        assert_eq!(env.http_addr, "0.0.0.0:8080".parse().unwrap());
        assert_eq!(env.grpc_addr, "0.0.0.0:9090".parse().unwrap());
        assert!(!env.s3_enabled());
        assert!(env.s3_uri.is_empty());
    }

    #[test]
    fn process_values_override_file_values() {
        let mut values = base();
        values.insert(POSTGRES_HOST.to_owned(), "file-host".to_owned());
        let env = from_sources(&values, |name| match name {
            POSTGRES_HOST => Ok(Some("process-host".to_owned())),
            _ => Ok(None),
        })
        .expect("overridden configuration");
        assert_eq!(env.postgres_host, "process-host");
    }

    #[test]
    fn validation_returns_safe_field_errors() {
        let mut values = base();
        values.insert(POSTGRES_PORT.to_owned(), "0".to_owned());
        assert!(matches!(
            parse(&values),
            Err(LoadError::Variable {
                name: "postgres_port",
                ..
            })
        ));
        let mut values = base();
        values.remove(AUTH_ACCESS_SECRET);
        assert!(matches!(
            parse(&values),
            Err(LoadError::Variable {
                name: "auth_access_secret",
                ..
            })
        ));
    }

    #[test]
    fn s3_base_url_is_split_by_validation() {
        let mut values = base();
        values.extend([
            (S3_URI.to_owned(), "http://127.0.0.1:9000".to_owned()),
            (
                S3_BASE_URL.to_owned(),
                "https://gateway.test/storage".to_owned(),
            ),
            (S3_ACCESS_KEY.to_owned(), "key".to_owned()),
            (S3_SECRET_KEY.to_owned(), "secret".to_owned()),
            (S3_BUCKET.to_owned(), "mayotee".to_owned()),
        ]);
        let env = parse(&values).expect("configured storage");
        assert_eq!(env.s3_base_url_replace, "https://gateway.test");
        assert_eq!(env.s3_base_prefix, "/storage");
        assert_eq!(env.s3_avatar_prefix, "avatars");
    }

    #[test]
    fn cors_origins_are_normalized_and_deduplicated() {
        let mut values = base();
        values.insert(
            HTTP_CORS_ORIGINS.to_owned(),
            "https://app.test, http://localhost:5173, https://app.test/".to_owned(),
        );
        let env = parse(&values).expect("valid cors");
        assert_eq!(
            env.http_cors_origins,
            vec!["https://app.test", "http://localhost:5173"]
        );
    }
}
