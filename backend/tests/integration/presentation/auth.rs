use axum::http::{Method, StatusCode};

use crate::support::{fixtures, http, runtime};

#[tokio::test]
async fn sign_in_me_refresh_and_authorization_gate_work_end_to_end() {
    let context = runtime::begin().await;
    let admin = fixtures::seed_admin(&context.pool).await;

    let version = http::send(&context.router, Method::GET, "/v1/version", &[], None).await;
    assert_eq!(version.status, StatusCode::OK);
    assert_eq!(version.body["name"], "backend");

    let session = http::sign_in(&context.router, &admin.username, &admin.password).await;
    assert_eq!(session.user_id, admin.user_id);
    let authorization = http::bearer(&session.access_token);

    let me = http::send(
        &context.router,
        Method::GET,
        "/v1/auth/me",
        &[("authorization", &authorization)],
        None,
    )
    .await;
    assert_eq!(me.status, StatusCode::OK, "{}", me.body);
    assert_eq!(me.body["user"]["id"], admin.user_id);
    assert!(
        me.body["permissions"]
            .as_array()
            .unwrap()
            .iter()
            .any(|value| value == "user:list")
    );

    let refreshed = http::send(
        &context.router,
        Method::POST,
        "/v1/auth/refresh",
        &[],
        Some(serde_json::json!({ "refresh_token": session.refresh_token })),
    )
    .await;
    assert_eq!(refreshed.status, StatusCode::OK, "{}", refreshed.body);
    assert!(refreshed.body["access_token"].is_string());
    assert_eq!(refreshed.body["user"]["id"], admin.user_id);

    let denied = http::send(&context.router, Method::GET, "/v1/auth/me", &[], None).await;
    assert_eq!(denied.status, StatusCode::UNAUTHORIZED);
    assert_eq!(denied.body["code"], "AUTHORIZATION_REQUIRED");

    sqlx::query("UPDATE users SET is_active = FALSE WHERE id = $1")
        .bind(admin.user_id)
        .execute(&context.pool)
        .await
        .unwrap();
    let sign_in = http::send(
        &context.router,
        Method::POST,
        "/v1/auth/sign-in",
        &[],
        Some(serde_json::json!({
            "username": admin.username,
            "password": admin.password
        })),
    )
    .await;
    assert_eq!(sign_in.status, StatusCode::UNAUTHORIZED);
    assert_eq!(sign_in.body["code"], "ACCOUNT_UNAVAILABLE");
}
