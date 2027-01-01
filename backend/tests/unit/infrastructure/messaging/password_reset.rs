use crate::mock::infrastructure::utility::logger::MockLogger;
use crate::mock::support::fixtures::{authenticated_context, env_fixture};
use backend::domain::{contracts::messaging::PasswordResetMailer, models::PasswordResetError};
use backend::infrastructure::messaging::{build, password_reset::DisabledPasswordResetMailer};
use std::{sync::Arc, time::Duration};

#[tokio::test]
async fn disabled_reset_mailer_is_unconfigured_and_refuses_send() {
    let mailer = DisabledPasswordResetMailer;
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
        Err(PasswordResetError::NotConfigured)
    );
}

#[test]
fn absent_smtp_builds_disabled_mailers() {
    let env = env_fixture();
    let mailers = build(&env, Arc::new(MockLogger::new())).unwrap();
    assert!(!mailers.email_verification.is_configured());
    assert!(!mailers.password_reset.is_configured());
}
