use crate::mock::infrastructure::caching::cache::MockCache;
use crate::mock::infrastructure::utility::logger::MockLogger;
use crate::mock::support::fixtures::authenticated_context;
use backend::domain::contracts::caching::{Cache, CacheKind, PermissionListCache};
use backend::infrastructure::caching::CachedPermissionList;
use std::time::Duration;

#[tokio::test]
async fn invalidation_changes_the_key_generation() {
    let cache = MockCache::new();
    let adapter = CachedPermissionList::new(
        std::sync::Arc::new(cache.clone()),
        std::sync::Arc::new(MockLogger::new()),
        Duration::from_secs(60),
        "mayotee:v1",
    );
    let context = authenticated_context(&[]);
    let first = vec!["user:list".to_owned()];
    adapter.set(&context, "admin", &first).await;
    let first_key = cache.sets()[0].0.clone();
    assert_eq!(cache.sets()[0].1, CacheKind::List);
    assert_eq!(adapter.get(&context, "admin").await, Some(first.clone()));
    adapter.invalidate(&context).await;
    assert_eq!(adapter.get(&context, "admin").await, None);
    adapter.set(&context, "admin", &first).await;
    let second_key = cache.sets()[1].0.clone();
    assert_ne!(first_key, second_key);
}
