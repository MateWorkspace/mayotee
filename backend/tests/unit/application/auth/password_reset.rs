use crate::mock::{
    infrastructure::{
        caching::password_reset::MockPasswordResetCache,
        messaging::password_reset::MockPasswordResetMailer,
        repository::{
            base_auth::MockBaseAuthRepository, password_reset::MockPasswordResetRepository,
        },
        utility::{logger::MockLogger, otp::MockOtp, password::MockPassword},
        validator::{auth::MockAuthValidator, email_verification::MockEmailVerificationValidator},
    },
    support::fixtures::{base_auth, open_context, password_reset},
};
use backend::{
    application::auth::PasswordResetManagement,
    domain::{
        contracts::{
            caching::PasswordResetCache,
            messaging::PasswordResetMailer,
            repository::{base_auth::BaseAuthRepository, password_reset::PasswordResetRepository},
            utility::{Otp, Password},
            validator::{AuthValidator, EmailVerificationValidator},
        },
        models::{PasswordResetError, UsecaseError},
        usecases::auth::{
            PasswordReset,
            password_reset::{RequestPasswordReset, ResendPasswordReset, VerifyPasswordReset},
        },
    },
};
use std::{sync::Arc, time::Duration};

struct Harness {
    service: PasswordResetManagement,
    auths: MockBaseAuthRepository,
    resets: MockPasswordResetRepository,
    cache: MockPasswordResetCache,
    mailer: MockPasswordResetMailer,
}

fn harness() -> Harness {
    let auths = MockBaseAuthRepository::new();
    let resets = MockPasswordResetRepository::new();
    let cache = MockPasswordResetCache::new();
    let mailer = MockPasswordResetMailer::new();
    let otp = MockOtp::new();
    let password = MockPassword::new();
    let service = PasswordResetManagement::new(
        Arc::new(auths.clone()),
        Arc::new(resets.clone()),
        Arc::new(cache.clone()),
        Arc::new(mailer.clone()),
        Arc::new(otp.clone()),
        Arc::new(password),
        Arc::new(MockAuthValidator::new()),
        Arc::new(MockEmailVerificationValidator::new()),
        Arc::new(MockLogger::new()),
        Duration::from_secs(600),
        Duration::from_secs(30),
    );
    Harness {
        service,
        auths,
        resets,
        cache,
        mailer,
    }
}

#[tokio::test]
async fn request_requires_configured_mailer_and_verified_email() {
    let h = harness();
    let context = open_context();
    assert!(matches!(
        h.service
            .request_reset(
                &context,
                RequestPasswordReset {
                    identifier: "ada".into()
                }
            )
            .await,
        Err(UsecaseError::PasswordReset(
            PasswordResetError::NotConfigured
        ))
    ));
    h.mailer.configured(true);
    assert!(matches!(
        h.service
            .request_reset(
                &context,
                RequestPasswordReset {
                    identifier: "  ".into()
                }
            )
            .await,
        Err(UsecaseError::PasswordReset(PasswordResetError::Unavailable))
    ));
    let mut auth = base_auth(1, 10);
    auth.is_email_verified = false;
    h.auths.push_find_for_password_reset(Ok(Some(auth)));
    assert!(matches!(
        h.service
            .request_reset(
                &context,
                RequestPasswordReset {
                    identifier: "ada".into()
                }
            )
            .await,
        Err(UsecaseError::PasswordReset(PasswordResetError::Unavailable))
    ));
    assert!(h.resets.calls().is_empty());
}

#[tokio::test]
async fn successful_request_masks_email_caches_challenge_and_sends_code() {
    let h = harness();
    h.mailer.configured(true);
    h.auths
        .push_find_for_password_reset(Ok(Some(base_auth(1, 10))));
    h.resets.push_find_by_user(Ok(None));
    h.resets.push_upsert(Ok(password_reset(1, 10, "session-1")));
    let challenge = h
        .service
        .request_reset(
            &open_context(),
            RequestPasswordReset {
                identifier: " ada ".into(),
            },
        )
        .await
        .unwrap();
    assert_eq!(challenge.email_hint, "a***@example.test");
    assert_eq!(challenge.session_id, "session-1");
    assert_eq!(challenge.expires_in_seconds, 600);
    assert_eq!(challenge.resend_after_seconds, 30);
    assert_eq!(h.cache.sets().len(), 1);
    assert_eq!(h.mailer.calls()[0].0, "ada@example.test");
    assert_eq!(h.mailer.calls()[0].1, "123456");
}

#[tokio::test]
async fn delivery_failure_discards_the_challenge_and_cache_entry() {
    let h = harness();
    h.mailer.configured(true);
    h.auths
        .push_find_for_password_reset(Ok(Some(base_auth(1, 10))));
    h.resets.push_find_by_user(Ok(None));
    h.resets.push_upsert(Ok(password_reset(1, 10, "session-1")));
    h.resets.push_delete_by_user(Ok(()));
    h.mailer
        .send_result(Err(PasswordResetError::DeliveryFailed));
    let error = h
        .service
        .request_reset(
            &open_context(),
            RequestPasswordReset {
                identifier: "ada".into(),
            },
        )
        .await
        .unwrap_err();
    assert!(matches!(
        error,
        UsecaseError::PasswordReset(PasswordResetError::DeliveryFailed)
    ));
    assert_eq!(h.cache.removes(), vec!["session-1"]);
    assert_eq!(h.resets.calls().len(), 3);
}

#[tokio::test]
async fn verify_rejects_wrong_code_and_consumes_after_five_attempts() {
    let h = harness();
    h.resets
        .push_find_by_session(Ok(Some(password_reset(1, 10, "session-1"))));
    h.resets.push_record_failure(Ok(5));
    h.resets.push_delete_by_session(Ok(()));
    let error = h
        .service
        .verify_reset(
            &open_context(),
            VerifyPasswordReset {
                session_id: "session-1".into(),
                otp: "000000".into(),
            },
        )
        .await
        .unwrap_err();
    assert!(matches!(
        error,
        UsecaseError::PasswordReset(PasswordResetError::AttemptsExceeded)
    ));
    assert_eq!(h.cache.removes(), vec!["session-1"]);
}
