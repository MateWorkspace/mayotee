use backend::{
    domain::{
        contracts::repository::base_auth::{
            BaseAuthRepository, CreateArgs as Create, UpdateArgs as Update,
        },
        models::RepositoryError,
    },
    infrastructure::repository::PostgresBaseAuth,
};

use crate::support::{fixtures, runtime};

#[tokio::test]
async fn credentials_enforce_conflicts_and_support_login_reset_and_updates() {
    let context = runtime::begin().await;
    let admin = fixtures::seed_admin(&context.pool).await;
    let repository = PostgresBaseAuth::new(context.pool.clone(), context.logger.clone());
    let scope = fixtures::test_context();

    let inserted = repository
        .create(
            &scope,
            None,
            Create {
                user_id: admin.user_id,
                username: "new_login".into(),
                password_hash: "hash".into(),
                email: Some("login@example.test".into()),
                created_by: None,
            },
        )
        .await
        .unwrap_err();
    assert!(matches!(inserted, RepositoryError::BaseAuthUserConflict));

    let other_user = fixtures::seed_user(&context.pool, admin.role_id, "Other", true).await;
    let duplicate = repository
        .create(
            &scope,
            None,
            Create {
                user_id: other_user,
                username: fixtures::ADMIN_USERNAME.into(),
                password_hash: "hash".into(),
                email: Some("other@example.test".into()),
                created_by: None,
            },
        )
        .await
        .unwrap_err();
    assert!(matches!(
        duplicate,
        RepositoryError::BaseAuthUsernameConflict
    ));

    let existing = repository
        .find_by_login(&scope, None, &fixtures::ADMIN_EMAIL.to_uppercase())
        .await
        .unwrap()
        .expect("verified email should resolve case-insensitively");
    assert_eq!(existing.user_id, admin.user_id);

    repository
        .update(
            &scope,
            None,
            existing.id,
            Update {
                username: Some("integration_admin_renamed".into()),
                password_hash: None,
                email: Some(String::new()),
                clear_email: true,
                is_email_verified: Some(false),
                updated_by: None,
            },
        )
        .await
        .unwrap();
    let after = repository
        .find_by_id(&scope, None, existing.id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(after.username, "integration_admin_renamed");
    assert!(after.email.is_none());

    let updated = repository
        .mark_email_verified(&scope, None, existing.id, Some(admin.user_id))
        .await
        .unwrap();
    assert!(updated.is_email_verified);

    repository.delete(&scope, None, existing.id).await.unwrap();
    assert!(
        repository
            .find_by_user_id(&scope, None, admin.user_id)
            .await
            .unwrap()
            .is_none()
    );
}
