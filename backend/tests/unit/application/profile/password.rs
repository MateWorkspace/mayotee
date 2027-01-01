use crate::mock::{
    infrastructure::{
        repository::base_auth::{Call, MockBaseAuthRepository},
        utility::{logger::MockLogger, password::MockPassword},
        validator::auth::MockAuthValidator,
    },
    support::fixtures::{authenticated_context, base_auth, open_context},
};
use backend::{
    application::profile::PasswordChange,
    domain::{
        contracts::repository::base_auth::BaseAuthRepository,
        models::{PasswordError, RepositoryError, UsecaseError},
        usecases::profile::{ChangePassword, ChangePasswordInput},
    },
};
use std::sync::Arc;

fn service() -> (
    PasswordChange,
    MockBaseAuthRepository,
    MockPassword,
    MockLogger,
) {
    let auths = MockBaseAuthRepository::new();
    let password = MockPassword::new();
    let logger = MockLogger::new();
    let service = PasswordChange::new(
        Arc::new(auths.clone()),
        Arc::new(MockAuthValidator::new()),
        Arc::new(password.clone()),
        Arc::new(logger.clone()),
    );
    (service, auths, password, logger)
}

#[tokio::test]
async fn requires_an_actor_and_validates_new_password_before_loading_credentials() {
    let (service, auths, _, _) = service();
    assert!(matches!(
        service
            .change_password(
                &open_context(),
                ChangePasswordInput {
                    current_password: "old".into(),
                    new_password: "new".into()
                }
            )
            .await,
        Err(UsecaseError::Unauthorized)
    ));
    assert!(auths.calls().is_empty());
}

#[tokio::test]
async fn compares_current_password_hashes_new_and_updates_only_the_hash() {
    let (service, auths, password, logger) = service();
    auths.push_find_by_user_id(Ok(Some(base_auth(3, 10))));
    auths.push_update(Ok(base_auth(3, 10)));
    service
        .change_password(
            &authenticated_context(&[]),
            ChangePasswordInput {
                current_password: "old".into(),
                new_password: "new".into(),
            },
        )
        .await
        .unwrap();
    assert_eq!(password.calls()[0].0, "compare:hash");
    assert_eq!(password.calls()[1].0, "hash");
    match &auths.calls()[1] {
        Call::Update { id, changes, .. } => {
            assert_eq!(*id, 3);
            assert_eq!(changes.password_hash.as_deref(), Some("hashed-password"));
            assert_eq!(changes.updated_by, Some(10));
            assert!(changes.username.is_none());
            assert!(changes.email.is_none());
        }
        other => panic!("unexpected {other:?}"),
    }
    assert!(logger.has(
        backend::domain::models::logger::Level::Info,
        "application/profile/password/change"
    ));
}

#[tokio::test]
async fn missing_credentials_and_wrong_current_password_propagate() {
    let (service, auths, password, _) = service();
    auths.push_find_by_user_id(Ok(None));
    assert!(matches!(
        service
            .change_password(
                &authenticated_context(&[]),
                ChangePasswordInput {
                    current_password: "old".into(),
                    new_password: "new".into()
                }
            )
            .await,
        Err(UsecaseError::Repository(RepositoryError::BaseAuthNotFound))
    ));
    auths.push_find_by_user_id(Ok(Some(base_auth(3, 10))));
    password.compare_result(Err(PasswordError::Mismatch));
    assert!(matches!(
        service
            .change_password(
                &authenticated_context(&[]),
                ChangePasswordInput {
                    current_password: "old".into(),
                    new_password: "new".into()
                }
            )
            .await,
        Err(UsecaseError::Password(PasswordError::Mismatch))
    ));
}
