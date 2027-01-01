use crate::mock::{
    infrastructure::{
        repository::permission::MockPermissionRepository,
        utility::{logger::MockLogger, permission_guard::MockPermissionGuard},
    },
    support::fixtures::{all_permissions_context, permission},
};
use backend::domain::usecases::Page;
use backend::{
    application::admin::PermissionManagement,
    domain::{
        contracts::repository::permission::PermissionRepository,
        models::UsecaseError,
        usecases::admin::permission::{ListPermissions, ManagePermission},
    },
};
use std::sync::Arc;

#[tokio::test]
async fn grouped_permissions_keep_catalog_order_and_derive_actions() {
    let repository = MockPermissionRepository::new();
    let service = PermissionManagement::new(
        Arc::new(repository.clone()),
        Arc::new(MockPermissionGuard::allowing()),
        Arc::new(MockLogger::new()),
    );
    repository.push_list_by_slugs(Ok(vec![
        permission(2, "role:list"),
        permission(1, "user:list"),
        permission(3, "user:get"),
    ]));
    let groups = service
        .list_grouped_permissions(&all_permissions_context())
        .await
        .unwrap();
    assert_eq!(groups.len(), 2);
    assert_eq!(groups[0].resource, "user");
    assert_eq!(groups[0].permissions[0].action, "get");
    assert_eq!(groups[0].permissions[1].action, "list");
    assert_eq!(groups[1].resource, "role");
}

#[tokio::test]
async fn missing_permission_denies_catalog_reads_and_list_maps_page() {
    let repository = MockPermissionRepository::new();
    let denied = PermissionManagement::new(
        Arc::new(repository.clone()),
        Arc::new(MockPermissionGuard::denying()),
        Arc::new(MockLogger::new()),
    );
    assert!(matches!(
        denied
            .list_grouped_permissions(&all_permissions_context())
            .await,
        Err(UsecaseError::Forbidden)
    ));
    let service = PermissionManagement::new(
        Arc::new(repository.clone()),
        Arc::new(MockPermissionGuard::allowing()),
        Arc::new(MockLogger::new()),
    );
    repository.push_list(Ok(backend::domain::usecases::PageSlice::new(
        vec![permission(1, "user:list")],
        4,
    )));
    let result = service
        .list_permissions(
            &all_permissions_context(),
            ListPermissions {
                name_contains: None,
                page: Page {
                    limit: 5,
                    offset: 0,
                },
            },
        )
        .await
        .unwrap();
    assert_eq!(result.total, 4);
}
