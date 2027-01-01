use crate::mock::infrastructure::caching::cache::MockCache;
use crate::mock::infrastructure::utility::logger::MockLogger;
use crate::mock::support::fixtures::{authenticated_context, claims};
use backend::domain::contracts::caching::{ApiKeyClaimsCache, Cache, CacheKind};
use backend::infrastructure::caching::CachedApiKeyClaims;
use std::time::Duration;

#[tokio::test]
async fn cached_claims_round_trip_and_use_the_api_key_kind() {
    let cache = MockCache::new();
    let adapter = CachedApiKeyClaims::new(
        std::sync::Arc::new(cache.clone()),
        std::sync::Arc::new(MockLogger::new()),
        Duration::from_secs(60),
        "mayotee:v1",
    );
    let context = authenticated_context(&[]);
    let value = claims(1, 2);
    adapter.set(&context, "digest", &value).await;
    assert_eq!(cache.sets()[0].1, CacheKind::ApiKey);
    assert_eq!(adapter.get(&context, "digest").await, Some(value.clone()));
    adapter.remove(&context, "digest").await;
    assert_eq!(adapter.get(&context, "digest").await, None);
}

#[tokio::test]
async fn corrupt_cached_claims_are_treated_as_a_miss() {
    let cache = MockCache::new();
    let logger = MockLogger::new();
    let adapter = CachedApiKeyClaims::new(
        std::sync::Arc::new(cache.clone()),
        std::sync::Arc::new(logger.clone()),
        Duration::from_secs(60),
        "mayotee:v1",
    );
    let context = authenticated_context(&[]);
    cache.insert_raw(
        "mayotee:v1:api_key:hash:digest",
        CacheKind::ApiKey,
        b"not-json".to_vec(),
    );
    assert_eq!(adapter.get(&context, "digest").await, None);
    assert!(logger.has(
        backend::domain::models::logger::Level::Warn,
        "cache/api_key/get"
    ));
}

#[tokio::test]
async fn cached_claims_use_the_configured_namespace() {
    let cache = MockCache::new();
    let adapter = CachedApiKeyClaims::new(
        std::sync::Arc::new(cache.clone()),
        std::sync::Arc::new(MockLogger::new()),
        Duration::from_secs(60),
        "mayotee_test:v1",
    );
    let context = authenticated_context(&[]);
    adapter.set(&context, "digest", &claims(1, 2)).await;
    assert_eq!(cache.sets()[0].0, "mayotee_test:v1:api_key:hash:digest");
}
