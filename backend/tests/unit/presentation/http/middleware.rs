use crate::mock::{
    application::auth::session::MockSession,
    support::{
        fixtures::{claims, permissions},
        http::{HttpHarness, request},
    },
};
use axum::http::Method;
use backend::domain::usecases::PageSlice;

#[tokio::test]
async fn protected_routes_require_a_credential_before_running_the_handler() {
    let harness = HttpHarness::new();
    let (status, body, _) = request(&harness.router, Method::GET, "/v1/users", &[], None).await;
    assert_eq!(status, 401);
    assert_eq!(body["code"], "AUTHORIZATION_REQUIRED");
    assert!(harness.session.calls().is_empty());
}

#[tokio::test]
async fn malformed_and_duplicate_headers_fail_before_credential_resolution() {
    let harness = HttpHarness::new();
    let (status, body, _) = request(
        &harness.router,
        Method::GET,
        "/v1/version",
        &[("authorization", "Token abc")],
        None,
    )
    .await;
    assert_eq!(status, 401);
    assert_eq!(body["code"], "AUTHORIZATION_INVALID");
    let (status, body, _) = request(
        &harness.router,
        Method::GET,
        "/v1/version",
        &[("authorization", "Bearer a"), ("authorization", "Bearer b")],
        None,
    )
    .await;
    assert_eq!(status, 400);
    assert_eq!(body["code"], "REQUEST_HEADER_DUPLICATED");
    let (status, body, _) = request(
        &harness.router,
        Method::GET,
        "/v1/version",
        &[("x-request-id", "00000000-0000-0000-0000-000000000000")],
        None,
    )
    .await;
    assert_eq!(status, 400);
    assert_eq!(body["code"], "REQUEST_ID_INVALID");
}

#[tokio::test]
async fn bearer_token_is_resolved_then_hydrated_by_whoami_and_takes_precedence_over_api_key() {
    let harness = HttpHarness::new();
    harness.allow_bearer_with_all_permissions();
    harness.api_key_auth.result(Ok(claims(99, 20)));
    harness.manage_user.list_result(Ok(PageSlice::of(vec![])));
    let (status, body, _) = request(
        &harness.router,
        Method::GET,
        "/v1/users",
        &[
            ("authorization", "Bearer admin-token"),
            ("x-api-key", "may-ignored"),
        ],
        None,
    )
    .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["data"], serde_json::json!([]));
    assert_eq!(
        harness.session.calls(),
        vec!["validate_access:admin-token", "whoami"]
    );
    assert!(harness.api_key_auth.calls().is_empty());
    assert_eq!(
        harness.context.calls(),
        vec!["system", "authenticated:10", "authenticated:10"]
    );
}

#[tokio::test]
async fn api_key_path_validates_claims_then_rehydrates_the_live_permission_snapshot() {
    let harness = HttpHarness::new();
    harness.allow_api_key(permissions(&["user:list"]));
    harness.manage_user.list_result(Ok(PageSlice::of(vec![])));
    let (status, body, _) = request(
        &harness.router,
        Method::GET,
        "/v1/users",
        &[("x-api-key", "may-secret")],
        None,
    )
    .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(harness.api_key_auth.calls(), vec!["may-secret"]);
    assert_eq!(harness.session.calls(), vec!["whoami"]);
}

#[tokio::test]
async fn suspended_or_inactive_account_reported_by_whoami_becomes_401() {
    let harness = HttpHarness::new();
    harness.session.validate_access_result(Ok(claims(10, 20)));
    harness
        .session
        .whoami_result(Err(backend::domain::models::UsecaseError::Unauthorized));
    let (status, body, _) = request(
        &harness.router,
        Method::GET,
        "/v1/users",
        &[("authorization", "Bearer token")],
        None,
    )
    .await;
    assert_eq!(status, 401);
    assert_eq!(body["code"], "ACCOUNT_UNAVAILABLE");
}
