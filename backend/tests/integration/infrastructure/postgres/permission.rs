use backend::{
    domain::contracts::repository::{
        Pagination,
        permission::{ListArgs, PermissionRepository},
    },
    infrastructure::repository::PostgresPermission,
};

use crate::support::{fixtures, runtime};

#[tokio::test]
async fn permissions_filter_paginate_and_lookup_by_slugs() {
    let context = runtime::begin().await;
    fixtures::seed_admin(&context.pool).await;
    let repository = PostgresPermission::new(context.pool.clone(), context.logger.clone());
    let scope = fixtures::test_context();

    let page = repository
        .list(
            &scope,
            None,
            ListArgs {
                name_contains: Some("api key".into()),
                pagination: Pagination { limit: 3, offset: 0 },
            },
        )
        .await
        .unwrap();
    assert_eq!(page.items.len(), 3);
    assert!(page.total >= 5);

    let selected = repository
        .list_by_slugs(
            &scope,
            None,
            vec!["user:list".into(), "missing:slug".into(), "role:list".into()],
        )
        .await
        .unwrap();
    assert_eq!(selected.len(), 2);
    assert!(selected.iter().any(|p| p.slug == "user:list"));
    assert!(selected.iter().any(|p| p.slug == "role:list"));
}
