use backend::{
    config::env::{LoadError, from_sources},
    domain::models::{
        CacheBackend,
        logger::{Format, Level},
    },
};
use std::collections::HashMap;

fn base() -> HashMap<String, String> {
    HashMap::from([
        ("MAYOTEE_BE_POSTGRES_USERNAME".to_owned(), "user".to_owned()),
        (
            "MAYOTEE_BE_POSTGRES_PASSWORD".to_owned(),
            "secret".to_owned(),
        ),
        (
            "MAYOTEE_BE_AUTH_ACCESS_SECRET".to_owned(),
            "secret".to_owned(),
        ),
    ])
}

fn parse(values: &HashMap<String, String>) -> Result<backend::domain::models::AppEnv, LoadError> {
    from_sources(values, |_| Ok(None))
}

fn field(result: Result<backend::domain::models::AppEnv, LoadError>) -> String {
    match result {
        Err(LoadError::Variable { name, .. }) => name.to_owned(),
        Ok(_) => panic!("expected configuration failure"),
        Err(other) => panic!("unexpected error {other}"),
    }
}

#[test]
fn defaults_are_typed_and_optional_capabilities_are_disabled() {
    let env = parse(&base()).unwrap();
    assert_eq!(env.logger_format, Format::Plain);
    assert_eq!(env.logger_level, Level::Info);
    assert_eq!(env.postgres_port, 5432);
    assert_eq!(env.cache_backend, CacheBackend::Moka);
    assert!(!env.s3_enabled());
    assert!(!env.email_verification_enabled());
    assert_eq!(env.http_addr, "0.0.0.0:8080".parse().unwrap());
    assert_eq!(env.grpc_addr, "0.0.0.0:9090".parse().unwrap());
}

#[test]
fn process_values_override_file_values_and_validation_errors_name_the_field() {
    let mut values = base();
    values.insert("MAYOTEE_BE_POSTGRES_HOST".into(), "file-host".into());
    let env = from_sources(&values, |name| match name {
        "MAYOTEE_BE_POSTGRES_HOST" => Ok(Some("process-host".into())),
        _ => Ok(None),
    })
    .unwrap();
    assert_eq!(env.postgres_host, "process-host");
    assert_eq!(
        field(parse(&HashMap::from([
            ("MAYOTEE_BE_POSTGRES_USERNAME".into(), "user".into()),
            ("MAYOTEE_BE_POSTGRES_PASSWORD".into(), "secret".into()),
            ("MAYOTEE_BE_AUTH_ACCESS_SECRET".into(), "secret".into()),
            ("MAYOTEE_BE_POSTGRES_PORT".into(), "0".into()),
        ]))),
        "postgres_port"
    );
    let mut missing = base();
    missing.remove("MAYOTEE_BE_AUTH_ACCESS_SECRET");
    assert_eq!(field(parse(&missing)), "auth_access_secret");
}

#[test]
fn s3_base_url_is_split_and_cors_origins_are_normalized() {
    let mut values = base();
    values.extend([
        ("MAYOTEE_BE_S3_URI".into(), "http://127.0.0.1:9000".into()),
        (
            "MAYOTEE_BE_S3_BASE_URL_REPLACE".into(),
            "https://gateway.test/storage".into(),
        ),
        ("MAYOTEE_BE_S3_ACCESS_KEY".into(), "key".into()),
        ("MAYOTEE_BE_S3_SECRET_KEY".into(), "secret".into()),
        ("MAYOTEE_BE_S3_BUCKET".into(), "mayotee".into()),
        (
            "MAYOTEE_BE_HTTP_CORS_ORIGINS".into(),
            "https://app.test, http://localhost:5173, https://app.test/".into(),
        ),
    ]);
    let env = parse(&values).unwrap();
    assert_eq!(env.s3_base_url_replace, "https://gateway.test");
    assert_eq!(env.s3_base_prefix, "/storage");
    assert_eq!(
        env.http_cors_origins,
        vec!["https://app.test", "http://localhost:5173"]
    );
}

#[test]
fn redis_password_database_and_cache_namespace_are_parsed() {
    let mut values = base();
    values.extend([
        ("MAYOTEE_BE_REDIS_PASSWORD".into(), "secret-auth".into()),
        ("MAYOTEE_BE_REDIS_DATABASE".into(), "3".into()),
        (
            "MAYOTEE_BE_CACHE_NAMESPACE".into(),
            "mayotee_test:v1".into(),
        ),
    ]);
    let env = parse(&values).unwrap();
    assert_eq!(env.redis_password.as_deref(), Some("secret-auth"));
    assert_eq!(env.redis_database, 3);
    assert_eq!(env.cache_namespace, "mayotee_test:v1");

    let defaults = parse(&base()).unwrap();
    assert!(defaults.redis_password.is_none());
    assert_eq!(defaults.redis_database, 0);
    assert_eq!(defaults.cache_namespace, "mayotee:v1");
}

#[test]
fn invalid_redis_database_reports_only_the_field_name() {
    let mut values = base();
    values.insert("MAYOTEE_BE_REDIS_DATABASE".into(), "not-a-number".into());
    assert_eq!(field(parse(&values)), "MAYOTEE_BE_REDIS_DATABASE");
    values.insert("MAYOTEE_BE_REDIS_DATABASE".into(), "-1".into());
    assert_eq!(field(parse(&values)), "MAYOTEE_BE_REDIS_DATABASE");
}

#[test]
fn grpc_address_is_parsed_and_invalid_values_name_the_field() {
    let mut values = base();
    values.insert("MAYOTEE_BE_GRPC_ADDR".into(), "127.0.0.1:9091".into());
    let env = parse(&values).unwrap();
    assert_eq!(env.grpc_addr, "127.0.0.1:9091".parse().unwrap());

    values.insert("MAYOTEE_BE_GRPC_ADDR".into(), "not-an-address".into());
    assert_eq!(field(parse(&values)), "MAYOTEE_BE_GRPC_ADDR");
}
