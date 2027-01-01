use crate::mock::{
    infrastructure::{
        caching::api_key::MockApiKeyClaimsCache,
        repository::{
            api_key::MockApiKeyRepository,
            base_auth::{Call as BaseCall, MockBaseAuthRepository},
            user::{Call as UserCall, MockUserRepository},
        },
        utility::{
            logger::MockLogger, password::MockPassword, permission_guard::MockPermissionGuard,
            transactor::MockTransactor,
        },
        validator::{auth::MockAuthValidator, user::MockUserValidator},
    },
    support::fixtures::{all_permissions_context, base_auth, user},
};
use backend::{
    application::admin::UserManagement,
    domain::{
        contracts::{
            caching::ApiKeyClaimsCache,
            repository::{
                api_key::ApiKeyRepository, base_auth::BaseAuthRepository, user::UserRepository,
            },
            utility::{PermissionGuard, Transactor},
            validator::{AuthValidator, UserValidator},
        },
        models::{RepositoryError, UsecaseError, logger::Level},
        usecases::admin::user::{CreateUser, ManageUser},
    },
};
use std::sync::Arc;

fn service() -> (
    UserManagement<MockTransactor>,
    MockUserRepository,
    MockBaseAuthRepository,
    MockApiKeyRepository,
    MockApiKeyClaimsCache,
    MockTransactor,
    MockLogger,
) {
    let users = MockUserRepository::new();
    let auths = MockBaseAuthRepository::new();
    let keys = MockApiKeyRepository::new();
    let cache = MockApiKeyClaimsCache::new();
    let transactor = MockTransactor::new();
    let logger = MockLogger::new();
    let service = UserManagement::new(
        Arc::new(users.clone()),
        Arc::new(auths.clone()),
        Arc::new(keys.clone()),
        Arc::new(cache.clone()),
        transactor.clone(),
        Arc::new(MockPermissionGuard::allowing()),
        Arc::new(MockAuthValidator::new()),
        Arc::new(MockUserValidator::new()),
        Arc::new(MockPassword::new()),
        Arc::new(logger.clone()),
    );
    (service, users, auths, keys, cache, transactor, logger)
}

#[tokio::test]
async fn create_user_and_credentials_share_one_transaction_with_created_user_id() {
    let (service, users, auths, _, _, transactor, logger) = service();
    users.push_create(Ok(user(42)));
    auths.push_create(Ok(base_auth(9, 42)));
    let created = service
        .create_user(
            &all_permissions_context(),
            CreateUser {
                role_id: 20,
                name: "Ada".into(),
                bio: "bio".into(),
                avatar_path: None,
                is_active: true,
                username: "ada".into(),
                password: "Aaaaaaa1!".into(),
                email: None,
            },
        )
        .await
        .unwrap();
    assert_eq!(created.id, 42);
    assert_eq!(transactor.calls(), vec!["begin", "end"]);
    match &users.calls()[0] {
        UserCall::Create { tx, input, .. } => {
            assert!(*tx);
            assert_eq!(input.role_id, 20);
            assert_eq!(input.created_by, Some(10));
        }
        other => panic!("unexpected {other:?}"),
    }
    match &auths.calls()[0] {
        BaseCall::Create { tx, input } => {
            assert!(*tx);
            assert_eq!(input.user_id, 42);
            assert_eq!(input.password_hash, "hashed-password");
        }
        other => panic!("unexpected {other:?}"),
    }
    assert!(logger.has(Level::Info, "application/admin/user/create"));
}

#[tokio::test]
async fn credential_creation_failure_after_user_insert_propagates_out_of_transaction() {
    let (service, users, auths, _, _, transactor, _) = service();
    users.push_create(Ok(user(42)));
    auths.push_create(Err(RepositoryError::BaseAuthUsernameConflict));
    let error = service
        .create_user(
            &all_permissions_context(),
            CreateUser {
                role_id: 20,
                name: "Ada".into(),
                bio: String::new(),
                avatar_path: None,
                is_active: true,
                username: "ada".into(),
                password: "Aaaaaaa1!".into(),
                email: None,
            },
        )
        .await
        .unwrap_err();
    assert!(matches!(
        error,
        UsecaseError::Repository(RepositoryError::BaseAuthUsernameConflict)
    ));
    assert_eq!(transactor.calls(), vec!["begin", "end"]);
}

#[tokio::test]
async fn update_name_invalidates_owned_api_keys_and_swallows_cache_lookup_failure() {
    let (service, users, _, keys, cache, _, _) = service();
    let mut updated = user(42);
    updated.name = "Grace".into();
    users.push_update(Ok(updated));
    keys.push_hashes_by_user(Ok(vec!["h1".into(), "h2".into()]));
    service
        .update_user(
            &all_permissions_context(),
            backend::domain::usecases::admin::user::UpdateUser {
                id: 42,
                role_id: None,
                name: Some("Grace".into()),
                bio: None,
                avatar_path: None,
                clear_avatar_path: false,
                is_active: None,
                suspended_until: None,
                clear_suspended_until: false,
            },
        )
        .await
        .unwrap();
    assert_eq!(cache.removes(), vec!["h1", "h2"]);

    let users = MockUserRepository::new();
    let keys = MockApiKeyRepository::new();
    let cache = MockApiKeyClaimsCache::new();
    let service = UserManagement::new(
        Arc::new(users.clone()),
        Arc::new(MockBaseAuthRepository::new()),
        Arc::new(keys.clone()),
        Arc::new(cache.clone()),
        MockTransactor::new(),
        Arc::new(MockPermissionGuard::allowing()),
        Arc::new(MockAuthValidator::new()),
        Arc::new(MockUserValidator::new()),
        Arc::new(MockPassword::new()),
        Arc::new(MockLogger::new()),
    );
    users.push_update(Ok(user(42)));
    keys.push_hashes_by_user(Err(RepositoryError::Timeout {
        source: Box::new(std::io::Error::other("timeout")),
    }));
    service
        .update_user(
            &all_permissions_context(),
            backend::domain::usecases::admin::user::UpdateUser {
                id: 42,
                role_id: None,
                name: Some("Grace".into()),
                bio: None,
                avatar_path: None,
                clear_avatar_path: false,
                is_active: None,
                suspended_until: None,
                clear_suspended_until: false,
            },
        )
        .await
        .unwrap();
    assert!(cache.removes().is_empty());
}
