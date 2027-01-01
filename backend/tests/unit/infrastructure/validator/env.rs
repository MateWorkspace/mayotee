use crate::mock::support::fixtures::env_fixture;
use backend::domain::{
    contracts::validator::{EnvValidationError, EnvValidator},
    models::{CacheBackend, SmtpRelay},
};
use backend::infrastructure::validator::EnvironmentValidator;
use std::time::Duration;

fn field(error: Result<backend::domain::models::AppEnv, EnvValidationError>) -> String {
    match error {
        Err(error) => error.field.to_owned(),
        Ok(_) => panic!("expected validation to fail"),
    }
}

#[test]
fn valid_fixture_passes_and_urls_are_normalized() {
    let mut env = env_fixture();
    env.public_api_base_url = "https://api.example.test/base/".into();
    env.http_cors_origins = vec![
        "https://app.example.test/".into(),
        "https://app.example.test".into(),
    ];
    let env = EnvironmentValidator::new().validate(env).unwrap();
    assert_eq!(env.public_api_base_url, "https://api.example.test/base");
    assert_eq!(env.http_cors_origins, vec!["https://app.example.test"]);
}

#[test]
fn required_and_numeric_rules_report_stable_fields() {
    let validator = EnvironmentValidator::new();
    let mut env = env_fixture();
    env.postgres_host = " ".into();
    assert_eq!(field(validator.validate(env)), "postgres_host");
    let mut env = env_fixture();
    env.postgres_port = 0;
    assert_eq!(field(validator.validate(env)), "postgres_port");
    let mut env = env_fixture();
    env.cache_backend = CacheBackend::Redis;
    env.redis_url = String::new();
    assert_eq!(field(validator.validate(env)), "redis_url");
    let mut env = env_fixture();
    env.auth_access_ttl = Duration::ZERO;
    assert_eq!(field(validator.validate(env)), "auth_access_ttl");
    let mut env = env_fixture();
    env.email_verif_otp_resend_after = env.email_verif_otp_expiry;
    assert_eq!(
        field(validator.validate(env)),
        "email_verif_otp_resend_after"
    );
    let mut env = env_fixture();
    env.password_reset_otp_resend_after = env.password_reset_otp_expiry;
    assert_eq!(
        field(validator.validate(env)),
        "password_reset_otp_resend_after"
    );
}

#[test]
fn optional_s3_and_smtp_validate_only_when_configured() {
    let validator = EnvironmentValidator::new();
    let mut env = env_fixture();
    env.s3_uri = "https://storage.example.test".into();
    env.s3_access_key = "key".into();
    env.s3_secret_key = "secret".into();
    env.s3_bucket = "Bad_Bucket".into();
    assert_eq!(field(validator.validate(env)), "s3_bucket");

    let mut env = env_fixture();
    env.s3_uri = "https://storage.example.test".into();
    env.s3_access_key = "key".into();
    env.s3_secret_key = "secret".into();
    env.s3_bucket = "mayotee".into();
    env.s3_base_url_replace = "https://gateway.example.test/storage".into();
    env.s3_avatar_prefix = "/avatars/".into();
    let env = validator.validate(env).unwrap();
    assert_eq!(env.s3_base_url_replace, "https://gateway.example.test");
    assert_eq!(env.s3_base_prefix, "/storage");
    assert_eq!(env.s3_avatar_prefix, "avatars");

    let mut env = env_fixture();
    env.smtp_relays.push(SmtpRelay {
        server: "smtp.example.test".into(),
        port: 587,
        login: "user".into(),
        password: "secret".into(),
    });
    env.smtp_from = "not-an-address".into();
    assert_eq!(field(validator.validate(env)), "smtp_from");
}
