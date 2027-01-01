use axum::http::{Method, StatusCode};

use crate::support::{fixtures, http, runtime};

#[tokio::test]
async fn admin_can_create_read_update_reset_and_delete_a_user() {
    let context = runtime::begin().await;
    let admin = fixtures::seed_admin(&context.pool).await;
    let session = http::sign_in(&context.router, &admin.username, &admin.password).await;
    let authorization = http::bearer(&session.access_token);

    let created = http::send(
        &context.router,
        Method::POST,
        "/v1/users",
        &[("authorization", &authorization)],
        Some(serde_json::json!({
            "role_id": admin.role_id,
            "name": "Created User",
            "bio": "integration",
            "is_active": true,
            "username": "created_user",
            "password": "CreatedPass1!",
            "email": "created@example.test"
        })),
    )
    .await;
    assert_eq!(created.status, StatusCode::CREATED, "{}", created.body);
    let user_id = created.body["id"].as_i64().unwrap();

    let fetched = http::send(
        &context.router,
        Method::GET,
        &format!("/v1/users/{user_id}"),
        &[("authorization", &authorization)],
        None,
    )
    .await;
    assert_eq!(fetched.status, StatusCode::OK, "{}", fetched.body);
    assert_eq!(fetched.body["username"], "created_user");

    let updated = http::send(
        &context.router,
        Method::PATCH,
        &format!("/v1/users/{user_id}"),
        &[("authorization", &authorization)],
        Some(serde_json::json!({ "name": "Updated User" })),
    )
    .await;
    assert_eq!(updated.status, StatusCode::OK, "{}", updated.body);
    assert_eq!(updated.body["name"], "Updated User");

    let reset = http::send(
        &context.router,
        Method::PUT,
        &format!("/v1/users/{user_id}/password"),
        &[("authorization", &authorization)],
        Some(serde_json::json!({ "new_password": "ResetPass1!" })),
    )
    .await;
    assert_eq!(reset.status, StatusCode::NO_CONTENT, "{}", reset.body);

    let list = http::send(
        &context.router,
        Method::GET,
        "/v1/users?search=Updated",
        &[("authorization", &authorization)],
        None,
    )
    .await;
    assert_eq!(list.status, StatusCode::OK);
    assert_eq!(list.body["page"]["total"], 1);

    let deleted = http::send(
        &context.router,
        Method::DELETE,
        &format!("/v1/users/{user_id}"),
        &[("authorization", &authorization)],
        None,
    )
    .await;
    assert_eq!(deleted.status, StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn member_without_permission_is_forbidden_from_admin_user_routes() {
    let context = runtime::begin().await;
    fixtures::seed_admin(&context.pool).await;
    let member = fixtures::seed_member(&context.pool).await;
    let session = http::sign_in(&context.router, &member.username, &member.password).await;
    let authorization = http::bearer(&session.access_token);
    let response = http::send(
        &context.router,
        Method::GET,
        "/v1/users",
        &[("authorization", &authorization)],
        None,
    )
    .await;
    assert_eq!(response.status, StatusCode::FORBIDDEN);
    assert_eq!(response.body["code"], "PERMISSION_DENIED");
}
