use crate::mock::support::fixtures::{authenticated_context, claims};
use backend::domain::models::{
    AppContext, CacheBackend,
    logger::{Format, Level},
};

#[test]
fn actor_id_comes_only_from_claims() {
    let mut context = authenticated_context(&[]);
    assert_eq!(context.actor_id(), Some(10));
    context.actor = Some("system".into());
    assert_eq!(context.actor_id(), Some(10));
    context.access = None;
    assert_eq!(context.actor_id(), None);
}

#[test]
fn cache_backend_and_logger_parse_and_display() {
    assert_eq!("moka".parse::<CacheBackend>().unwrap(), CacheBackend::Moka);
    assert_eq!(
        "redis".parse::<CacheBackend>().unwrap(),
        CacheBackend::Redis
    );
    assert!("other".parse::<CacheBackend>().is_err());
    assert_eq!(CacheBackend::Redis.to_string(), "redis");
    assert_eq!("json".parse::<Format>().unwrap(), Format::Json);
    assert!("JSON".parse::<Format>().is_err());
    assert_eq!("DEBUG".parse::<Level>().unwrap(), Level::Debug);
}

#[test]
fn log_level_filtering_includes_explicit_severity() {
    assert!(Level::Error.allows(Level::Error));
    assert!(!Level::Error.allows(Level::Warn));
    assert!(!Level::Info.allows(Level::None));
    assert!(Level::Debug.allows(Level::Info));
}
