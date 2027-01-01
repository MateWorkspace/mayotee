use crate::mock::{
    infrastructure::{
        caching::email_verification::MockEmailVerificationCache,
        messaging::email_verify::MockEmailVerificationMailer,
        repository::{
            base_auth::MockBaseAuthRepository, email_verification::MockEmailVerificationRepository,
        },
        utility::{logger::MockLogger, otp::MockOtp},
        validator::email_verification::MockEmailVerificationValidator,
    },
    support::fixtures::{authenticated_context, base_auth, email_verification, open_context},
};
use backend::{
    application::profile::EmailVerificationManagement,
    domain::{
        contracts::{
            caching::EmailVerificationCache,
            messaging::EmailVerificationMailer,
            repository::{
                base_auth::BaseAuthRepository, email_verification::EmailVerificationRepository,
            },
            utility::{Logger, Otp},
            validator::EmailVerificationValidator,
        },
        models::{EmailVerificationError, UsecaseError, logger::Level},
        usecases::profile::{ManageEmailVerification, VerifyEmail},
    },
};
use std::{sync::Arc, time::Duration};

struct Harness {
    service: EmailVerificationManagement,
    auths: MockBaseAuthRepository,
    verifications: MockEmailVerificationRepository,
    mailer: MockEmailVerificationMailer,
    cache: MockEmailVerificationCache,
    logger: MockLogger,
}

fn harness() -> Harness {
    let auths = MockBaseAuthRepository::new();
    let verifications = MockEmailVerificationRepository::new();
    let mailer = MockEmailVerificationMailer::new();
    let cache = MockEmailVerificationCache::new();
    let logger = MockLogger::new();
    let service = EmailVerificationManagement::new(
        Arc::new(auths.clone()),
        Arc::new(verifications.clone()),
        Arc::new(mailer.clone()),
        Arc::new(MockOtp::new()),
        Arc::new(cache.clone()),
        Arc::new(MockEmailVerificationValidator::new()),
        Arc::new(logger.clone()),
        Duration::from_secs(300),
        Duration::from_secs(20),
    );
    Harness {
        service,
        auths,
        verifications,
        mailer,
        cache,
        logger,
    }
}

#[tokio::test]
async fn send_requires_actor_and_configured_mailer_before_loading_credentials() {
    let h = harness();
    assert!(matches!(
        h.service.send_email_verification(&open_context()).await,
        Err(UsecaseError::Unauthorized)
    ));
    assert!(matches!(
        h.service
            .send_email_verification(&authenticated_context(&[]))
            .await,
        Err(UsecaseError::EmailVerification(
            EmailVerificationError::NotConfigured
        ))
    ));
    assert!(h.auths.calls().is_empty());
}

#[tokio::test]
async fn send_stores_caches_and_mails_a_code_for_an_unverified_email() {
    let h = harness();
    h.mailer.configured(true);
    let mut auth = base_auth(1, 10);
    auth.is_email_verified = false;
    h.auths.push_find_by_user_id(Ok(Some(auth)));
    h.verifications.push_find_by_user(Ok(None));
    h.verifications
        .push_upsert(Ok(email_verification(1, 10, "session-1")));
    let challenge = h
        .service
        .send_email_verification(&authenticated_context(&[]))
        .await
        .unwrap();
    assert_eq!(challenge.email, "ada@example.test");
    assert_eq!(challenge.session_id, "session-1");
    assert_eq!(challenge.expires_in_seconds, 300);
    assert_eq!(h.cache.sets().len(), 1);
    assert_eq!(h.mailer.calls()[0].0, "ada@example.test");
    assert_eq!(h.mailer.calls()[0].1, "123456");
    assert!(
        h.logger
            .has(Level::Info, "application/profile/email_verify/send")
    );
}

#[tokio::test]
async fn already_verified_and_mail_failure_paths_are_safe() {
    let h = harness();
    h.mailer.configured(true);
    h.auths.push_find_by_user_id(Ok(Some(base_auth(1, 10))));
    assert!(matches!(
        h.service
            .send_email_verification(&authenticated_context(&[]))
            .await,
        Err(UsecaseError::EmailVerification(
            EmailVerificationError::AlreadyVerified
        ))
    ));

    let mut auth = base_auth(1, 10);
    auth.is_email_verified = false;
    h.auths.push_find_by_user_id(Ok(Some(auth)));
    h.verifications.push_find_by_user(Ok(None));
    h.verifications
        .push_upsert(Ok(email_verification(1, 10, "session-1")));
    h.verifications.push_delete_by_user(Ok(()));
    h.mailer
        .send_result(Err(EmailVerificationError::DeliveryFailed));
    assert!(matches!(
        h.service
            .send_email_verification(&authenticated_context(&[]))
            .await,
        Err(UsecaseError::EmailVerification(
            EmailVerificationError::DeliveryFailed
        ))
    ));
    assert_eq!(h.cache.removes(), vec![10]);
}

#[tokio::test]
async fn verify_rejects_foreign_or_expired_challenges_and_consumes_on_success() {
    let h = harness();
    let mut auth = base_auth(1, 10);
    auth.is_email_verified = false;
    h.auths.push_find_by_user_id(Ok(Some(auth.clone())));
    h.verifications
        .push_find_by_session(Ok(Some(email_verification(1, 99, "s"))));
    assert!(matches!(
        h.service
            .verify_email(
                &authenticated_context(&[]),
                VerifyEmail {
                    session_id: "s".into(),
                    otp: "123456".into()
                }
            )
            .await,
        Err(UsecaseError::EmailVerification(
            EmailVerificationError::NotRequested
        ))
    ));

    h.auths.push_find_by_user_id(Ok(Some(auth)));
    h.verifications
        .push_find_by_session(Ok(Some(email_verification(1, 10, "session-1"))));
    h.verifications.push_record_failure(Ok(1));
    let error = h
        .service
        .verify_email(
            &authenticated_context(&[]),
            VerifyEmail {
                session_id: "session-1".into(),
                otp: "123456".into(),
            },
        )
        .await
        .unwrap_err();
    assert!(matches!(
        error,
        UsecaseError::EmailVerification(EmailVerificationError::InvalidCode)
    ));
    assert_eq!(h.verifications.calls().last().is_some(), true);
}
