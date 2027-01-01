use super::fixtures::{all_permissions_context, claims};
use crate::mock::application::{
    admin::{
        api_key::MockManageApiKey, permission::MockManagePermission, role::MockManageRole,
        role_permission::MockManageRolePermission, user::MockManageUser,
    },
    auth::{api_key::MockApiKeyAuth, password_reset::MockPasswordReset, session::MockSession},
    misc::app_context::MockCreateAppContext,
    profile::{
        account::MockManageAccount, api_key::MockManageOwnApiKey, avatar::MockManageAvatar,
        email_verify::MockManageEmailVerification, password::MockChangePassword,
    },
};
use axum::{
    Router,
    body::{Body, to_bytes},
    http::{HeaderMap, Method, Request, StatusCode, header::CONTENT_TYPE},
};
use backend::domain::{
    models::{AppInfo, Permission, UsecaseError},
    usecases::auth::{SessionSnapshot, SessionTokens, SessionUser},
};
use backend::presentation::http::{Dependencies, HttpConfig, router};
use serde_json::Value;
use std::sync::Arc;
use tower::ServiceExt;

#[derive(Clone)]
pub struct HttpHarness {
    pub router: Router,
    pub context: MockCreateAppContext,
    pub session: MockSession,
    pub api_key_auth: MockApiKeyAuth,
    pub manage_api_key: MockManageApiKey,
    pub manage_role: MockManageRole,
    pub manage_role_permission: MockManageRolePermission,
    pub manage_permission: MockManagePermission,
    pub manage_user: MockManageUser,
    pub manage_account: MockManageAccount,
    pub change_password: MockChangePassword,
    pub manage_avatar: MockManageAvatar,
    pub manage_own_api_key: MockManageOwnApiKey,
    pub manage_email_verification: MockManageEmailVerification,
    pub password_reset: MockPasswordReset,
}

impl HttpHarness {
    pub fn new() -> Self {
        let context = MockCreateAppContext::new();
        let session = MockSession::new();
        let api_key_auth = MockApiKeyAuth::new();
        let manage_api_key = MockManageApiKey::new();
        let manage_role = MockManageRole::new();
        let manage_role_permission = MockManageRolePermission::new();
        let manage_permission = MockManagePermission::new();
        let manage_user = MockManageUser::new();
        let manage_account = MockManageAccount::new();
        let change_password = MockChangePassword::new();
        let manage_avatar = MockManageAvatar::new();
        let manage_own_api_key = MockManageOwnApiKey::new();
        let manage_email_verification = MockManageEmailVerification::new();
        let password_reset = MockPasswordReset::new();
        let router = router(
            Dependencies {
                app_info: AppInfo {
                    name: "backend",
                    version: "0.1.0",
                },
                create_app_context: Arc::new(context.clone()),
                session: Arc::new(session.clone()),
                password_reset: Arc::new(password_reset.clone()),
                validate_api_key: Arc::new(api_key_auth.clone()),
                manage_api_key: Arc::new(manage_api_key.clone()),
                manage_role: Arc::new(manage_role.clone()),
                manage_role_permission: Arc::new(manage_role_permission.clone()),
                manage_permission: Arc::new(manage_permission.clone()),
                manage_user: Arc::new(manage_user.clone()),
                manage_account: Arc::new(manage_account.clone()),
                change_password: Arc::new(change_password.clone()),
                manage_avatar: Arc::new(manage_avatar.clone()),
                manage_own_api_key: Arc::new(manage_own_api_key.clone()),
                manage_email_verification: Arc::new(manage_email_verification.clone()),
            },
            HttpConfig {
                public_api_base_url: "https://api.example.test".into(),
                cors_origins: Vec::new(),
            },
        );
        Self {
            router,
            context,
            session,
            api_key_auth,
            manage_api_key,
            manage_role,
            manage_role_permission,
            manage_permission,
            manage_user,
            manage_account,
            change_password,
            manage_avatar,
            manage_own_api_key,
            manage_email_verification,
            password_reset,
        }
    }

    pub fn allow_bearer(&self, permissions: Vec<Permission>) {
        self.session.validate_access_result(Ok(claims(10, 20)));
        self.session.whoami_result(Ok(SessionSnapshot {
            user: SessionUser {
                id: 10,
                name: "Ada".into(),
                role_id: 20,
                role_name: "Administrator".into(),
                username: Some("ada".into()),
                email: Some("ada@example.test".into()),
            },
            permissions,
        }));
    }

    pub fn allow_bearer_with_all_permissions(&self) {
        self.allow_bearer(all_permissions_context().permissions);
    }

    pub fn allow_api_key(&self, permissions: Vec<Permission>) {
        self.api_key_auth.result(Ok(claims(10, 20)));
        self.session.whoami_result(Ok(SessionSnapshot {
            user: SessionUser {
                id: 10,
                name: "Ada".into(),
                role_id: 20,
                role_name: "Administrator".into(),
                username: Some("ada".into()),
                email: Some("ada@example.test".into()),
            },
            permissions,
        }));
    }
}

impl Default for HttpHarness {
    fn default() -> Self {
        Self::new()
    }
}

pub async fn request(
    router: &Router,
    method: Method,
    uri: &str,
    headers: &[(&str, &str)],
    body: Option<Value>,
) -> (StatusCode, Value, HeaderMap) {
    let mut builder = Request::builder().method(method).uri(uri);
    if body.is_some() {
        builder = builder.header(CONTENT_TYPE, "application/json");
    }
    for (name, value) in headers {
        builder = builder.header(*name, *value);
    }
    let body = match body {
        Some(value) => Body::from(serde_json::to_vec(&value).unwrap()),
        None => Body::empty(),
    };
    let response = router
        .clone()
        .oneshot(builder.body(body).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let response_headers = response.headers().clone();
    let bytes = to_bytes(response.into_body(), 1024 * 1024).await.unwrap();
    let json = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap_or(Value::Null)
    };
    (status, json, response_headers)
}

pub fn bearer(token: &str) -> String {
    format!("Bearer {token}")
}
