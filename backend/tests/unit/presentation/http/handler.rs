use crate::mock::support::{
    fixtures::{api_key, permission, permissions},
    http::{HttpHarness, request},
};
use axum::http::Method;
use backend::domain::{
    models::{
        PasswordError, PasswordResetError, RepositoryError, UsecaseError, ValidatorError,
        entity::ApiKey,
    },
    usecases::{
        PageSlice,
        auth::api_key::IssuedApiKey,
        auth::{SessionSnapshot, SessionTokens, SessionUser},
    },
};

fn snapshot(permissions: Vec<backend::domain::models::Permission>) -> SessionSnapshot {
    SessionSnapshot {
        user: SessionUser {
            id: 10,
            name: "Ada".into(),
            role_id: 20,
            role_name: "Administrator".into(),
            username: Some("ada".into()),
            email: Some("ada@example.test".into()),
        },
        permissions,
    }
}

#[tokio::test]
async fn sign_in_returns_tokens_user_and_permission_slugs() {
    let harness = HttpHarness::new();
    harness.session.sign_in_result(Ok(SessionTokens {
        access_token: "access".into(),
        refresh_token: "refresh".into(),
        snapshot: snapshot(permissions(&["user:list", "role:list"])),
    }));
    let (status, body, _) = request(
        &harness.router,
        Method::POST,
        "/v1/auth/sign-in",
        &[],
        Some(serde_json::json!({"username": "ada", "password": "pw"})),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["access_token"], "access");
    assert_eq!(body["refresh_token"], "refresh");
    assert_eq!(body["user"]["name"], "Ada");
    assert_eq!(
        body["permissions"],
        serde_json::json!(["user:list", "role:list"])
    );
}

#[tokio::test]
async fn sign_in_errors_map_to_stable_http_contracts() {
    let harness = HttpHarness::new();
    harness
        .session
        .sign_in_result(Err(UsecaseError::Password(PasswordError::Mismatch)));
    let (status, body, _) = request(
        &harness.router,
        Method::POST,
        "/v1/auth/sign-in",
        &[],
        Some(serde_json::json!({"username": "ada", "password": "bad"})),
    )
    .await;
    assert_eq!(status, 401);
    assert_eq!(body["code"], "INVALID_CREDENTIALS");

    let harness = HttpHarness::new();
    harness
        .session
        .sign_in_result(Err(UsecaseError::Repository(RepositoryError::Failure {
            source: Box::new(std::io::Error::other("db")),
        })));
    let (status, body, _) = request(
        &harness.router,
        Method::POST,
        "/v1/auth/sign-in",
        &[],
        Some(serde_json::json!({"username": "ada", "password": "pw"})),
    )
    .await;
    assert_eq!(status, 500);
    assert_eq!(body["code"], "SIGN_IN_FAILED");
    assert!(!body["message"].as_str().unwrap().contains("db"));
}

#[tokio::test]
async fn admin_create_api_key_returns_201_and_one_time_secret() {
    let harness = HttpHarness::new();
    harness.allow_bearer_with_all_permissions();
    harness.manage_api_key.create_result(Ok(IssuedApiKey {
        key: api_key(7, 5, "hash"),
        raw: "may-secret-once".into(),
    }));
    let (status, body, _) = request(
        &harness.router,
        Method::POST,
        "/v1/api-keys",
        &[("authorization", "Bearer token")],
        Some(serde_json::json!({"user_id": 5, "name": "production", "description": "release"})),
    )
    .await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(body["key"], "may-secret-once");
    assert_eq!(body["api_key"]["id"], 7);
    assert_eq!(body["api_key"]["hashed_key"], serde_json::Value::Null);
}

#[tokio::test]
async fn admin_api_key_error_map_covers_validation_conflict_forbidden_and_internal() {
    for (error, status, code) in [
        (
            UsecaseError::Validation(ValidatorError::ApiKeyNameTooShort),
            400,
            "API_KEY_NAME_TOO_SHORT",
        ),
        (
            UsecaseError::Repository(RepositoryError::ApiKeyNameConflict),
            409,
            "API_KEY_NAME_TAKEN",
        ),
        (
            UsecaseError::Repository(RepositoryError::UserNotFound),
            404,
            "USER_NOT_FOUND",
        ),
        (UsecaseError::Forbidden, 403, "PERMISSION_DENIED"),
        (
            UsecaseError::ApiKey(backend::domain::models::ApiKeyError::GenerationFailed),
            500,
            "API_KEY_CREATE_FAILED",
        ),
    ] {
        let harness = HttpHarness::new();
        harness.allow_bearer_with_all_permissions();
        harness.manage_api_key.create_result(Err(error));
        let (actual_status, body, _) = request(
            &harness.router,
            Method::POST,
            "/v1/api-keys",
            &[("authorization", "Bearer token")],
            Some(serde_json::json!({"user_id": 5, "name": "prod"})),
        )
        .await;
        assert_eq!(actual_status, status);
        assert_eq!(body["code"], code);
    }
}

#[tokio::test]
async fn admin_list_api_keys_returns_page_and_empty_data_shape() {
    let harness = HttpHarness::new();
    harness.allow_bearer_with_all_permissions();
    harness
        .manage_api_key
        .list_result(Ok(PageSlice::new(vec![api_key(1, 5, "h")], 11)));
    let (status, body, _) = request(
        &harness.router,
        Method::GET,
        "/v1/api-keys?limit=2000&offset=3",
        &[("authorization", "Bearer token")],
        None,
    )
    .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["data"].as_array().unwrap().len(), 1);
    assert_eq!(body["page"]["limit"], 100);
    assert_eq!(body["page"]["offset"], 3);
    assert_eq!(body["page"]["total"], 11);
}

#[tokio::test]
async fn malformed_json_and_query_are_mapped_to_request_errors() {
    let harness = HttpHarness::new();
    let (status, body, _) = request(
        &harness.router,
        Method::POST,
        "/v1/auth/sign-in",
        &[],
        Some(serde_json::json!({"username": "ada", "password": "pw", "extra": true})),
    )
    .await;
    assert_eq!(status, 400);
    assert_eq!(body["code"], "REQUEST_BODY_INVALID");
    let (status, body, _) = request(
        &harness.router,
        Method::GET,
        "/v1/version?unexpected=1",
        &[],
        None,
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(body["name"], "backend");
}

#[tokio::test]
async fn profile_account_response_omits_credentials_secrets_and_maps_errors() {
    let harness = HttpHarness::new();
    harness.allow_bearer_with_all_permissions();
    harness.manage_account.get_result(Ok(
        backend::domain::usecases::profile::account::AccountDetail {
            user: crate::mock::support::fixtures::user(10),
            credentials: Some(crate::mock::support::fixtures::base_auth(1, 10)),
            avatar_url: Some("https://storage.test/avatar.png".into()),
        },
    ));
    let (status, body, _) = request(
        &harness.router,
        Method::GET,
        "/v1/profile",
        &[("authorization", "Bearer token")],
        None,
    )
    .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["id"], 10);
    assert_eq!(body["credentials"]["username"], "ada");
    assert_eq!(
        body["credentials"]["password_hash"],
        serde_json::Value::Null
    );
    assert_eq!(body["avatar_url"], "https://storage.test/avatar.png");

    let harness = HttpHarness::new();
    harness.allow_bearer_with_all_permissions();
    harness
        .manage_account
        .get_result(Err(UsecaseError::Repository(RepositoryError::UserNotFound)));
    let (status, body, _) = request(
        &harness.router,
        Method::GET,
        "/v1/profile",
        &[("authorization", "Bearer token")],
        None,
    )
    .await;
    assert_eq!(status, 404);
    assert_eq!(body["code"], "PROFILE_NOT_FOUND");
}

#[tokio::test]
async fn role_create_errors_cover_validation_conflict_and_forbidden() {
    for (error, status, code) in [
        (
            UsecaseError::Validation(ValidatorError::RoleNameTooShort),
            400,
            "ROLE_NAME_TOO_SHORT",
        ),
        (
            UsecaseError::Repository(RepositoryError::RoleSlugConflict),
            409,
            "ROLE_SLUG_TAKEN",
        ),
        (UsecaseError::Forbidden, 403, "PERMISSION_DENIED"),
    ] {
        let harness = HttpHarness::new();
        harness.allow_bearer_with_all_permissions();
        harness.manage_role.create_result(Err(error));
        let (actual_status, body, _) = request(
            &harness.router,
            Method::POST,
            "/v1/roles",
            &[("authorization", "Bearer token")],
            Some(serde_json::json!({"slug": "admin", "name": "x"})),
        )
        .await;
        assert_eq!(actual_status, status);
        assert_eq!(body["code"], code);
    }
}

#[tokio::test]
async fn password_reset_request_projects_challenge_and_maps_unavailable() {
    let harness = HttpHarness::new();
    harness.password_reset.request_result(Ok(
        backend::domain::usecases::auth::password_reset::PasswordResetChallenge {
            email_hint: "a***@example.test".into(),
            session_id: "session-1".into(),
            expires_at: chrono::Utc::now(),
            expires_in_seconds: 600,
            resend_after_seconds: 30,
        },
    ));
    let (status, body, _) = request(
        &harness.router,
        Method::POST,
        "/v1/auth/password-reset",
        &[],
        Some(serde_json::json!({"identifier": "ada"})),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["email_hint"], "a***@example.test");
    assert_eq!(body["session_id"], "session-1");
    assert_eq!(body["expires_in_seconds"], 600);

    let harness = HttpHarness::new();
    harness
        .password_reset
        .request_result(Err(UsecaseError::PasswordReset(
            PasswordResetError::NotConfigured,
        )));
    let (status, body, _) = request(
        &harness.router,
        Method::POST,
        "/v1/auth/password-reset",
        &[],
        Some(serde_json::json!({"identifier": "ada"})),
    )
    .await;
    assert_eq!(status, 503);
    assert_eq!(body["code"], "PASSWORD_RESET_UNAVAILABLE");
}

#[tokio::test]
async fn unknown_routes_and_methods_return_safe_envelopes() {
    let harness = HttpHarness::new();
    let (status, body, _) = request(&harness.router, Method::GET, "/v1/missing", &[], None).await;
    assert_eq!(status, 404);
    assert_eq!(body["code"], "ROUTE_NOT_FOUND");
    let (status, body, _) =
        request(&harness.router, Method::DELETE, "/v1/version", &[], None).await;
    assert_eq!(status, 405);
    assert_eq!(body["code"], "METHOD_NOT_ALLOWED");
}
