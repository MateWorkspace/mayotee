use std::sync::Arc;

use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use backend::{
    domain::{
        contracts::repository::user::UserView,
        models::{
            AccessClaims, AppContext, AppInfo, PasswordResetError, Permission, RepositoryError,
            TokenError, UsecaseError,
            entity::{ApiKey, BaseAuth, User},
        },
        usecases::{
            PageSlice, UsecaseFuture,
            admin::{
                CreateApiKey, ListApiKeys, ListUserApiKeys, ManageApiKey, ManagePermission,
                ManageRole, ManageRolePermission, ManageUser, SetApiKeyActive,
                permission::{ListPermissions, PermissionGroup},
                role::{CreateRole, ListRoles, UpdateRole},
                role_permission::GrantPermission,
                user::{CreateUser, ListUsers, UpdateUser},
            },
            auth::{
                ApiKeyAuth, PasswordReset, RefreshInput, Session, SessionSnapshot, SessionTokens,
                SessionUser, SignInInput,
                password_reset::{
                    CompletePasswordReset, PasswordResetChallenge, RequestPasswordReset,
                    ResendPasswordReset, VerifyPasswordReset,
                },
            },
            misc::CreateAppContext,
            profile::{
                AccountDetail, ChangePassword, ChangePasswordInput, CreateOwnApiKey,
                EmailVerificationChallenge, ManageAccount, ManageAvatar, ManageEmailVerification,
                ManageOwnApiKey, UpdateAccount, UploadAvatar, avatar::AvatarResult,
                email_verify::VerifyEmail,
            },
        },
    },
    presentation::http::{Dependencies, HttpConfig, router},
};
use chrono::Utc;
use serde_json::{Value, json};
use tower::ServiceExt;

fn admin_claims() -> AccessClaims {
    AccessClaims {
        user_id: 1,
        role_id: 2,
        name: "Ada".into(),
        role_name: "Administrator".into(),
        username: Some("ada".into()),
        email: Some("ada@example.test".into()),
    }
}

fn permission(slug: &str) -> Permission {
    Permission {
        id: 1,
        slug: slug.into(),
        name: slug.into(),
        description: String::new(),
        created_at: Utc::now(),
    }
}

fn unreachable_repository<'a, T: Send + 'a>() -> UsecaseFuture<'a, T> {
    Box::pin(async { Err(UsecaseError::Repository(RepositoryError::Unimplemented)) })
}

fn empty_page<'a, T: Send + 'a>() -> UsecaseFuture<'a, PageSlice<T>> {
    Box::pin(async { Ok(PageSlice::of(Vec::new())) })
}

struct StubContext;

impl CreateAppContext for StubContext {
    fn create<'a>(
        &'a self,
        actor: Option<String>,
        request_id: Option<uuid::Uuid>,
        access: Option<AccessClaims>,
        permissions: Option<Vec<Permission>>,
    ) -> UsecaseFuture<'a, AppContext> {
        Box::pin(async move {
            Ok(AppContext {
                actor,
                request_id,
                trace_id: uuid::Uuid::new_v4(),
                access,
                permissions: permissions.unwrap_or_default(),
            })
        })
    }

    fn create_open<'a>(&'a self, request_id: Option<uuid::Uuid>) -> UsecaseFuture<'a, AppContext> {
        Box::pin(async move {
            Ok(AppContext {
                actor: Some("open".into()),
                request_id,
                trace_id: uuid::Uuid::new_v4(),
                access: None,
                permissions: Vec::new(),
            })
        })
    }

    fn create_system<'a>(
        &'a self,
        request_id: Option<uuid::Uuid>,
    ) -> UsecaseFuture<'a, AppContext> {
        Box::pin(async move {
            Ok(AppContext {
                actor: Some("system".into()),
                request_id,
                trace_id: uuid::Uuid::new_v4(),
                access: None,
                permissions: Vec::new(),
            })
        })
    }

    fn create_authenticated<'a>(
        &'a self,
        claims: AccessClaims,
        request_id: Option<uuid::Uuid>,
        permissions: Option<Vec<Permission>>,
    ) -> UsecaseFuture<'a, AppContext> {
        Box::pin(async move {
            Ok(AppContext {
                actor: Some(claims.name.clone()),
                request_id,
                trace_id: uuid::Uuid::new_v4(),
                access: Some(claims),
                permissions: permissions.unwrap_or_default(),
            })
        })
    }
}

struct StubSession;

impl StubSession {
    fn snapshot(claims: AccessClaims) -> SessionSnapshot {
        SessionSnapshot {
            user: SessionUser {
                id: claims.user_id,
                name: claims.name,
                role_id: claims.role_id,
                role_name: claims.role_name,
                username: claims.username,
                email: claims.email,
            },
            permissions: vec![permission("role:list"), permission("apikey:list")],
        }
    }
}

impl Session for StubSession {
    fn sign_in<'a>(
        &'a self,
        _context: &'a AppContext,
        _input: SignInInput,
    ) -> UsecaseFuture<'a, SessionTokens> {
        Box::pin(async {
            Ok(SessionTokens {
                access_token: "access".into(),
                refresh_token: "refresh".into(),
                snapshot: Self::snapshot(admin_claims()),
            })
        })
    }

    fn validate_access<'a>(
        &'a self,
        _context: &'a AppContext,
        access_token: &'a str,
    ) -> UsecaseFuture<'a, AccessClaims> {
        let token = access_token.to_owned();
        Box::pin(async move {
            if token == "admin-token" {
                Ok(admin_claims())
            } else {
                Err(UsecaseError::Token(TokenError::Invalid))
            }
        })
    }

    fn refresh<'a>(
        &'a self,
        _context: &'a AppContext,
        _input: RefreshInput,
    ) -> UsecaseFuture<'a, SessionTokens> {
        Box::pin(async {
            Ok(SessionTokens {
                access_token: "next-access".into(),
                refresh_token: "next-refresh".into(),
                snapshot: Self::snapshot(admin_claims()),
            })
        })
    }

    fn whoami<'a>(&'a self, context: &'a AppContext) -> UsecaseFuture<'a, SessionSnapshot> {
        let claims = context.access.clone();
        Box::pin(async move {
            let Some(claims) = claims else {
                return Err(UsecaseError::Unauthorized);
            };
            Ok(Self::snapshot(claims))
        })
    }
}

struct StubPasswordReset;

impl PasswordReset for StubPasswordReset {
    fn request_reset<'a>(
        &'a self,
        _: &'a AppContext,
        _: RequestPasswordReset,
    ) -> UsecaseFuture<'a, PasswordResetChallenge> {
        Box::pin(async {
            Err(UsecaseError::PasswordReset(
                PasswordResetError::NotConfigured,
            ))
        })
    }

    fn resend_reset<'a>(
        &'a self,
        _: &'a AppContext,
        _: ResendPasswordReset,
    ) -> UsecaseFuture<'a, PasswordResetChallenge> {
        Box::pin(async {
            Err(UsecaseError::PasswordReset(
                PasswordResetError::NotConfigured,
            ))
        })
    }

    fn verify_reset<'a>(
        &'a self,
        _: &'a AppContext,
        _: VerifyPasswordReset,
    ) -> UsecaseFuture<'a, ()> {
        unreachable_repository()
    }

    fn complete_reset<'a>(
        &'a self,
        _: &'a AppContext,
        _: CompletePasswordReset,
    ) -> UsecaseFuture<'a, ()> {
        unreachable_repository()
    }
}

struct StubApiKeyAuth;

impl ApiKeyAuth for StubApiKeyAuth {
    fn validate_api_key<'a>(
        &'a self,
        _: &'a AppContext,
        raw_key: &'a str,
    ) -> UsecaseFuture<'a, AccessClaims> {
        let value = raw_key.to_owned();
        Box::pin(async move {
            if value == "may-good" {
                Ok(admin_claims())
            } else {
                Err(UsecaseError::Unauthorized)
            }
        })
    }
}

struct StubManageApiKey;

impl ManageApiKey for StubManageApiKey {
    fn list_api_keys<'a>(
        &'a self,
        _: &'a AppContext,
        _: ListApiKeys,
    ) -> UsecaseFuture<'a, PageSlice<ApiKey>> {
        empty_page()
    }

    fn list_user_api_keys<'a>(
        &'a self,
        _: &'a AppContext,
        _: ListUserApiKeys,
    ) -> UsecaseFuture<'a, PageSlice<ApiKey>> {
        empty_page()
    }

    fn create_api_key<'a>(
        &'a self,
        _: &'a AppContext,
        _: CreateApiKey,
    ) -> UsecaseFuture<'a, backend::domain::usecases::auth::IssuedApiKey> {
        unreachable_repository()
    }

    fn rotate_api_key<'a>(
        &'a self,
        _: &'a AppContext,
        _: i64,
    ) -> UsecaseFuture<'a, backend::domain::usecases::auth::IssuedApiKey> {
        unreachable_repository()
    }

    fn set_api_key_active<'a>(
        &'a self,
        _: &'a AppContext,
        _: SetApiKeyActive,
    ) -> UsecaseFuture<'a, ApiKey> {
        unreachable_repository()
    }

    fn delete_api_key<'a>(&'a self, _: &'a AppContext, _: i64) -> UsecaseFuture<'a, ()> {
        unreachable_repository()
    }
}

struct StubRole;

impl ManageRole for StubRole {
    fn create_role<'a>(
        &'a self,
        _: &'a AppContext,
        _: CreateRole,
    ) -> UsecaseFuture<'a, backend::domain::models::entity::Role> {
        unreachable_repository()
    }

    fn update_role<'a>(
        &'a self,
        _: &'a AppContext,
        _: UpdateRole,
    ) -> UsecaseFuture<'a, backend::domain::models::entity::Role> {
        unreachable_repository()
    }

    fn delete_role<'a>(&'a self, _: &'a AppContext, _: i64) -> UsecaseFuture<'a, ()> {
        unreachable_repository()
    }

    fn list_roles<'a>(
        &'a self,
        context: &'a AppContext,
        _: ListRoles,
    ) -> UsecaseFuture<'a, PageSlice<backend::domain::models::entity::Role>> {
        if context
            .permissions
            .iter()
            .any(|permission| permission.slug == "role:list")
        {
            empty_page()
        } else {
            Box::pin(async { Err(UsecaseError::Forbidden) })
        }
    }
}

struct StubRolePermission;

impl ManageRolePermission for StubRolePermission {
    fn get_role_permissions<'a>(
        &'a self,
        _: &'a AppContext,
        _: i64,
    ) -> UsecaseFuture<'a, Vec<String>> {
        unreachable_repository()
    }

    fn grant_permission<'a>(
        &'a self,
        _: &'a AppContext,
        _: GrantPermission,
    ) -> UsecaseFuture<'a, ()> {
        unreachable_repository()
    }

    fn revoke_permission<'a>(
        &'a self,
        _: &'a AppContext,
        _: GrantPermission,
    ) -> UsecaseFuture<'a, ()> {
        unreachable_repository()
    }
}

struct StubPermission;

impl ManagePermission for StubPermission {
    fn list_permissions<'a>(
        &'a self,
        _: &'a AppContext,
        _: ListPermissions,
    ) -> UsecaseFuture<'a, PageSlice<Permission>> {
        empty_page()
    }

    fn list_grouped_permissions<'a>(
        &'a self,
        _: &'a AppContext,
    ) -> UsecaseFuture<'a, Vec<PermissionGroup>> {
        Box::pin(async { Ok(Vec::new()) })
    }
}

struct StubUser;

impl ManageUser for StubUser {
    fn create_user<'a>(&'a self, _: &'a AppContext, _: CreateUser) -> UsecaseFuture<'a, User> {
        unreachable_repository()
    }

    fn update_user<'a>(&'a self, _: &'a AppContext, _: UpdateUser) -> UsecaseFuture<'a, User> {
        unreachable_repository()
    }

    fn delete_user<'a>(&'a self, _: &'a AppContext, _: i64) -> UsecaseFuture<'a, ()> {
        unreachable_repository()
    }

    fn reset_password<'a>(&'a self, _: &'a AppContext, _: i64, _: String) -> UsecaseFuture<'a, ()> {
        unreachable_repository()
    }

    fn list_users<'a>(
        &'a self,
        _: &'a AppContext,
        _: ListUsers,
    ) -> UsecaseFuture<'a, PageSlice<UserView>> {
        empty_page()
    }

    fn get_user<'a>(&'a self, _: &'a AppContext, _: i64) -> UsecaseFuture<'a, UserView> {
        unreachable_repository()
    }
}

struct StubAccount;

impl ManageAccount for StubAccount {
    fn get_account<'a>(&'a self, _: &'a AppContext) -> UsecaseFuture<'a, AccountDetail> {
        Box::pin(async {
            let now = Utc::now();
            Ok(AccountDetail {
                user: User {
                    id: 1,
                    role_id: 2,
                    name: "Ada".into(),
                    bio: "bio".into(),
                    avatar_path: Some("avatar.png".into()),
                    is_active: true,
                    suspended_until: None,
                    created_at: now,
                    updated_at: None,
                    created_by: None,
                    updated_by: None,
                },
                credentials: Some(BaseAuth {
                    id: 3,
                    user_id: 1,
                    username: "ada".into(),
                    password_hash: "secret-hash".into(),
                    email: Some("ada@example.test".into()),
                    is_email_verified: true,
                    created_at: now,
                    updated_at: None,
                    created_by: None,
                    updated_by: None,
                }),
                avatar_url: Some("https://cdn.example.test/avatar.png".into()),
            })
        })
    }

    fn update_account<'a>(
        &'a self,
        _: &'a AppContext,
        _: UpdateAccount,
    ) -> UsecaseFuture<'a, AccountDetail> {
        unreachable_repository()
    }
}

struct StubPassword;

impl ChangePassword for StubPassword {
    fn change_password<'a>(
        &'a self,
        _: &'a AppContext,
        _: ChangePasswordInput,
    ) -> UsecaseFuture<'a, ()> {
        unreachable_repository()
    }
}

struct StubAvatar;

impl ManageAvatar for StubAvatar {
    fn upload_avatar<'a>(
        &'a self,
        _: &'a AppContext,
        _: UploadAvatar,
    ) -> UsecaseFuture<'a, AvatarResult> {
        unreachable_repository()
    }

    fn remove_avatar<'a>(&'a self, _: &'a AppContext) -> UsecaseFuture<'a, ()> {
        unreachable_repository()
    }

    fn read_avatar_url<'a>(&'a self, _: &'a AppContext) -> UsecaseFuture<'a, Option<String>> {
        unreachable_repository()
    }
}

struct StubOwnApiKey;

impl ManageOwnApiKey for StubOwnApiKey {
    fn list_own_api_keys<'a>(
        &'a self,
        _: &'a AppContext,
        _: backend::domain::usecases::Page,
    ) -> UsecaseFuture<'a, PageSlice<ApiKey>> {
        empty_page()
    }

    fn create_own_api_key<'a>(
        &'a self,
        _: &'a AppContext,
        _: CreateOwnApiKey,
    ) -> UsecaseFuture<'a, backend::domain::usecases::auth::IssuedApiKey> {
        unreachable_repository()
    }

    fn rotate_own_api_key<'a>(
        &'a self,
        _: &'a AppContext,
        _: i64,
    ) -> UsecaseFuture<'a, backend::domain::usecases::auth::IssuedApiKey> {
        unreachable_repository()
    }

    fn set_own_api_key_active<'a>(
        &'a self,
        _: &'a AppContext,
        _: i64,
        _: bool,
    ) -> UsecaseFuture<'a, ApiKey> {
        unreachable_repository()
    }

    fn delete_own_api_key<'a>(&'a self, _: &'a AppContext, _: i64) -> UsecaseFuture<'a, ()> {
        unreachable_repository()
    }
}

struct StubEmailVerification;

impl ManageEmailVerification for StubEmailVerification {
    fn send_email_verification<'a>(
        &'a self,
        _: &'a AppContext,
    ) -> UsecaseFuture<'a, EmailVerificationChallenge> {
        unreachable_repository()
    }

    fn verify_email<'a>(&'a self, _: &'a AppContext, _: VerifyEmail) -> UsecaseFuture<'a, ()> {
        unreachable_repository()
    }
}

fn stub_app() -> axum::Router {
    router(
        Dependencies {
            app_info: AppInfo {
                name: "backend",
                version: "0.1.0",
            },
            create_app_context: Arc::new(StubContext),
            session: Arc::new(StubSession),
            password_reset: Arc::new(StubPasswordReset),
            validate_api_key: Arc::new(StubApiKeyAuth),
            manage_api_key: Arc::new(StubManageApiKey),
            manage_role: Arc::new(StubRole),
            manage_role_permission: Arc::new(StubRolePermission),
            manage_permission: Arc::new(StubPermission),
            manage_user: Arc::new(StubUser),
            manage_account: Arc::new(StubAccount),
            change_password: Arc::new(StubPassword),
            manage_avatar: Arc::new(StubAvatar),
            manage_own_api_key: Arc::new(StubOwnApiKey),
            manage_email_verification: Arc::new(StubEmailVerification),
        },
        HttpConfig {
            public_api_base_url: "https://api.example.test/api".into(),
            cors_origins: vec!["https://app.example.test".into()],
        },
    )
}

async fn send(request: Request<Body>) -> (StatusCode, Value) {
    let response = stub_app().oneshot(request).await.expect("router answers");
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body readable");
    let value = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap_or(Value::Null)
    };
    (status, value)
}

fn get(uri: &str) -> Request<Body> {
    Request::builder()
        .uri(uri)
        .header("authorization", "Bearer admin-token")
        .body(Body::empty())
        .unwrap()
}

fn operations(document: &Value) -> Vec<String> {
    let mut operations = Vec::new();
    for (path, item) in document["paths"].as_object().expect("paths") {
        for method in item.as_object().expect("path item").keys() {
            if matches!(method.as_str(), "get" | "post" | "put" | "patch" | "delete") {
                operations.push(format!("{} {path}", method.to_uppercase()));
            }
        }
    }
    operations.sort();
    operations
}

#[tokio::test]
async fn openapi_document_covers_every_operation() {
    let (status, document) = send(
        Request::builder()
            .uri("/v1/openapi.json")
            .body(Body::empty())
            .unwrap(),
    )
    .await;

    assert_eq!(status, StatusCode::OK);
    let operations = operations(&document);
    assert_eq!(operations.len(), 41, "operations: {operations:#?}");

    for expected in [
        "GET /v1/version",
        "POST /v1/auth/sign-in",
        "POST /v1/auth/refresh",
        "GET /v1/auth/me",
        "POST /v1/auth/password-reset",
        "POST /v1/auth/password-reset/resend",
        "POST /v1/auth/password-reset/verify",
        "POST /v1/auth/password-reset/complete",
        "GET /v1/profile",
        "PATCH /v1/profile",
        "PUT /v1/profile/password",
        "PUT /v1/profile/avatar",
        "DELETE /v1/profile/avatar",
        "GET /v1/profile/api-keys",
        "POST /v1/profile/api-keys",
        "PATCH /v1/profile/api-keys/{id}",
        "DELETE /v1/profile/api-keys/{id}",
        "POST /v1/profile/api-keys/{id}/rotate",
        "POST /v1/profile/email/verification",
        "POST /v1/profile/email/verification/verify",
        "GET /v1/api-keys",
        "POST /v1/api-keys",
        "GET /v1/users/{id}/api-keys",
        "PATCH /v1/api-keys/{id}",
        "DELETE /v1/api-keys/{id}",
        "POST /v1/api-keys/{id}/rotate",
        "GET /v1/roles",
        "POST /v1/roles",
        "PATCH /v1/roles/{id}",
        "DELETE /v1/roles/{id}",
        "GET /v1/roles/{id}/permissions",
        "POST /v1/roles/{id}/permissions",
        "DELETE /v1/roles/{id}/permissions/{permission_id}",
        "GET /v1/permissions",
        "GET /v1/permissions/grouped",
        "GET /v1/users",
        "POST /v1/users",
        "GET /v1/users/{id}",
        "PATCH /v1/users/{id}",
        "DELETE /v1/users/{id}",
        "PUT /v1/users/{id}/password",
    ] {
        assert!(
            operations.iter().any(|operation| operation == expected),
            "missing {expected}"
        );
    }

    assert_eq!(document["tags"].as_array().expect("tags").len(), 7);
    assert!(document["components"]["securitySchemes"]["bearer"].is_object());
    assert!(document["components"]["securitySchemes"]["apiKey"].is_object());
    assert_eq!(
        document["servers"][0]["url"],
        "https://api.example.test/api"
    );
    for schema in [
        "ErrorResponse",
        "PageResponse",
        "AuditResponse",
        "SignInRequest",
        "SessionResponse",
        "AvatarUploadRequest",
        "AccountResponse",
        "UserViewResponse",
        "RoleResponse",
        "PermissionGroupListResponse",
    ] {
        assert!(
            document["components"]["schemas"][schema].is_object(),
            "missing schema {schema}"
        );
    }
    assert!(
        document["paths"]["/v1/auth/sign-in"]["post"]
            .get("security")
            .is_none(),
        "sign-in must remain public"
    );
    assert!(
        document["paths"]["/v1/roles"]["get"]["security"]
            .as_array()
            .is_some_and(|security| security.len() == 2),
        "protected operations must offer both credential schemes"
    );
}

#[tokio::test]
async fn public_routes_return_metadata_and_sessions() {
    let (status, version) = send(
        Request::builder()
            .uri("/v1/version")
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(version["name"], "backend");
    assert_eq!(version["version"], "0.1.0");

    let (status, session) = send(
        Request::builder()
            .method("POST")
            .uri("/v1/auth/sign-in")
            .header("content-type", "application/json")
            .body(Body::from(
                json!({"username":"ada","password":"secret"}).to_string(),
            ))
            .unwrap(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(session["access_token"], "access");
    assert_eq!(session["refresh_token"], "refresh");
    assert_eq!(session["user"]["username"], "ada");
    assert_eq!(session["user"]["email"], "ada@example.test");
    assert_eq!(session["permissions"], json!(["role:list", "apikey:list"]));
    assert!(session["user"].get("role").is_none());
}

#[tokio::test]
async fn protected_routes_require_and_resolve_credentials() {
    let (status, body) = send(
        Request::builder()
            .uri("/v1/roles")
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(body["code"], "AUTHORIZATION_REQUIRED");

    let (status, _) = send(get("/v1/roles")).await;
    assert_eq!(status, StatusCode::OK);

    let (status, _) = send(
        Request::builder()
            .uri("/v1/roles")
            .header("x-api-key", "may-good")
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let (status, body) = send(
        Request::builder()
            .uri("/v1/roles")
            .header("authorization", "Bearer bad-token")
            .header("x-api-key", "may-good")
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(body["code"], "ACCESS_TOKEN_INVALID");

    let (status, body) = send(
        Request::builder()
            .uri("/v1/roles")
            .header("x-api-key", "may-bad")
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(body["code"], "API_KEY_INVALID");
}

#[tokio::test]
async fn request_headers_are_validated_and_propagated() {
    let (status, body) = send(
        Request::builder()
            .uri("/v1/roles")
            .header("authorization", "Basic abc")
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(body["code"], "AUTHORIZATION_INVALID");

    let (status, body) = send(
        Request::builder()
            .uri("/v1/roles")
            .header("authorization", "Bearer admin-token")
            .header("x-request-id", "not-a-uuid")
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["code"], "REQUEST_ID_INVALID");

    let (status, _) = send(
        Request::builder()
            .uri("/v1/roles")
            .header("authorization", "Bearer admin-token")
            .header("x-request-id", uuid::Uuid::new_v4().to_string())
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
}

#[tokio::test]
async fn list_queries_and_paths_are_parsed() {
    for path in [
        "/v1/roles",
        "/v1/roles?limit=5&offset=0&is_default=true",
        "/v1/api-keys?limit=5&name_contains=prod",
        "/v1/users/1/api-keys?limit=5",
        "/v1/permissions?limit=5",
        "/v1/users?limit=5&is_active=true&search=ada",
        "/v1/profile/api-keys?limit=5",
    ] {
        let (status, _) = send(get(path)).await;
        assert_eq!(status, StatusCode::OK, "{path}");
    }

    let (status, body) = send(get("/v1/roles?limit=abc")).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["code"], "REQUEST_QUERY_INVALID");

    let (status, body) = send(get("/v1/roles/not-a-number/permissions")).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["code"], "REQUEST_PATH_INVALID");
}

#[tokio::test]
async fn account_response_hides_secrets_and_phone_fields() {
    let (status, account) = send(get("/v1/profile")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(account["credentials"]["username"], "ada");
    assert_eq!(account["credentials"]["is_email_verified"], true);
    assert_eq!(account["avatar_url"], "https://cdn.example.test/avatar.png");
    assert!(account["credentials"].get("phone").is_none());
    assert!(account.get("phone").is_none());
    let text = account.to_string();
    assert!(!text.contains("secret-hash"));
    assert!(!text.contains("password_hash"));
    assert!(!text.contains("phone"));
}

#[tokio::test]
async fn unknown_bodies_and_routes_fail_with_safe_errors() {
    let (status, body) = send(
        Request::builder()
            .method("POST")
            .uri("/v1/auth/sign-in")
            .header("content-type", "application/json")
            .body(Body::from(
                json!({"username":"ada","password":"secret","extra":true}).to_string(),
            ))
            .unwrap(),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["code"], "REQUEST_BODY_INVALID");

    let (status, body) = send(get("/v1/missing")).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["code"], "ROUTE_NOT_FOUND");

    let (status, body) = send(
        Request::builder()
            .method("PUT")
            .uri("/v1/version")
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(status, StatusCode::METHOD_NOT_ALLOWED);
    assert_eq!(body["code"], "METHOD_NOT_ALLOWED");
}
