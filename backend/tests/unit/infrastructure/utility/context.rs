use crate::mock::support::fixtures::{claims, permissions};
use backend::domain::contracts::utility::ContextFactory;
use backend::infrastructure::utility::UuidContextFactory;

#[test]
fn context_factory_generates_a_fresh_trace_and_applies_defaults() {
    let factory = UuidContextFactory::new();
    let first = factory.create(None, None, None, None);
    let second = factory.create(
        Some("actor".into()),
        None,
        Some(claims(1, 2)),
        Some(permissions(&["user:list"])),
    );
    assert_ne!(first.trace_id, second.trace_id);
    assert!(first.permissions.is_empty());
    assert_eq!(second.actor.as_deref(), Some("actor"));
    assert_eq!(second.permissions.len(), 1);
}
