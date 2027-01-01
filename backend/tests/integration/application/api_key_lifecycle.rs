use backend::domain::{
    models::{RepositoryError, UsecaseError},
    usecases::{
        admin::api_key::{CreateApiKey, ManageApiKey, SetApiKeyActive},
        auth::api_key::ApiKeyAuth,
    },
};

use crate::support::{fixtures, runtime};

#[tokio::test]
async fn api_key_rotation_disable_and_delete_change_real_authentication() {
    let context = runtime::begin().await;
    let admin = fixtures::seed_admin(&context.pool).await;
    let admin_scope = fixtures::admin_context(&admin);
    let open_scope = fixtures::test_context();

    let issued = context
        .application
        .manage_api_key
        .create_api_key(
            &admin_scope,
            CreateApiKey {
                user_id: admin.user_id,
                name: "integration".into(),
                description: "lifecycle".into(),
            },
        )
        .await
        .unwrap();
    let claims = context
        .application
        .validate_api_key
        .validate_api_key(&open_scope, &issued.raw)
        .await
        .unwrap();
    assert_eq!(claims.user_id, admin.user_id);

    let rotated = context
        .application
        .manage_api_key
        .rotate_api_key(&admin_scope, issued.key.id)
        .await
        .unwrap();
    let old = context
        .application
        .validate_api_key
        .validate_api_key(&open_scope, &issued.raw)
        .await
        .unwrap_err();
    assert!(matches!(old, UsecaseError::Unauthorized));
    let current = context
        .application
        .validate_api_key
        .validate_api_key(&open_scope, &rotated.raw)
        .await
        .unwrap();
    assert_eq!(current.user_id, admin.user_id);

    context
        .application
        .manage_api_key
        .set_api_key_active(
            &admin_scope,
            SetApiKeyActive {
                id: issued.key.id,
                is_active: false,
            },
        )
        .await
        .unwrap();
    assert!(matches!(
        context
            .application
            .validate_api_key
            .validate_api_key(&open_scope, &rotated.raw)
            .await,
        Err(UsecaseError::Unauthorized)
    ));

    context
        .application
        .manage_api_key
        .delete_api_key(&admin_scope, issued.key.id)
        .await
        .unwrap();
    let missing = context
        .application
        .manage_api_key
        .delete_api_key(&admin_scope, issued.key.id)
        .await
        .unwrap_err();
    assert!(matches!(
        missing,
        UsecaseError::Repository(RepositoryError::ApiKeyNotFound)
    ));
}
