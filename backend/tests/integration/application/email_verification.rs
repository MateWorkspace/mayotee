use backend::domain::usecases::profile::{ManageEmailVerification, VerifyEmail};

use crate::support::{fixtures, runtime};

#[tokio::test]
async fn captured_code_verifies_the_live_email_and_consumes_the_challenge() {
    let context = runtime::begin().await;
    let member = fixtures::seed_member(&context.pool).await;
    sqlx::query("UPDATE base_auths SET is_email_verified = FALSE WHERE user_id = $1")
        .bind(member.user_id)
        .execute(&context.pool)
        .await
        .unwrap();
    let scope = fixtures::user_context(&member, "Member", Vec::new());

    let challenge = context
        .application
        .manage_email_verification
        .send_email_verification(&scope)
        .await
        .unwrap();
    assert_eq!(challenge.email, fixtures::MEMBER_EMAIL);
    let captured = context.mail.last_verification_code();
    assert_eq!(captured.to, fixtures::MEMBER_EMAIL);

    context
        .application
        .manage_email_verification
        .verify_email(
            &scope,
            VerifyEmail {
                session_id: challenge.session_id.clone(),
                otp: captured.code.clone(),
            },
        )
        .await
        .unwrap();
    let verified: bool =
        sqlx::query_scalar("SELECT is_email_verified FROM base_auths WHERE user_id = $1")
            .bind(member.user_id)
            .fetch_one(&context.pool)
            .await
            .unwrap();
    assert!(verified);
    let challenges: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM email_verifications WHERE user_id = $1")
            .bind(member.user_id)
            .fetch_one(&context.pool)
            .await
            .unwrap();
    assert_eq!(challenges, 0);

    let reuse = context
        .application
        .manage_email_verification
        .verify_email(
            &scope,
            VerifyEmail {
                session_id: challenge.session_id,
                otp: captured.code,
            },
        )
        .await
        .unwrap_err();
    assert!(matches!(
        reuse,
        backend::domain::models::UsecaseError::EmailVerification(
            backend::domain::models::EmailVerificationError::AlreadyVerified
        )
    ));
}
