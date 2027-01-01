use crate::mock::{
    infrastructure::{
        repository::{
            base_auth::MockBaseAuthRepository, permission::MockPermissionRepository,
            role::MockRoleRepository, role_permission::MockRolePermissionRepository,
            user::MockUserRepository,
        },
        utility::{logger::MockLogger, password::MockPassword, token::MockToken},
    },
    support::fixtures::{
        authenticated_context, base_auth, open_context, permission, role, user, user_view,
    },
};
use backend::{
    application::auth::SessionUsecase,
    domain::{
        contracts::{
            repository::{
                base_auth::BaseAuthRepository, permission::PermissionRepository,
                role::RoleRepository, role_permission::RolePermissionRepository,
                user::UserRepository,
            },
            utility::{Password, Token},
        },
        models::{PasswordError, RefreshClaims, UsecaseError},
        usecases::auth::{RefreshInput, Session, SignInInput, session::SessionUser},
    },
};
use std::sync::Arc;

struct Harness {
    service: SessionUsecase,
    users: MockUserRepository,
    auths: MockBaseAuthRepository,
    roles: MockRoleRepository,
    role_permissions: MockRolePermissionRepository,
    permissions: MockPermissionRepository,
    password: MockPassword,
    token: MockToken,
    logger: MockLogger,
}

fn harness() -> Harness {
    let users = MockUserRepository::new();
    let auths = MockBaseAuthRepository::new();
    let roles = MockRoleRepository::new();
    let role_permissions = MockRolePermissionRepository::new();
    let permissions = MockPermissionRepository::new();
    let password = MockPassword::new();
    let token = MockToken::new();
    let logger = MockLogger::new();
    let service = SessionUsecase::new(
        Arc::new(users.clone()),
        Arc::new(auths.clone()),
        Arc::new(roles.clone()),
        Arc::new(role_permissions.clone()),
        Arc::new(permissions.clone()),
        Arc::new(password.clone()),
        Arc::new(token.clone()),
        Arc::new(logger.clone()),
    );
    Harness {
        service,
        users,
        auths,
        roles,
        role_permissions,
        permissions,
        password,
        token,
        logger,
    }
}

#[tokio::test]
async fn unknown_login_and_wrong_password_are_indistinguishable_and_issue_nothing() {
    let h = harness();
    let context = open_context();
    h.auths.push_find_by_login(Ok(None));
    let unknown = h
        .service
        .sign_in(
            &context,
            SignInInput {
                username: "nobody".into(),
                password: "pw".into(),
            },
        )
        .await
        .unwrap_err();
    assert!(matches!(
        unknown,
        UsecaseError::Password(PasswordError::Mismatch)
    ));

    h.auths.push_find_by_login(Ok(Some(base_auth(1, 10))));
    h.password.compare_result(Err(PasswordError::Mismatch));
    let wrong = h
        .service
        .sign_in(
            &context,
            SignInInput {
                username: "ada".into(),
                password: "bad".into(),
            },
        )
        .await
        .unwrap_err();
    assert!(matches!(
        wrong,
        UsecaseError::Password(PasswordError::Mismatch)
    ));
    assert!(h.token.calls().is_empty());
}

#[tokio::test]
async fn sign_in_builds_live_snapshot_and_issues_both_tokens() {
    let h = harness();
    let context = open_context();
    h.auths.push_find_by_login(Ok(Some(base_auth(1, 10))));
    h.users.push_find_by_id(Ok(Some(user_view(10))));
    h.roles.push_find_by_id(Ok(Some(role(20))));
    h.role_permissions
        .push_find_by_role_slug(Ok(vec!["user:list".into()]));
    h.permissions
        .push_list_by_slugs(Ok(vec![permission(1, "user:list")]));
    let tokens = h
        .service
        .sign_in(
            &context,
            SignInInput {
                username: "ada".into(),
                password: "pw".into(),
            },
        )
        .await
        .unwrap();
    assert_eq!(tokens.access_token, "access-token");
    assert_eq!(tokens.refresh_token, "refresh-token");
    assert_eq!(tokens.snapshot.user.id, 10);
    assert_eq!(tokens.snapshot.user.role_name, "Administrator");
    assert_eq!(tokens.snapshot.permissions.len(), 1);
    assert_eq!(h.token.calls(), vec!["generate_access", "generate_refresh"]);
    assert!(h.logger.has(
        backend::domain::models::logger::Level::Info,
        "application/auth/session/sign_in"
    ));
}

#[tokio::test]
async fn inactive_user_is_rejected_after_password_verification() {
    let h = harness();
    h.auths.push_find_by_login(Ok(Some(base_auth(1, 10))));
    let mut view = user_view(10);
    view.user.is_active = false;
    h.users.push_find_by_id(Ok(Some(view)));
    let error = h
        .service
        .sign_in(
            &open_context(),
            SignInInput {
                username: "ada".into(),
                password: "pw".into(),
            },
        )
        .await
        .unwrap_err();
    assert!(matches!(error, UsecaseError::Unauthorized));
    assert!(h.token.calls().is_empty());
}

#[tokio::test]
async fn refresh_reloads_live_role_and_rejects_invalid_tokens() {
    let h = harness();
    h.token
        .validate_refresh_result(Err(backend::domain::models::TokenError::Expired));
    assert!(matches!(
        h.service
            .refresh(
                &open_context(),
                RefreshInput {
                    refresh_token: "old".into()
                }
            )
            .await,
        Err(UsecaseError::Token(
            backend::domain::models::TokenError::Expired
        ))
    ));
    assert!(h.users.calls().is_empty());

    h.token.validate_refresh_result(Ok(RefreshClaims {
        user_id: 10,
        role_id: 99,
    }));
    h.users.push_find_by_id(Ok(Some(user_view(10))));
    h.roles.push_find_by_id(Ok(Some(role(20))));
    h.role_permissions.push_find_by_role_slug(Ok(vec![]));
    h.permissions.push_list_by_slugs(Ok(vec![]));
    let tokens = h
        .service
        .refresh(
            &open_context(),
            RefreshInput {
                refresh_token: "new".into(),
            },
        )
        .await
        .unwrap();
    assert_eq!(tokens.snapshot.user.role_id, 20);
}

#[tokio::test]
async fn whoami_requires_claims_and_reads_live_state() {
    let h = harness();
    assert!(matches!(
        h.service.whoami(&open_context()).await,
        Err(UsecaseError::Unauthorized)
    ));
    assert!(h.users.calls().is_empty());
    h.users.push_find_by_id(Ok(Some(user_view(10))));
    h.roles.push_find_by_id(Ok(Some(role(20))));
    h.role_permissions.push_find_by_role_slug(Ok(vec![]));
    h.permissions.push_list_by_slugs(Ok(vec![]));
    let snapshot = h.service.whoami(&authenticated_context(&[])).await.unwrap();
    assert_eq!(snapshot.user.id, 10);
}
