use crate::mock::{
    infrastructure::{
        repository::user::{Call, MockUserRepository},
        storage::avatar::MockAvatarStorage,
        utility::logger::MockLogger,
    },
    support::fixtures::{authenticated_context, open_context, png_bytes, user_view},
};
use backend::{
    application::profile::AvatarManagement,
    domain::{
        contracts::repository::user::UserRepository,
        models::{StorageError, UsecaseError},
        usecases::profile::avatar::{ManageAvatar, UploadAvatar},
    },
};
use std::sync::Arc;

fn service() -> (
    AvatarManagement,
    MockUserRepository,
    MockAvatarStorage,
    MockLogger,
) {
    let users = MockUserRepository::new();
    let storage = MockAvatarStorage::new();
    let logger = MockLogger::new();
    let service = AvatarManagement::new(
        Arc::new(users.clone()),
        Arc::new(storage.clone()),
        Arc::new(logger.clone()),
    );
    (service, users, storage, logger)
}

#[tokio::test]
async fn upload_validates_stores_png_updates_reference_and_returns_presigned_url() {
    let (service, users, storage, logger) = service();
    users.push_find_by_id(Ok(Some(user_view(10))));
    users.push_update(Ok(backend::domain::models::entity::User {
        id: 10,
        role_id: 20,
        name: "Ada".into(),
        bio: String::new(),
        avatar_path: None,
        is_active: true,
        suspended_until: None,
        created_at: chrono::Utc::now(),
        updated_at: None,
        created_by: None,
        updated_by: None,
    }));
    let result = service
        .upload_avatar(
            &authenticated_context(&[]),
            UploadAvatar {
                content: png_bytes(),
                content_type: "image/png".into(),
            },
        )
        .await
        .unwrap();
    assert!(result.url.starts_with("https://storage.test/"));
    let stored = storage.stored();
    assert_eq!(stored.len(), 1);
    assert!(stored[0].0.ends_with(".png"));
    match &users.calls()[1] {
        Call::Update { changes, .. } => {
            assert_eq!(changes.avatar_path.as_deref(), Some(stored[0].0.as_str()));
            assert!(!changes.clear_avatar_path);
        }
        other => panic!("unexpected {other:?}"),
    }
    assert!(logger.has(
        backend::domain::models::logger::Level::Info,
        "application/profile/avatar/upload"
    ));
}

#[tokio::test]
async fn upload_rejects_unconfigured_storage_and_invalid_images_before_writing() {
    let (service, users, storage, _) = service();
    storage.configured(false);
    assert!(matches!(
        service
            .upload_avatar(
                &authenticated_context(&[]),
                UploadAvatar {
                    content: png_bytes(),
                    content_type: "image/png".into()
                }
            )
            .await,
        Err(UsecaseError::Storage(StorageError::NotConfigured))
    ));
    assert!(storage.stored().is_empty());
    storage.configured(true);
    assert!(matches!(
        service
            .upload_avatar(
                &authenticated_context(&[]),
                UploadAvatar {
                    content: Vec::new(),
                    content_type: "image/png".into()
                }
            )
            .await,
        Err(UsecaseError::Storage(StorageError::WriteFailed))
    ));
    assert!(storage.stored().is_empty());
    assert!(users.calls().is_empty());
}

#[tokio::test]
async fn read_url_degrades_presign_failure_and_remove_clears_reference() {
    let (service, users, storage, _) = service();
    let mut view = user_view(10);
    view.user.avatar_path = Some("old.png".into());
    users.push_find_by_id(Ok(Some(view)));
    storage.presign_result(Err(StorageError::PresignFailed));
    assert_eq!(
        service
            .read_avatar_url(&authenticated_context(&[]))
            .await
            .unwrap(),
        None
    );

    let mut view = user_view(10);
    view.user.avatar_path = Some("old.png".into());
    users.push_find_by_id(Ok(Some(view)));
    users.push_update(Ok(backend::domain::models::entity::User {
        id: 10,
        role_id: 20,
        name: "Ada".into(),
        bio: String::new(),
        avatar_path: None,
        is_active: true,
        suspended_until: None,
        created_at: chrono::Utc::now(),
        updated_at: None,
        created_by: None,
        updated_by: None,
    }));
    storage.remove_result(Err(StorageError::RemoveFailed));
    service
        .remove_avatar(&authenticated_context(&[]))
        .await
        .unwrap();
    assert_eq!(storage.removed(), vec!["old.png"]);
    assert!(matches!(
        service.remove_avatar(&open_context()).await,
        Err(UsecaseError::Unauthorized)
    ));
}
