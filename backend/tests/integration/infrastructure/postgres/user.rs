use backend::{
    domain::{
        contracts::repository::{
            Pagination,
            user::{ListArgs, UpdateArgs, UserRepository},
        },
        usecases::Page,
    },
    infrastructure::repository::PostgresUser,
};

use crate::support::{fixtures, runtime};

#[tokio::test]
async fn user_queries_filter_search_paginate_and_clear_nullable_fields() {
    let context = runtime::begin().await;
    let admin = fixtures::seed_admin(&context.pool).await;
    let repository = PostgresUser::new(context.pool.clone(), context.logger.clone());
    let scope = fixtures::test_context();

    let view = repository
        .find_by_id(&scope, None, admin.user_id)
        .await
        .unwrap()
        .expect("seeded admin should be readable");
    assert_eq!(view.username.as_deref(), Some(fixtures::ADMIN_USERNAME));
    assert_eq!(view.email.as_deref(), Some(fixtures::ADMIN_EMAIL));

    fixtures::seed_user(&context.pool, admin.role_id, "Grace Hopper", true).await;
    for (filter, expected) in [
        (
            ListArgs {
                role_id: Some(admin.role_id),
                is_active: Some(true),
                search: Some("grace".into()),
                pagination: Pagination {
                    limit: 10,
                    offset: 0,
                },
            },
            1,
        ),
        (
            ListArgs {
                role_id: None,
                is_active: Some(false),
                search: None,
                pagination: Pagination {
                    limit: 10,
                    offset: 0,
                },
            },
            0,
        ),
        (
            ListArgs {
                role_id: None,
                is_active: None,
                search: Some("integration_admin".into()),
                pagination: Pagination {
                    limit: 10,
                    offset: 0,
                },
            },
            1,
        ),
    ] {
        let page = repository.list(&scope, None, filter).await.unwrap();
        assert_eq!(page.items.len(), expected);
    }
    let first = repository
        .list(
            &scope,
            None,
            ListArgs {
                role_id: None,
                is_active: None,
                search: None,
                pagination: Pagination {
                    limit: 1,
                    offset: 0,
                },
            },
        )
        .await
        .unwrap();
    assert_eq!(first.items.len(), 1);
    assert_eq!(first.total, 2);

    let updated = repository
        .update(
            &scope,
            None,
            admin.user_id,
            UpdateArgs {
                role_id: None,
                name: Some("Renamed Admin".into()),
                bio: Some("updated bio".into()),
                avatar_path: Some("avatar.png".into()),
                clear_avatar_path: false,
                is_active: Some(false),
                suspended_until: Some(chrono::Utc::now() + chrono::Duration::hours(1)),
                clear_suspended_until: false,
                updated_by: Some(admin.user_id),
            },
        )
        .await
        .unwrap();
    assert_eq!(updated.avatar_path.as_deref(), Some("avatar.png"));
    assert!(!updated.is_active);

    let cleared = repository
        .update(
            &scope,
            None,
            admin.user_id,
            UpdateArgs {
                role_id: None,
                name: None,
                bio: None,
                avatar_path: Some("ignored.png".into()),
                clear_avatar_path: true,
                is_active: None,
                suspended_until: Some(chrono::Utc::now()),
                clear_suspended_until: true,
                updated_by: None,
            },
        )
        .await
        .unwrap();
    assert!(cleared.avatar_path.is_none());
    assert!(cleared.suspended_until.is_none());
    let _ = Page {
        limit: 1,
        offset: 0,
    };
}
