use axum::http::{Method, StatusCode};

use crate::support::{fixtures, http, runtime};

#[tokio::test]
async fn issued_key_rotates_disables_and_is_deleted_through_http() {
    let context = runtime::begin().await;
    let admin = fixtures::seed_admin(&context.pool).await;
    let member = fixtures::seed_member(&context.pool).await;
    let session = http::sign_in(&context.router, &admin.username, &admin.password).await;
    let authorization = http::bearer(&session.access_token);

    let created = http::send(
        &context.router,
        Method::POST,
        "/v1/api-keys",
        &[("authorization", &authorization)],
        Some(serde_json::json!({
            "user_id": member.user_id,
            "name": "integration",
            "description": "issued by test"
        })),
    )
    .await;
    assert_eq!(created.status, StatusCode::CREATED, "{}", created.body);
    let key_id = created.body["api_key"]["id"].as_i64().unwrap();
    let raw = created.body["key"].as_str().unwrap().to_owned();

    let me = http::send(
        &context.router,
        Method::GET,
        "/v1/auth/me",
        &[("x-api-key", &raw)],
        None,
    )
    .await;
    assert_eq!(me.status, StatusCode::OK, "{}", me.body);
    assert_eq!(me.body["user"]["id"], member.user_id);

    let rotated = http::send(
        &context.router,
        Method::POST,
        &format!("/v1/api-keys/{key_id}/rotate"),
        &[("authorization", &authorization)],
        None,
    )
    .await;
    assert_eq!(rotated.status, StatusCode::OK, "{}", rotated.body);
    let replacement = rotated.body["key"].as_str().unwrap().to_owned();
    assert_ne!(raw, replacement);

    let old = http::send(
        &context.router,
        Method::GET,
        "/v1/auth/me",
        &[("x-api-key", &raw)],
        None,
    )
    .await;
    assert_eq!(old.status, StatusCode::UNAUTHORIZED);

    let disabled = http::send(
        &context.router,
        Method::PATCH,
        &format!("/v1/api-keys/{key_id}"),
        &[("authorization", &authorization)],
        Some(serde_json::json!({ "is_active": false })),
    )
    .await;
    assert_eq!(disabled.status, StatusCode::OK, "{}", disabled.body);
    assert_eq!(disabled.body["is_active"], false);

    let denied = http::send(
        &context.router,
        Method::GET,
        "/v1/auth/me",
        &[("x-api-key", &replacement)],
        None,
    )
    .await;
    assert_eq!(denied.status, StatusCode::UNAUTHORIZED);

    let deleted = http::send(
        &context.router,
        Method::DELETE,
        &format!("/v1/api-keys/{key_id}"),
        &[("authorization", &authorization)],
        None,
    )
    .await;
    assert_eq!(deleted.status, StatusCode::NO_CONTENT);
}
