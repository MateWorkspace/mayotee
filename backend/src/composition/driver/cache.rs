use std::sync::Arc;

use redis::aio::ConnectionManager;

use crate::{
    domain::{
        contracts::{caching::Cache, utility::Logger},
        models::{AppEnv, CacheBackend},
    },
    infrastructure::caching::{MokaCache, RedisCache},
};

/// Select and open the configured cache backend.
pub async fn connect(
    env: &AppEnv,
    logger: Arc<dyn Logger>,
) -> Result<Arc<dyn Cache>, redis::RedisError> {
    match env.cache_backend {
        CacheBackend::Moka => Ok(Arc::new(MokaCache::new(
            env.cache_max_capacity,
            env.cache_individual_ttl,
            env.cache_list_ttl,
            env.auth_api_key_cache_ttl,
            env.email_verif_otp_expiry,
            env.password_reset_otp_expiry,
        ))),
        CacheBackend::Redis => {
            let connection = redis_connection(env).await?;
            Ok(Arc::new(RedisCache::new(
                connection,
                env.cache_individual_ttl,
                env.cache_list_ttl,
                env.auth_api_key_cache_ttl,
                env.email_verif_otp_expiry,
                env.password_reset_otp_expiry,
                logger,
            )))
        }
    }
}

async fn redis_connection(env: &AppEnv) -> Result<ConnectionManager, redis::RedisError> {
    let url_info: redis::ConnectionInfo = env.redis_url.parse()?;
    let mut settings = url_info
        .redis_settings()
        .clone()
        .set_db(i64::from(env.redis_database));
    if let Some(password) = env.redis_password.as_deref() {
        settings = settings.set_password(password);
    }
    let client = redis::Client::open(url_info.set_redis_settings(settings))?;
    client.get_connection_manager().await
}
