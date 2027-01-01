use backend::{
    domain::{
        contracts::repository::{
            Pagination,
            role_permission::{GrantArgs, RolePermissionRepository},
        },
        models::RepositoryError,
    },
    infrastructure::repository::PostgresRolePermission,
};

use crate::support::{fixtures, runtime};

#[tokio::test]
async fn grants_are_unique_ordered_and_revocable() {
    let context = runtime::begin().await;
    let admin = fixtures::seed_admin(&context.pool).await;
    let permission_id = fixtures::seed_permission(&context.pool, "user:list").await;
    let repository = PostgresRolePermission::new(context.pool.clone(), context.logger.clone());
    let scope = fixtures::test_context();

    let duplicate = repository
        .grant(
            &scope,
            None,
            GrantArgs {
                role_id: admin.role_id,
                permission_id,
                created_by: None,
            },
        )
        .await
        .unwrap_err();
    assert!(matches!(duplicate, RepositoryError::RolePermissionConflict));

    let slugs = repository
        .find_by_role_slug(&scope, None, "admin")
        .await
        .unwrap();
    let mut sorted = slugs.clone();
    sorted.sort();
    assert_eq!(slugs, sorted);

    let page = repository
        .list_by_role(
            &scope,
            None,
            admin.role_id,
            Pagination {
                limit: 2,
                offset: 0,
            },
        )
        .await
        .unwrap();
    assert_eq!(page.len(), 2);

    repository
        .revoke(&scope, None, admin.role_id, permission_id)
        .await
        .unwrap();
    assert!(
        repository
            .find(&scope, None, admin.role_id, permission_id)
            .await
            .unwrap()
            .is_none()
    );
    let missing = repository
        .revoke(&scope, None, admin.role_id, permission_id)
        .await
        .unwrap_err();
    assert!(matches!(missing, RepositoryError::RolePermissionNotFound));
}
