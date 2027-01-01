use axum::http::{Method, StatusCode};

use crate::support::{fixtures, http, runtime};

#[tokio::test]
async fn role_grants_change_the_next_live_whoami_snapshot() {
    let context = runtime::begin().await;
    let admin = fixtures::seed_admin(&context.pool).await;
    let member = fixtures::seed_member(&context.pool).await;
    let admin_session = http::sign_in(&context.router, &admin.username, &admin.password).await;
    let member_session = http::sign_in(&context.router, &member.username, &member.password).await;
    let admin_auth = http::bearer(&admin_session.access_token);
    let member_auth = http::bearer(&member_session.access_token);

    let created = http::send(
        &context.router,
        Method::POST,
        "/v1/roles",
        &[("authorization", &admin_auth)],
        Some(serde_json::json!({
            "slug": "auditor",
            "name": "Auditor",
            "description": "Read-only role",
            "is_default": false
        })),
    )
    .await;
    assert_eq!(created.status, StatusCode::CREATED, "{}", created.body);
    assert_eq!(created.body["slug"], "auditor");

    let grouped = http::send(
        &context.router,
        Method::GET,
        "/v1/permissions/grouped",
        &[("authorization", &admin_auth)],
        None,
    )
    .await;
    assert_eq!(grouped.status, StatusCode::OK, "{}", grouped.body);

    let permission_id: i64 =
        sqlx::query_scalar("SELECT id FROM permissions WHERE slug = 'user:list'")
            .fetch_one(&context.pool)
            .await
            .unwrap();
    let grant = http::send(
        &context.router,
        Method::POST,
        &format!("/v1/roles/{}/permissions", member.role_id),
        &[("authorization", &admin_auth)],
        Some(serde_json::json!({ "permission_id": permission_id })),
    )
    .await;
    assert_eq!(grant.status, StatusCode::NO_CONTENT, "{}", grant.body);

    let me = http::send(
        &context.router,
        Method::GET,
        "/v1/auth/me",
        &[("authorization", &member_auth)],
        None,
    )
    .await;
    assert_eq!(me.status, StatusCode::OK);
    assert!(
        me.body["permissions"]
            .as_array()
            .unwrap()
            .iter()
            .any(|value| value == "user:list")
    );

    let revoke = http::send(
        &context.router,
        Method::DELETE,
        &format!("/v1/roles/{}/permissions/{permission_id}", member.role_id),
        &[("authorization", &admin_auth)],
        None,
    )
    .await;
    assert_eq!(revoke.status, StatusCode::NO_CONTENT, "{}", revoke.body);

    let after = http::send(
        &context.router,
        Method::GET,
        "/v1/auth/me",
        &[("authorization", &member_auth)],
        None,
    )
    .await;
    assert_eq!(after.status, StatusCode::OK);
    assert!(
        !after.body["permissions"]
            .as_array()
            .unwrap()
            .iter()
            .any(|value| value == "user:list")
    );
}
