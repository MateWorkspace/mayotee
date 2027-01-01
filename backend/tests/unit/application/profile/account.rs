use crate::mock::{
    infrastructure::{
        caching::{
            api_key::MockApiKeyClaimsCache, email_verification::MockEmailVerificationCache,
            password_reset::MockPasswordResetCache,
        },
        repository::{
            api_key::MockApiKeyRepository, base_auth::MockBaseAuthRepository,
            email_verification::MockEmailVerificationRepository,
            password_reset::MockPasswordResetRepository, user::MockUserRepository,
        },
        storage::avatar::MockAvatarStorage,
        utility::logger::MockLogger,
        validator::{auth::MockAuthValidator, user::MockUserValidator},
    },
    support::fixtures::{authenticated_context, base_auth, open_context, user_view},
};
use backend::{
    application::profile::AccountManagement,
    domain::{
        contracts::{
            caching::ApiKeyClaimsCache,
            repository::{
                api_key::ApiKeyRepository, base_auth::BaseAuthRepository,
                email_verification::EmailVerificationRepository,
                password_reset::PasswordResetRepository, user::UserRepository,
            },
            storage::AvatarStorage,
            validator::{AuthValidator, UserValidator},
        },
        models::{RepositoryError, UsecaseError},
        usecases::profile::account::ManageAccount,
    },
};
use std::sync::Arc;

struct Harness {
    service: AccountManagement,
    users: MockUserRepository,
    auths: MockBaseAuthRepository,
    keys: MockApiKeyRepository,
    key_cache: MockApiKeyClaimsCache,
    email_verifications: MockEmailVerificationRepository,
    email_cache: MockEmailVerificationCache,
    resets: MockPasswordResetRepository,
    reset_cache: MockPasswordResetCache,
    storage: MockAvatarStorage,
}

fn harness() -> Harness {
    let users = MockUserRepository::new();
    let auths = MockBaseAuthRepository::new();
    let keys = MockApiKeyRepository::new();
    let key_cache = MockApiKeyClaimsCache::new();
    let email_verifications = MockEmailVerificationRepository::new();
    let email_cache = MockEmailVerificationCache::new();
    let resets = MockPasswordResetRepository::new();
    let reset_cache = MockPasswordResetCache::new();
    let storage = MockAvatarStorage::new();
    let service = AccountManagement::new(
        Arc::new(users.clone()),
        Arc::new(auths.clone()),
        Arc::new(keys.clone()),
        Arc::new(key_cache.clone()),
        Arc::new(email_verifications.clone()),
        Arc::new(email_cache.clone()),
        Arc::new(resets.clone()),
        Arc::new(reset_cache.clone()),
        Arc::new(storage.clone()),
        Arc::new(MockUserValidator::new()),
        Arc::new(MockAuthValidator::new()),
        Arc::new(MockLogger::new()),
    );
    Harness {
        service,
        users,
        auths,
        keys,
        key_cache,
        email_verifications,
        email_cache,
        resets,
        reset_cache,
        storage,
    }
}

#[tokio::test]
async fn get_account_requires_actor_and_degrades_unavailable_avatar() {
    let h = harness();
    assert!(matches!(
        h.service.get_account(&open_context()).await,
        Err(UsecaseError::Unauthorized)
    ));
    let mut view = user_view(10);
    view.user.avatar_path = Some("avatar.png".into());
    h.users.push_find_by_id(Ok(Some(view)));
    h.auths.push_find_by_user_id(Ok(Some(base_auth(1, 10))));
    h.storage
        .presign_result(Err(backend::domain::models::StorageError::PresignFailed));
    let detail = h
        .service
        .get_account(&authenticated_context(&[]))
        .await
        .unwrap();
    assert!(detail.credentials.is_some());
    assert_eq!(detail.avatar_url, None);
}

#[tokio::test]
async fn update_rename_invalidates_api_keys_and_email_change_clears_challenges() {
    let h = harness();
    let mut updated = user_view(10).user;
    updated.name = "Grace".into();
    h.users.push_update(Ok(updated));
    h.keys.push_hashes_by_user(Ok(vec!["hash-a".into()]));
    let mut existing = base_auth(1, 10);
    existing.email = Some("old@example.test".into());
    h.auths.push_find_by_user_id(Ok(Some(existing.clone())));
    h.auths.push_update(Ok(existing));
    h.email_verifications.push_find_by_user(Ok(Some(
        crate::mock::support::fixtures::email_verification(1, 10, "email-session"),
    )));
    h.email_verifications.push_delete_by_user(Ok(()));
    h.resets
        .push_find_by_user(Ok(Some(crate::mock::support::fixtures::password_reset(
            1,
            10,
            "reset-session",
        ))));
    h.resets.push_delete_by_user(Ok(()));
    h.auths.push_find_by_user_id(Ok(None));
    let detail = h
        .service
        .update_account(
            &authenticated_context(&[]),
            backend::domain::usecases::profile::UpdateAccount {
                name: Some("Grace".into()),
                bio: None,
                username: None,
                email: Some("new@example.test".into()),
                clear_email: false,
            },
        )
        .await
        .unwrap();
    assert_eq!(detail.user.name, "Grace");
    assert_eq!(h.key_cache.removes(), vec!["hash-a"]);
    assert_eq!(h.email_cache.removes(), vec![10]);
    assert_eq!(h.reset_cache.removes(), vec!["reset-session"]);
    assert!(detail.credentials.is_none());
}

#[tokio::test]
async fn missing_credentials_for_contact_change_fails_after_user_update() {
    let h = harness();
    h.users.push_update(Ok(user_view(10).user));
    h.auths.push_find_by_user_id(Ok(None));
    let error = h
        .service
        .update_account(
            &authenticated_context(&[]),
            backend::domain::usecases::profile::UpdateAccount {
                name: None,
                bio: None,
                username: Some("grace".into()),
                email: None,
                clear_email: false,
            },
        )
        .await
        .unwrap_err();
    assert!(matches!(
        error,
        UsecaseError::Repository(RepositoryError::BaseAuthNotFound)
    ));
}
