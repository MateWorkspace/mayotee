use backend::domain::usecases::{
    auth::password_reset::{PasswordReset, RequestPasswordReset},
    profile::{ManageAccount, ManageEmailVerification, UpdateAccount},
};

use crate::support::{fixtures, runtime};

#[tokio::test]
async fn changing_email_clears_active_challenges_and_marks_it_unverified() {
    let context = runtime::begin().await;
    let member = fixtures::seed_member(&context.pool).await;
    let open_scope = fixtures::test_context();
    let member_scope = fixtures::user_context(&member, "Member", Vec::new());

    context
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
    sqlx::query("UPDATE base_auths SET is_email_verified = FALSE WHERE user_id = $1")
        .bind(member.user_id)
        .execute(&context.pool)
        .await
        .unwrap();
    context
        .application
        .manage_email_verification
        .send_email_verification(&member_scope)
        .await
        .unwrap();

    let detail = context
        .application
        .manage_account
        .update_account(
            &member_scope,
            UpdateAccount {
                name: None,
                bio: None,
                username: None,
                email: Some("new_member@example.test".into()),
                clear_email: false,
            },
        )
        .await
        .unwrap();
    let credentials = detail
        .credentials
        .expect("credentials should remain present");
    assert_eq!(
        credentials.email.as_deref(),
        Some("new_member@example.test")
    );
    assert!(!credentials.is_email_verified);

    let verifications: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM email_verifications WHERE user_id = $1")
            .bind(member.user_id)
            .fetch_one(&context.pool)
            .await
            .unwrap();
    let resets: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM password_resets WHERE user_id = $1")
        .bind(member.user_id)
        .fetch_one(&context.pool)
        .await
        .unwrap();
    assert_eq!(verifications, 0);
    assert_eq!(resets, 0);
}
