use crate::mock::{
    infrastructure::{
        repository::role::{Call, MockRoleRepository},
        utility::{logger::MockLogger, permission_guard::MockPermissionGuard},
        validator::role::MockRoleValidator,
    },
    support::fixtures::{all_permissions_context, role},
};
use backend::{
    application::admin::RoleManagement,
    domain::{
        contracts::validator::RoleValidator,
        models::{UsecaseError, ValidatorError},
        usecases::admin::role::{CreateRole, ManageRole},
    },
};
use std::sync::Arc;

#[tokio::test]
async fn create_role_validates_maps_actor_and_returns_repository_result() {
    let repository = MockRoleRepository::new();
    let logger = MockLogger::new();
    let service = RoleManagement::new(
        Arc::new(repository.clone()),
        Arc::new(MockPermissionGuard::allowing()),
        Arc::new(MockRoleValidator::new()),
        Arc::new(logger.clone()),
    );
    repository.push_create(Ok(role(7)));
    let created = service
        .create_role(
            &all_permissions_context(),
            CreateRole {
                slug: "admin".into(),
                name: "Admin".into(),
                description: "desc".into(),
                is_default: true,
            },
        )
        .await
        .unwrap();
    assert_eq!(created.id, 7);
    match &repository.calls()[0] {
        Call::Create { input, .. } => {
            assert_eq!(input.slug, "admin");
            assert!(input.is_default);
            assert_eq!(input.created_by, Some(10));
        }
        other => panic!("unexpected {other:?}"),
    }
    assert!(logger.has(
        backend::domain::models::logger::Level::Info,
        "application/admin/role/create"
    ));
}

#[tokio::test]
async fn invalid_role_stops_before_repository_and_forbidden_stops_before_validation() {
    let repository = MockRoleRepository::new();
    let validator = MockRoleValidator::new();
    validator.fail_name(ValidatorError::RoleNameTooShort);
    let service = RoleManagement::new(
        Arc::new(repository.clone()),
        Arc::new(MockPermissionGuard::allowing()),
        Arc::new(validator),
        Arc::new(MockLogger::new()),
    );
    let error = service
        .create_role(
            &all_permissions_context(),
            CreateRole {
                slug: "admin".into(),
                name: "x".into(),
                description: String::new(),
                is_default: false,
            },
        )
        .await
        .unwrap_err();
    assert!(matches!(
        error,
        UsecaseError::Validation(ValidatorError::RoleNameTooShort)
    ));
    assert!(repository.calls().is_empty());

    let denied = RoleManagement::new(
        Arc::new(repository.clone()),
        Arc::new(MockPermissionGuard::denying()),
        Arc::new(MockRoleValidator::new()),
        Arc::new(MockLogger::new()),
    );
    assert!(matches!(
        denied.delete_role(&all_permissions_context(), 1).await,
        Err(UsecaseError::Forbidden)
    ));
}
