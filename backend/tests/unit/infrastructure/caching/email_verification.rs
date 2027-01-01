use crate::mock::infrastructure::caching::cache::MockCache;
use crate::mock::infrastructure::utility::logger::MockLogger;
use crate::mock::support::fixtures::authenticated_context;
use backend::domain::contracts::caching::{
    Cache, CacheKind, EmailVerificationCache, EmailVerificationState,
};
use backend::infrastructure::caching::CachedEmailVerification;
use chrono::Utc;
use std::time::Duration;

#[tokio::test]
async fn email_verification_state_round_trips_and_corruption_is_a_miss() {
    let cache = MockCache::new();
    let logger = MockLogger::new();
    let adapter = CachedEmailVerification::new(
        std::sync::Arc::new(cache.clone()),
        std::sync::Arc::new(logger.clone()),
        Duration::from_secs(60),
        "mayotee:v1",
    );
    let context = authenticated_context(&[]);
    let state = EmailVerificationState {
        session_id: "s".into(),
        otp_hash: "h".into(),
        expires_at: Utc::now(),
        sent_at: Utc::now(),
        attempts: 2,
    };
    adapter.set(&context, 7, &state).await;
    assert_eq!(cache.sets()[0].1, CacheKind::EmailVerification);
    assert_eq!(adapter.get(&context, 7).await, Some(state));
    adapter.remove(&context, 7).await;
    assert_eq!(adapter.get(&context, 7).await, None);
    cache.insert_raw(
        "mayotee:v1:email_verification:user:7",
        CacheKind::EmailVerification,
        b"bad".to_vec(),
    );
    assert_eq!(adapter.get(&context, 7).await, None);
    assert!(logger.has(
        backend::domain::models::logger::Level::Warn,
        "cache/email_verification/get"
    ));
}
