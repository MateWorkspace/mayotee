use crate::mock::infrastructure::caching::cache::MockCache;
use crate::mock::infrastructure::utility::logger::MockLogger;
use crate::mock::support::fixtures::authenticated_context;
use backend::domain::contracts::caching::{
    Cache, CacheKind, PasswordResetCache, PasswordResetState,
};
use backend::infrastructure::caching::CachedPasswordReset;
use chrono::Utc;
use std::time::Duration;

#[tokio::test]
async fn password_reset_state_round_trips_and_uses_its_kind() {
    let cache = MockCache::new();
    let adapter = CachedPasswordReset::new(
        std::sync::Arc::new(cache.clone()),
        std::sync::Arc::new(MockLogger::new()),
        Duration::from_secs(60),
        "mayotee:v1",
    );
    let context = authenticated_context(&[]);
    let state = PasswordResetState {
        session_id: "s".into(),
        otp_hash: "h".into(),
        expires_at: Utc::now(),
        sent_at: Utc::now(),
        attempts: 0,
        verified_at: None,
    };
    adapter.set(&context, "s", &state).await;
    assert_eq!(cache.sets()[0].1, CacheKind::PasswordReset);
    assert_eq!(adapter.get(&context, "s").await, Some(state));
    adapter.remove(&context, "s").await;
    assert_eq!(adapter.get(&context, "s").await, None);
}
