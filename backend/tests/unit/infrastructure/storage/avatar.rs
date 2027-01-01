use crate::mock::support::fixtures::authenticated_context;
use backend::domain::{contracts::storage::AvatarStorage, models::StorageError};
use backend::infrastructure::storage::DisabledAvatarStorage;

#[tokio::test]
async fn disabled_storage_reports_unconfigured_for_every_operation() {
    let storage = DisabledAvatarStorage::new();
    let context = authenticated_context(&[]);
    assert!(!storage.configured());
    assert_eq!(
        storage.store(&context, "a.png", vec![1]).await,
        Err(StorageError::NotConfigured)
    );
    assert_eq!(
        storage.remove(&context, "a.png").await,
        Err(StorageError::NotConfigured)
    );
    assert_eq!(
        storage.presigned_url(&context, "a.png").await,
        Err(StorageError::NotConfigured)
    );
}
