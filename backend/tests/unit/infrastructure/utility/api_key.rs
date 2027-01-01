use backend::domain::{contracts::utility::ApiKey, models::ApiKeyError};
use backend::infrastructure::utility::Sha256ApiKey;

#[test]
fn generated_keys_are_prefixed_well_formed_and_deterministically_hashable() {
    let adapter = Sha256ApiKey::new();
    let generated = adapter.generate().unwrap();
    assert!(generated.raw.starts_with("may-"));
    assert!(adapter.is_well_formed(&generated.raw));
    assert_eq!(adapter.hash(&generated.raw).unwrap(), generated.hash);
    assert_ne!(adapter.hash("a").unwrap(), adapter.hash("b").unwrap());
    assert_eq!(adapter.hash(""), Err(ApiKeyError::HashFailed));
    assert!(generated.redacted.contains('…'));
    assert!(!adapter.is_well_formed("not-a-key"));
}
