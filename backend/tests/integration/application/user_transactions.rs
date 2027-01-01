use backend::domain::{
    models::{RepositoryError, UsecaseError},
    usecases::admin::user::{CreateUser, ManageUser},
};

use crate::support::{fixtures, runtime};

#[tokio::test]
async fn create_failure_rolls_back_the_user_row_and_delete_removes_related_records() {
    let context = runtime::begin().await;
    let admin = fixtures::seed_admin(&context.pool).await;
    let scope = fixtures::admin_context(&admin);

    let error = context
        .application
        .manage_user
        .create_user(
            &scope,
            CreateUser {
                role_id: admin.role_id,
                name: "Duplicate Login".into(),
                bio: String::new(),
                avatar_path: None,
                is_active: true,
                username: fixtures::ADMIN_USERNAME.into(),
                password: "UserPass1!".into(),
                email: Some("other@example.test".into()),
            },
        )
        .await
        .unwrap_err();
    assert!(matches!(
        error,
        UsecaseError::Repository(RepositoryError::BaseAuthUsernameConflict)
    ));
    let users: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users")
        .fetch_one(&context.pool)
        .await
        .unwrap();
    assert_eq!(users, 1, "the inserted user must have rolled back");

    let created = context
        .application
        .manage_user
        .create_user(
            &scope,
            CreateUser {
                role_id: admin.role_id,
                name: "New User".into(),
                bio: "created".into(),
                avatar_path: None,
                is_active: true,
                username: "new_user".into(),
                password: "NewUserPass1!".into(),
                email: Some("new@example.test".into()),
            },
        )
        .await
        .unwrap();
    let auths: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM base_auths WHERE user_id = $1")
        .bind(created.id)
        .fetch_one(&context.pool)
        .await
        .unwrap();
    assert_eq!(auths, 1);

    context
        .application
        .manage_user
        .delete_user(&scope, created.id)
        .await
        .unwrap();
    let remaining: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users WHERE id = $1")
        .bind(created.id)
        .fetch_one(&context.pool)
        .await
        .unwrap();
    let credentials: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM base_auths WHERE user_id = $1")
        .bind(created.id)
        .fetch_one(&context.pool)
        .await
        .unwrap();
    assert_eq!(remaining, 0);
    assert_eq!(credentials, 0);
}
