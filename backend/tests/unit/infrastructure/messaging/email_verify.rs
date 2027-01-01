use crate::mock::support::fixtures::authenticated_context;
use backend::domain::{
    contracts::messaging::EmailVerificationMailer, models::EmailVerificationError,
};
use backend::infrastructure::messaging::email_verify::DisabledEmailVerificationMailer;
use std::time::Duration;

#[tokio::test]
async fn disabled_email_mailer_is_unconfigured_and_refuses_send() {
    let mailer = DisabledEmailVerificationMailer;
    assert!(!mailer.is_configured());
    assert_eq!(
        mailer
            .send_code(
                &authenticated_context(&[]),
                "a@example.test",
                "123456",
                Duration::from_secs(60)
            )
            .await,
        Err(EmailVerificationError::NotConfigured)
    );
}
