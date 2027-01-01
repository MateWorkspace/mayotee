use axum::http::{Method, StatusCode};
use backend::domain::{
    models::{PasswordError, UsecaseError},
    usecases::{
        auth::Session,
        auth::password_reset::{
            CompletePasswordReset, PasswordReset, RequestPasswordReset, VerifyPasswordReset,
        },
    },
};

use crate::support::{fixtures, http, runtime};

#[tokio::test]
async fn reset_flow_uses_the_captured_code_and_changes_real_sign_in() {
    let context = runtime::begin().await;
    let member = fixtures::seed_member(&context.pool).await;
    let open_scope = fixtures::test_context();

    let challenge = context
        .application
        .password_reset
        .request_reset(
            &open_scope,
            RequestPasswordReset {
                identifier: fixtures::MEMBER_EMAIL.into(),
            },
        )
        .await
        .unwrap();
    let captured = context.mail.last_reset_code();
    assert_eq!(captured.to, fixtures::MEMBER_EMAIL);

    context
        .application
        .password_reset
        .verify_reset(
            &open_scope,
            VerifyPasswordReset {
                session_id: challenge.session_id.clone(),
                otp: captured.code,
            },
        )
        .await
        .unwrap();
    let new_password = "ChangedPass1!";
    context
        .application
        .password_reset
        .complete_reset(
            &open_scope,
            CompletePasswordReset {
                session_id: challenge.session_id.clone(),
                new_password: new_password.into(),
            },
        )
        .await
        .unwrap();

    let old = context
        .application
        .session
        .sign_in(
            &open_scope,
            backend::domain::usecases::auth::SignInInput {
                username: fixtures::MEMBER_USERNAME.into(),
                password: fixtures::MEMBER_PASSWORD.into(),
            },
        )
        .await
        .unwrap_err();
    assert!(matches!(
        old,
        UsecaseError::Password(PasswordError::Mismatch)
    ));
    let tokens = context
        .application
        .session
        .sign_in(
            &open_scope,
            backend::domain::usecases::auth::SignInInput {
                username: fixtures::MEMBER_USERNAME.into(),
                password: new_password.into(),
            },
        )
        .await
        .unwrap();
    assert_eq!(tokens.snapshot.user.id, member.user_id);

    let response = http::send(
        &context.router,
        Method::POST,
        "/v1/auth/sign-in",
        &[],
        Some(serde_json::json!({
            "username": fixtures::MEMBER_USERNAME,
            "password": fixtures::MEMBER_PASSWORD
        })),
    )
    .await;
    assert_eq!(response.status, StatusCode::UNAUTHORIZED);
    let challenges: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM password_resets WHERE user_id = $1")
            .bind(member.user_id)
            .fetch_one(&context.pool)
            .await
            .unwrap();
    assert_eq!(challenges, 0);
}
