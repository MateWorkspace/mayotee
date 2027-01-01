use backend::domain::models::storage::avatar_key;

#[test]
fn avatar_keys_are_unique_uuid_names_without_separators() {
    let key = avatar_key(".png");
    assert!(key.ends_with(".png"));
    assert_eq!(key.len(), 36 + 4);
    assert!(!key.contains('/'));
    assert_ne!(avatar_key("jpg"), avatar_key("jpg"));
}
