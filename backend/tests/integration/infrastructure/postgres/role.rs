use backend::{
    domain::{
        contracts::repository::{
            Pagination,
            role::{CreateArgs, ListArgs, RoleRepository, UpdateArgs},
        },
        models::RepositoryError,
    },
    infrastructure::repository::PostgresRole,
};

use crate::support::{fixtures, runtime};

#[tokio::test]
async fn roles_enforce_slug_and_default_uniqueness_and_filter() {
    let context = runtime::begin().await;
    let admin = fixtures::seed_admin(&context.pool).await;
    let repository = PostgresRole::new(context.pool.clone(), context.logger.clone());
    let scope = fixtures::test_context();

    let duplicate = repository
        .create(
            &scope,
            None,
            CreateArgs {
                slug: "admin".into(),
                name: "Duplicate".into(),
                description: String::new(),
                is_default: false,
                created_by: None,
            },
        )
        .await
        .unwrap_err();
    assert!(matches!(duplicate, RepositoryError::RoleSlugConflict));

    let second_default = repository
        .create(
            &scope,
            None,
            CreateArgs {
                slug: "other".into(),
                name: "Other".into(),
                description: String::new(),
                is_default: true,
                created_by: None,
            },
        )
        .await
        .unwrap_err();
    assert!(matches!(second_default, RepositoryError::Conflict));

    let list = repository
        .list(
            &scope,
            None,
            ListArgs {
                is_default: Some(true),
                name_contains: Some("admin".into()),
                pagination: Pagination {
                    limit: 10,
                    offset: 0,
                },
            },
        )
        .await
        .unwrap();
    assert_eq!(list.total, 1);
    assert_eq!(list.items[0].id, admin.role_id);

    let updated = repository
        .update(
            &scope,
            None,
            admin.role_id,
            UpdateArgs {
                name: Some("Platform Admin".into()),
                description: Some("updated".into()),
                is_default: Some(true),
                updated_by: None,
            },
        )
        .await
        .unwrap();
    assert_eq!(updated.name, "Platform Admin");

    let in_use = repository.delete(&scope, None, admin.role_id).await;
    assert!(matches!(in_use, Err(RepositoryError::Conflict)));
}
