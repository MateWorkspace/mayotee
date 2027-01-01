use backend::domain::models::AppEnv;
use redis::{AsyncCommands, aio::ConnectionManager};
use sqlx::PgPool;

pub fn redis_client(env: &AppEnv) -> redis::Client {
    let url_info: redis::ConnectionInfo = env
        .redis_url
        .parse()
        .unwrap_or_else(|error| panic!("invalid integration Redis URL: {error}"));
    let mut settings = url_info
        .redis_settings()
        .clone()
        .set_db(i64::from(env.redis_database));
    if let Some(password) = env.redis_password.as_deref() {
        settings = settings.set_password(password);
    }
    redis::Client::open(url_info.set_redis_settings(settings))
        .unwrap_or_else(|error| panic!("could not build integration Redis client: {error}"))
}

pub async fn connect_redis(env: &AppEnv) -> ConnectionManager {
    redis_client(env)
        .get_connection_manager()
        .await
        .unwrap_or_else(|error| panic!("could not connect to integration Redis: {error}"))
}

pub async fn reset(pool: &PgPool, redis: &ConnectionManager, env: &AppEnv) {
    sqlx::query(
        "TRUNCATE TABLE password_resets, email_verifications, api_keys, base_auths, \
         role_permission, users, permissions, roles RESTART IDENTITY CASCADE",
    )
    .execute(pool)
    .await
    .expect("could not reset integration tables");

    let prefix = format!("{}:", env.cache_namespace);
    let pattern = format!("{prefix}*");
    let mut connection = redis.clone();
    let mut cursor = "0".to_owned();
    loop {
        let (next, keys): (String, Vec<String>) = redis::cmd("SCAN")
            .arg(&cursor)
            .arg("MATCH")
            .arg(&pattern)
            .arg("COUNT")
            .arg(500)
            .query_async(&mut connection)
            .await
            .expect("could not scan integration cache namespace");
        if !keys.is_empty() {
            connection
                .del::<_, ()>(&keys)
                .await
                .expect("could not clear integration cache namespace");
        }
        cursor = next;
        if cursor == "0" {
            break;
        }
    }
}
