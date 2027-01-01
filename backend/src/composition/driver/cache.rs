use std::sync::Arc;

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
        CacheBackend::Redis => Ok(Arc::new(
            RedisCache::new(
                &env.redis_url,
                env.redis_password.as_deref(),
                env.redis_database,
                env.cache_individual_ttl,
                env.cache_list_ttl,
                env.auth_api_key_cache_ttl,
                env.email_verif_otp_expiry,
                env.password_reset_otp_expiry,
                logger,
            )
            .await?,
        )),
    }
}
