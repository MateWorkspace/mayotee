use crate::mock::support::fixtures::open_context;
use backend::domain::{
    contracts::caching::{Cache, CacheKind},
    models::AppContext,
};
use backend::infrastructure::caching::MokaCache;
use std::time::Duration;

#[tokio::test]
async fn moka_cache_stores_removes_and_isolates_keys() {
    let cache = MokaCache::new(
        100,
        Duration::from_secs(60),
        Duration::from_secs(60),
        Duration::from_secs(60),
        Duration::from_secs(60),
        Duration::from_secs(60),
    );
    let context = open_context();
    cache
        .set(&context, "a", CacheKind::Individual, vec![1])
        .await;
    assert_eq!(cache.get(&context, "a").await, Some(vec![1]));
    assert_eq!(cache.get(&context, "b").await, None);
    cache.remove(&context, "a").await;
    assert_eq!(cache.get(&context, "a").await, None);
}
