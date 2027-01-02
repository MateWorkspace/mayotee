use std::{collections::BTreeMap, net::SocketAddr, time::Duration};

use backend::domain::contracts::repository::user::UserView;
use backend::domain::models::{
    AccessClaims, AppContext, AppEnv, CacheBackend, Permission,
    entity::{ApiKey, BaseAuth, EmailVerification, PasswordReset, Role, RolePermission, User},
    logger::{Format, Level},
    permissions::slug,
};
use chrono::{TimeZone, Utc};
use uuid::Uuid;

pub fn permission(id: i64, slug_value: &str) -> Permission {
    Permission {
        id,
        slug: slug_value.to_owned(),
        name: slug_value.to_owned(),
        description: String::new(),
        created_at: Utc.timestamp_opt(0, 0).unwrap(),
    }
}

pub fn permissions(slugs: &[&str]) -> Vec<Permission> {
    slugs
        .iter()
        .enumerate()
        .map(|(index, slug)| permission(index as i64 + 1, slug))
        .collect()
}

pub fn claims(user_id: i64, role_id: i64) -> AccessClaims {
    AccessClaims {
        user_id,
        role_id,
        name: "Ada".into(),
        role_name: "Administrator".into(),
        username: Some("ada".into()),
        email: Some("ada@example.test".into()),
    }
}

pub fn open_context() -> AppContext {
    AppContext {
        actor: Some("open".into()),
        request_id: None,
        trace_id: Uuid::from_u128(1),
        access: None,
        permissions: Vec::new(),
    }
}

pub fn system_context() -> AppContext {
    AppContext {
        actor: Some("system".into()),
        request_id: None,
        trace_id: Uuid::from_u128(2),
        access: None,
        permissions: Vec::new(),
    }
}

pub fn authenticated_context(slugs: &[&str]) -> AppContext {
    AppContext {
        actor: Some("Ada".into()),
        request_id: None,
        trace_id: Uuid::from_u128(3),
        access: Some(claims(10, 20)),
        permissions: permissions(slugs),
    }
}

pub fn all_permissions_context() -> AppContext {
    authenticated_context(&[
        slug::USER_CREATE,
        slug::USER_UPDATE,
        slug::USER_DELETE,
        slug::USER_GET,
        slug::USER_LIST,
        slug::USER_RESET_PASSWORD,
        slug::ROLE_CREATE,
        slug::ROLE_UPDATE,
        slug::ROLE_DELETE,
        slug::ROLE_LIST,
        slug::ROLE_GRANT,
        slug::PERMISSION_LIST,
        slug::APIKEY_CREATE,
        slug::APIKEY_DELETE,
        slug::APIKEY_LIST,
        slug::APIKEY_ROTATE,
        slug::APIKEY_UPDATE,
    ])
}

pub fn user(id: i64) -> User {
    User {
        id,
        role_id: 20,
        name: "Ada".into(),
        bio: "Engineer".into(),
        avatar_path: None,
        is_active: true,
        suspended_until: None,
        created_at: Utc.timestamp_opt(0, 0).unwrap(),
        updated_at: None,
        created_by: None,
        updated_by: None,
    }
}

pub fn user_view(id: i64) -> UserView {
    UserView {
        user: user(id),
        username: Some("ada".into()),
        email: Some("ada@example.test".into()),
    }
}

pub fn role(id: i64) -> Role {
    Role {
        id,
        slug: "admin".into(),
        name: "Administrator".into(),
        description: "Manages the installation".into(),
        is_default: false,
        created_at: Utc.timestamp_opt(0, 0).unwrap(),
        updated_at: None,
        created_by: None,
        updated_by: None,
    }
}

pub fn role_permission(id: i64, role_id: i64, permission_id: i64) -> RolePermission {
    RolePermission {
        id,
        role_id,
        permission_id,
        created_at: Utc.timestamp_opt(0, 0).unwrap(),
        created_by: None,
    }
}

pub fn base_auth(id: i64, user_id: i64) -> BaseAuth {
    BaseAuth {
        id,
        user_id,
        username: "ada".into(),
        password_hash: "hash".into(),
        email: Some("ada@example.test".into()),
        is_email_verified: true,
        created_at: Utc.timestamp_opt(0, 0).unwrap(),
        updated_at: None,
        created_by: None,
        updated_by: None,
    }
}

pub fn api_key(id: i64, user_id: i64, hash: &str) -> ApiKey {
    ApiKey {
        id,
        user_id,
        user_name: "Ada".into(),
        name: "production".into(),
        description: "Deployment key".into(),
        redacted: "may-abc…1234".into(),
        hashed_key: hash.into(),
        is_active: true,
        created_at: Utc.timestamp_opt(0, 0).unwrap(),
        updated_at: None,
        created_by: None,
        updated_by: None,
    }
}

pub fn email_verification(id: i64, user_id: i64, session: &str) -> EmailVerification {
    EmailVerification {
        id,
        user_id,
        otp_hash: "otp-hash".into(),
        session_id: session.into(),
        expires_at: Utc::now() + chrono::Duration::minutes(5),
        sent_at: Utc::now(),
        attempts: 0,
        created_at: Utc.timestamp_opt(0, 0).unwrap(),
        updated_at: None,
    }
}

pub fn password_reset(id: i64, user_id: i64, session: &str) -> PasswordReset {
    PasswordReset {
        id,
        user_id,
        otp_hash: "otp-hash".into(),
        session_id: session.into(),
        expires_at: Utc::now() + chrono::Duration::minutes(10),
        sent_at: Utc::now(),
        attempts: 0,
        verified_at: None,
        created_at: Utc.timestamp_opt(0, 0).unwrap(),
        updated_at: None,
    }
}

pub fn env_fixture() -> AppEnv {
    AppEnv {
        logger_format: Format::Plain,
        logger_level: Level::Info,
        postgres_host: "127.0.0.1".into(),
        postgres_port: 5432,
        postgres_username: "user".into(),
        postgres_password: "secret".into(),
        postgres_database: "mayotee".into(),
        postgres_create_database: false,
        postgres_ssl_mode: "prefer".into(),
        postgres_max_connections: 10,
        postgres_connect_timeout: Duration::from_secs(10),
        cache_backend: CacheBackend::Moka,
        cache_max_capacity: 1000,
        cache_individual_ttl: Duration::from_secs(60),
        cache_list_ttl: Duration::from_secs(10),
        cache_namespace: "mayotee:v1".into(),
        redis_url: "redis://127.0.0.1:6379".into(),
        redis_password: None,
        redis_database: 0,
        auth_access_secret: "secret".into(),
        auth_access_ttl: Duration::from_secs(900),
        auth_refresh_ttl: Duration::from_secs(86_400),
        auth_bcrypt_cost: 12,
        auth_api_key_cache_ttl: Duration::from_secs(60),
        smtp_relays: Vec::new(),
        smtp_from: String::new(),
        email_verif_otp_expiry: Duration::from_secs(300),
        email_verif_otp_resend_after: Duration::from_secs(20),
        email_verif_otp_secret: "otp-secret".into(),
        password_reset_otp_expiry: Duration::from_secs(600),
        password_reset_otp_resend_after: Duration::from_secs(30),
        http_addr: "127.0.0.1:0".parse::<SocketAddr>().unwrap(),
        grpc_addr: "127.0.0.1:0".parse::<SocketAddr>().unwrap(),
        shutdown_timeout: Duration::from_secs(15),
        public_api_base_url: "https://api.example.test".into(),
        http_cors_origins: vec!["https://app.example.test".into()],
        s3_uri: String::new(),
        s3_access_key: String::new(),
        s3_secret_key: String::new(),
        s3_bucket: String::new(),
        s3_region: "us-east-1".into(),
        s3_base_url_replace: String::new(),
        s3_base_prefix: String::new(),
        s3_avatar_prefix: "avatars".into(),
        s3_presign_ttl: Duration::from_secs(3600),
    }
}

pub fn meta(
    pairs: &[(&str, &str)],
) -> BTreeMap<String, backend::domain::models::logger::MetaValue> {
    pairs
        .iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).into()))
        .collect()
}

pub fn png_bytes() -> Vec<u8> {
    let image = image::DynamicImage::new_rgb8(1, 1);
    let mut cursor = std::io::Cursor::new(Vec::new());
    image
        .write_to(&mut cursor, image::ImageFormat::Png)
        .unwrap();
    cursor.into_inner()
}

pub fn jpeg_bytes() -> Vec<u8> {
    let image = image::DynamicImage::new_rgb8(1, 1);
    let mut cursor = std::io::Cursor::new(Vec::new());
    image
        .write_to(&mut cursor, image::ImageFormat::Jpeg)
        .unwrap();
    cursor.into_inner()
}
