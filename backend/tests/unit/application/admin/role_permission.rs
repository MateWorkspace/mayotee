use crate::mock::{
    infrastructure::{
        repository::{
            permission::MockPermissionRepository,
            role_permission::{Call, MockRolePermissionRepository},
        },
        utility::{logger::MockLogger, permission_guard::MockPermissionGuard},
    },
    support::fixtures::{all_permissions_context, permission, role_permission},
};
use backend::{
    application::admin::RolePermissionManagement,
    domain::{
        contracts::repository::{
            permission::PermissionRepository, role_permission::RolePermissionRepository,
        },
        models::UsecaseError,
        usecases::admin::role_permission::{GrantPermission, ManageRolePermission},
    },
};
use std::sync::Arc;

#[tokio::test]
async fn granted_slugs_expand_by_id_and_skip_missing_permissions() {
    let roles = MockRolePermissionRepository::new();
    let permissions = MockPermissionRepository::new();
    let service = RolePermissionManagement::new(
        Arc::new(roles.clone()),
        Arc::new(permissions.clone()),
        Arc::new(MockPermissionGuard::allowing()),
        Arc::new(MockLogger::new()),
    );
    roles.push_list_by_role(Ok(vec![
        role_permission(1, 2, 10),
        role_permission(2, 2, 11),
    ]));
    permissions.push_find_by_id(Ok(Some(permission(10, "user:list"))));
    permissions.push_find_by_id(Ok(None));
    let slugs = service
        .get_role_permissions(&all_permissions_context(), 2)
        .await
        .unwrap();
    assert_eq!(slugs, vec!["user:list"]);
}

#[tokio::test]
async fn grant_maps_actor_and_logs_and_forbidden_does_not_write() {
    let roles = MockRolePermissionRepository::new();
    let permissions = MockPermissionRepository::new();
    let logger = MockLogger::new();
    let service = RolePermissionManagement::new(
        Arc::new(roles.clone()),
        Arc::new(permissions.clone()),
        Arc::new(MockPermissionGuard::allowing()),
        Arc::new(logger.clone()),
    );
    roles.push_grant(Ok(role_permission(5, 2, 3)));
    service
        .grant_permission(
            &all_permissions_context(),
            GrantPermission {
                role_id: 2,
                permission_id: 3,
            },
        )
        .await
        .unwrap();
    match &roles.calls()[0] {
        Call::Grant { input, .. } => assert_eq!(Some(10), input.created_by),
        other => panic!("unexpected {other:?}"),
    }
    assert!(logger.has(
        backend::domain::models::logger::Level::Info,
        "application/admin/role_permission/grant"
    ));

    let denied = RolePermissionManagement::new(
        Arc::new(roles.clone()),
        Arc::new(permissions.clone()),
        Arc::new(MockPermissionGuard::denying()),
        Arc::new(MockLogger::new()),
    );
    assert!(matches!(
        denied
            .revoke_permission(
                &all_permissions_context(),
                GrantPermission {
                    role_id: 2,
                    permission_id: 3
                }
            )
            .await,
        Err(UsecaseError::Forbidden)
    ));
    assert_eq!(roles.calls().len(), 1);
}
