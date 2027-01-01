use axum::http::{Method, StatusCode};
use backend::domain::usecases::profile::avatar::{ManageAvatar, UploadAvatar};

use crate::support::{fixtures, http, runtime};

#[tokio::test]
async fn profile_updates_password_email_verification_and_avatar_through_real_wiring() {
    let context = runtime::begin().await;
    let member = fixtures::seed_member(&context.pool).await;
    let session = http::sign_in(&context.router, &member.username, &member.password).await;
    let authorization = http::bearer(&session.access_token);

    let account = http::send(
        &context.router,
        Method::GET,
        "/v1/profile",
        &[("authorization", &authorization)],
        None,
    )
    .await;
    assert_eq!(account.status, StatusCode::OK, "{}", account.body);
    assert_eq!(account.body["credentials"]["username"], member.username);

    let updated = http::send(
        &context.router,
        Method::PATCH,
        "/v1/profile",
        &[("authorization", &authorization)],
        Some(serde_json::json!({ "name": "Updated Member", "bio": "new bio" })),
    )
    .await;
    assert_eq!(updated.status, StatusCode::OK, "{}", updated.body);
    assert_eq!(updated.body["name"], "Updated Member");

    let new_password = "MemberNewPass1!";
    let changed = http::send(
        &context.router,
        Method::PUT,
        "/v1/profile/password",
        &[("authorization", &authorization)],
        Some(serde_json::json!({
            "current_password": member.password,
            "new_password": new_password
        })),
    )
    .await;
    assert_eq!(changed.status, StatusCode::NO_CONTENT, "{}", changed.body);
    let old_login = http::send(
        &context.router,
        Method::POST,
        "/v1/auth/sign-in",
        &[],
        Some(serde_json::json!({
            "username": member.username,
            "password": member.password
        })),
    )
    .await;
    assert_eq!(old_login.status, StatusCode::UNAUTHORIZED);
    let session = http::sign_in(&context.router, &member.username, new_password).await;
    let authorization = http::bearer(&session.access_token);

    sqlx::query("UPDATE base_auths SET is_email_verified = FALSE WHERE user_id = $1")
        .bind(member.user_id)
        .execute(&context.pool)
        .await
        .unwrap();
    let sent = http::send(
        &context.router,
        Method::POST,
        "/v1/profile/email/verification",
        &[("authorization", &authorization)],
        None,
    )
    .await;
    assert_eq!(sent.status, StatusCode::OK, "{}", sent.body);
    let challenge_session = sent.body["session_id"].as_str().unwrap().to_owned();
    let code = context.mail.last_verification_code().code;
    let verified = http::send(
        &context.router,
        Method::POST,
        "/v1/profile/email/verification/verify",
        &[("authorization", &authorization)],
        Some(serde_json::json!({ "session_id": challenge_session, "otp": code })),
    )
    .await;
    assert_eq!(verified.status, StatusCode::NO_CONTENT, "{}", verified.body);

    let member_scope = fixtures::user_context(&member, "Member", Vec::new());
    let image = image::DynamicImage::new_rgb8(2, 2);
    let mut cursor = std::io::Cursor::new(Vec::new());
    image
        .write_to(&mut cursor, image::ImageFormat::Png)
        .unwrap();
    let avatar = context
        .application
        .manage_avatar
        .upload_avatar(
            &member_scope,
            UploadAvatar {
                content: cursor.into_inner(),
                content_type: "image/png".into(),
            },
        )
        .await
        .unwrap();
    assert!(avatar.url.starts_with("https://capture.test/"));
    let objects = context.avatar.objects();
    assert_eq!(objects.len(), 1);
    assert!(objects.keys().next().unwrap().ends_with(".png"));

    let own_key = http::send(
        &context.router,
        Method::POST,
        "/v1/profile/api-keys",
        &[("authorization", &authorization)],
        Some(serde_json::json!({ "name": "profile-key", "description": "own" })),
    )
    .await;
    assert_eq!(own_key.status, StatusCode::CREATED, "{}", own_key.body);
    let list = http::send(
        &context.router,
        Method::GET,
        "/v1/profile/api-keys",
        &[("authorization", &authorization)],
        None,
    )
    .await;
    assert_eq!(list.status, StatusCode::OK, "{}", list.body);
    assert_eq!(list.body["page"]["total"], 1);
}
