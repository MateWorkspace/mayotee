use std::{sync::Arc, time::Duration};

use chrono::{Duration as ChronoDuration, Utc};

use crate::{
    application::shared::logging::{log_password_reset_error, log_repository_error, validate},
    domain::{
        contracts::{
            caching::{PasswordResetCache, PasswordResetState},
            messaging::PasswordResetMailer,
            repository::{
                base_auth::BaseAuthRepository,
                password_reset::{CreateArgs, PasswordResetRepository},
            },
            utility::{Logger, Otp, Password},
            validator::{AuthValidator, EmailVerificationValidator},
        },
        models::{
            AppContext, PasswordResetError, UsecaseError,
            entity::PasswordReset as PasswordResetRow, logger::Meta,
        },
        usecases::{
            UsecaseFuture,
            auth::password_reset::{
                CompletePasswordReset, PasswordReset, PasswordResetChallenge, RequestPasswordReset,
                ResendPasswordReset, VerifyPasswordReset,
            },
        },
    },
};

const MAX_ATTEMPTS: i32 = 5;

pub struct PasswordResetManagement {
    base_auths: Arc<dyn BaseAuthRepository>,
    resets: Arc<dyn PasswordResetRepository>,
    cache: Arc<dyn PasswordResetCache>,
    mailer: Arc<dyn PasswordResetMailer>,
    otp: Arc<dyn Otp>,
    password: Arc<dyn Password>,
    auth_validator: Arc<dyn AuthValidator>,
    otp_validator: Arc<dyn EmailVerificationValidator>,
    logger: Arc<dyn Logger>,
    expiry: Duration,
    resend_after: Duration,
}

impl PasswordResetManagement {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        base_auths: Arc<dyn BaseAuthRepository>,
        resets: Arc<dyn PasswordResetRepository>,
        cache: Arc<dyn PasswordResetCache>,
        mailer: Arc<dyn PasswordResetMailer>,
        otp: Arc<dyn Otp>,
        password: Arc<dyn Password>,
        auth_validator: Arc<dyn AuthValidator>,
        otp_validator: Arc<dyn EmailVerificationValidator>,
        logger: Arc<dyn Logger>,
        expiry: Duration,
        resend_after: Duration,
    ) -> Self {
        Self {
            base_auths,
            resets,
            cache,
            mailer,
            otp,
            password,
            auth_validator,
            otp_validator,
            logger,
            expiry,
            resend_after,
        }
    }

    fn fail(&self, context: &AppContext, tag: &str, error: PasswordResetError) -> UsecaseError {
        log_password_reset_error(self.logger.as_ref(), context, tag, &error);
        UsecaseError::PasswordReset(error)
    }

    fn expiry_delta(&self) -> ChronoDuration {
        ChronoDuration::seconds(i64::try_from(self.expiry.as_secs()).unwrap_or(i64::MAX))
    }

    fn resend_delta(&self) -> ChronoDuration {
        ChronoDuration::seconds(i64::try_from(self.resend_after.as_secs()).unwrap_or(i64::MAX))
    }

    fn challenge(
        &self,
        email: &str,
        session_id: String,
        expires_at: chrono::DateTime<Utc>,
    ) -> PasswordResetChallenge {
        PasswordResetChallenge {
            email_hint: mask_email(email),
            session_id,
            expires_at,
            expires_in_seconds: self.expiry.as_secs(),
            resend_after_seconds: self.resend_after.as_secs(),
        }
    }

    async fn email_for_user(
        &self,
        context: &AppContext,
        user_id: i64,
        tag: &str,
    ) -> Result<String, UsecaseError> {
        match self
            .base_auths
            .find_by_user_id(context, None, user_id)
            .await
        {
            Ok(Some(auth)) => match auth.email {
                Some(email) if auth.is_email_verified => Ok(email),
                _ => Err(self.fail(context, tag, PasswordResetError::Unavailable)),
            },
            Ok(None) => Err(self.fail(context, tag, PasswordResetError::Unavailable)),
            Err(error) => {
                log_repository_error(self.logger.as_ref(), context, tag, &error);
                Err(UsecaseError::Repository(error))
            }
        }
    }

    async fn send(
        &self,
        context: &AppContext,
        email: &str,
        user_id: i64,
    ) -> Result<PasswordResetChallenge, UsecaseError> {
        const TAG: &str = "application/auth/password_reset/send";
        let generated = match self.otp.generate() {
            Ok(generated) => generated,
            Err(_) => {
                let error = PasswordResetError::GenerationFailed;
                self.logger.error(
                    context,
                    TAG,
                    "password reset code generation failed",
                    Some(&Meta::from([("error_code".into(), error.code().into())])),
                );
                return Err(UsecaseError::PasswordReset(error));
            }
        };
        let now = Utc::now();
        let expires_at = now + self.expiry_delta();

        let stored = match self
            .resets
            .upsert(
                context,
                None,
                CreateArgs {
                    user_id,
                    otp_hash: generated.hash.clone(),
                    session_id: generated.session_id.clone(),
                    expires_at,
                    sent_at: now,
                },
            )
            .await
        {
            Ok(stored) => stored,
            Err(error) => {
                log_repository_error(self.logger.as_ref(), context, TAG, &error);
                return Err(UsecaseError::Repository(error));
            }
        };

        if let Err(error) = self
            .mailer
            .send_code(context, email, &generated.code, self.expiry)
            .await
        {
            if let Err(clear_error) = self.resets.delete_by_user(context, None, user_id).await {
                log_repository_error(self.logger.as_ref(), context, TAG, &clear_error);
            }
            self.cache.remove(context, &generated.session_id).await;
            self.logger.error(
                context,
                TAG,
                "password reset email delivery failed and the challenge was discarded",
                Some(&Meta::from([("error_code".into(), error.code().into())])),
            );
            return Err(UsecaseError::PasswordReset(error));
        }

        self.cache
            .set(
                context,
                &generated.session_id,
                &PasswordResetState {
                    session_id: generated.session_id.clone(),
                    otp_hash: generated.hash,
                    expires_at,
                    sent_at: now,
                    attempts: 0,
                    verified_at: None,
                },
            )
            .await;

        let meta = Meta::from([("user_id".into(), user_id.into())]);
        self.logger
            .info(context, TAG, "password reset code sent", Some(&meta));

        Ok(self.challenge(email, generated.session_id, stored.expires_at))
    }
}

impl PasswordReset for PasswordResetManagement {
    fn request_reset<'a>(
        &'a self,
        context: &'a AppContext,
        input: RequestPasswordReset,
    ) -> UsecaseFuture<'a, PasswordResetChallenge> {
        Box::pin(async move {
            const TAG: &str = "application/auth/password_reset/request";
            let identifier = input.identifier.trim();
            if identifier.is_empty() {
                return Err(self.fail(context, TAG, PasswordResetError::Unavailable));
            }
            if !self.mailer.is_configured() {
                return Err(self.fail(context, TAG, PasswordResetError::NotConfigured));
            }

            let auth = match self
                .base_auths
                .find_for_password_reset(context, None, identifier)
                .await
            {
                Ok(Some(auth)) => auth,
                Ok(None) => {
                    self.logger.warn(
                        context,
                        TAG,
                        "password reset requested for an unknown or unverified login",
                        None,
                    );
                    return Err(self.fail(context, TAG, PasswordResetError::Unavailable));
                }
                Err(error) => {
                    log_repository_error(self.logger.as_ref(), context, TAG, &error);
                    return Err(UsecaseError::Repository(error));
                }
            };

            let email = match auth.email.clone() {
                Some(email) if auth.is_email_verified => email,
                _ => {
                    return Err(self.fail(context, TAG, PasswordResetError::Unavailable));
                }
            };

            let now = Utc::now();
            match self.resets.find_by_user(context, None, auth.user_id).await {
                Ok(Some(existing)) => {
                    let next = existing.sent_at + self.resend_delta();
                    if next > now {
                        return Err(self.fail(
                            context,
                            TAG,
                            PasswordResetError::ResendTooSoon {
                                retry_after_seconds: (next - now).num_seconds().max(1) as u64,
                            },
                        ));
                    }
                }
                Ok(None) => {}
                Err(error) => {
                    log_repository_error(self.logger.as_ref(), context, TAG, &error);
                    return Err(UsecaseError::Repository(error));
                }
            }

            self.send(context, &email, auth.user_id).await
        })
    }

    fn resend_reset<'a>(
        &'a self,
        context: &'a AppContext,
        input: ResendPasswordReset,
    ) -> UsecaseFuture<'a, PasswordResetChallenge> {
        Box::pin(async move {
            const TAG: &str = "application/auth/password_reset/resend";
            if !self.mailer.is_configured() {
                return Err(self.fail(context, TAG, PasswordResetError::NotConfigured));
            }

            let existing = match self
                .resets
                .find_by_session(context, None, &input.session_id)
                .await
            {
                Ok(Some(reset)) => reset,
                Ok(None) => {
                    return Err(self.fail(context, TAG, PasswordResetError::NotRequested));
                }
                Err(error) => {
                    log_repository_error(self.logger.as_ref(), context, TAG, &error);
                    return Err(UsecaseError::Repository(error));
                }
            };

            let now = Utc::now();
            let next = existing.sent_at + self.resend_delta();
            if next > now {
                return Err(self.fail(
                    context,
                    TAG,
                    PasswordResetError::ResendTooSoon {
                        retry_after_seconds: (next - now).num_seconds().max(1) as u64,
                    },
                ));
            }

            let email = self.email_for_user(context, existing.user_id, TAG).await?;
            let challenge = self.send(context, &email, existing.user_id).await?;
            self.cache.remove(context, &existing.session_id).await;
            Ok(challenge)
        })
    }

    fn verify_reset<'a>(
        &'a self,
        context: &'a AppContext,
        input: VerifyPasswordReset,
    ) -> UsecaseFuture<'a, ()> {
        Box::pin(async move {
            const TAG: &str = "application/auth/password_reset/verify";
            validate(
                self.logger.as_ref(),
                context,
                TAG,
                self.otp_validator.otp(context, &input.otp),
            )?;

            let reset = match self
                .resets
                .find_by_session(context, None, &input.session_id)
                .await
            {
                Ok(Some(reset)) => reset,
                Ok(None) => {
                    return Err(self.fail(context, TAG, PasswordResetError::NotRequested));
                }
                Err(error) => {
                    log_repository_error(self.logger.as_ref(), context, TAG, &error);
                    return Err(UsecaseError::Repository(error));
                }
            };

            let now = Utc::now();
            let cached = self.cache.get(context, &input.session_id).await;
            let mut expires_at = reset.expires_at;
            let mut hashed_code = reset.otp_hash.clone();
            if let Some(cached) = cached.filter(|state| state.session_id == reset.session_id) {
                expires_at = cached.expires_at;
                hashed_code = cached.otp_hash;
            }

            if expires_at <= now {
                return Err(self.fail(context, TAG, PasswordResetError::Expired));
            }

            let candidate = match self.otp.hash(&input.otp) {
                Ok(hash) => hash,
                Err(_) => {
                    let error = PasswordResetError::HashFailed;
                    self.logger.error(
                        context,
                        TAG,
                        "password reset code hashing failed",
                        Some(&Meta::from([("error_code".into(), error.code().into())])),
                    );
                    return Err(UsecaseError::PasswordReset(error));
                }
            };

            if candidate != hashed_code {
                let attempts = match self.resets.record_failure(context, None, reset.id).await {
                    Ok(attempts) => attempts,
                    Err(error) => {
                        log_repository_error(self.logger.as_ref(), context, TAG, &error);
                        return Err(UsecaseError::Repository(error));
                    }
                };

                if attempts >= MAX_ATTEMPTS {
                    if let Err(error) = self
                        .resets
                        .delete_by_session(context, None, &input.session_id)
                        .await
                    {
                        log_repository_error(self.logger.as_ref(), context, TAG, &error);
                    }
                    self.cache.remove(context, &input.session_id).await;
                    return Err(self.fail(context, TAG, PasswordResetError::AttemptsExceeded));
                }

                return Err(self.fail(context, TAG, PasswordResetError::InvalidCode));
            }

            let expires_at = now + self.expiry_delta();
            let updated = match self
                .resets
                .mark_verified(context, None, reset.id, expires_at, now)
                .await
            {
                Ok(updated) => updated,
                Err(error) => {
                    log_repository_error(self.logger.as_ref(), context, TAG, &error);
                    return Err(UsecaseError::Repository(error));
                }
            };

            self.cache
                .set(
                    context,
                    &updated.session_id,
                    &PasswordResetState {
                        session_id: updated.session_id.clone(),
                        otp_hash: updated.otp_hash,
                        expires_at: updated.expires_at,
                        sent_at: updated.sent_at,
                        attempts: updated.attempts,
                        verified_at: updated.verified_at,
                    },
                )
                .await;

            let meta = Meta::from([("user_id".into(), updated.user_id.into())]);
            self.logger
                .info(context, TAG, "password reset code verified", Some(&meta));
            Ok(())
        })
    }

    fn complete_reset<'a>(
        &'a self,
        context: &'a AppContext,
        input: CompletePasswordReset,
    ) -> UsecaseFuture<'a, ()> {
        Box::pin(async move {
            const TAG: &str = "application/auth/password_reset/complete";
            let reset: PasswordResetRow = match self
                .resets
                .find_by_session(context, None, &input.session_id)
                .await
            {
                Ok(Some(reset)) => reset,
                Ok(None) => {
                    return Err(self.fail(context, TAG, PasswordResetError::NotRequested));
                }
                Err(error) => {
                    log_repository_error(self.logger.as_ref(), context, TAG, &error);
                    return Err(UsecaseError::Repository(error));
                }
            };

            if reset.verified_at.is_none() {
                return Err(self.fail(context, TAG, PasswordResetError::NotVerified));
            }
            if reset.expires_at <= Utc::now() {
                return Err(self.fail(context, TAG, PasswordResetError::Expired));
            }
            validate(
                self.logger.as_ref(),
                context,
                TAG,
                self.auth_validator.password(context, &input.new_password),
            )?;

            let password_hash = match self.password.hash(&input.new_password) {
                Ok(hash) => hash,
                Err(error) => {
                    self.logger.error(
                        context,
                        TAG,
                        "password reset hashing failed",
                        Some(&Meta::from([("error_code".into(), error.code().into())])),
                    );
                    return Err(UsecaseError::Password(error));
                }
            };

            if let Err(error) = self
                .resets
                .complete(
                    context,
                    None,
                    reset.user_id,
                    &password_hash,
                    &input.session_id,
                )
                .await
            {
                log_repository_error(self.logger.as_ref(), context, TAG, &error);
                return Err(UsecaseError::Repository(error));
            }

            self.cache.remove(context, &input.session_id).await;
            let meta = Meta::from([("user_id".into(), reset.user_id.into())]);
            self.logger.warn(
                context,
                TAG,
                "password reset completed and the challenge consumed",
                Some(&meta),
            );
            Ok(())
        })
    }
}

fn mask_email(email: &str) -> String {
    match email.split_once('@') {
        Some((local, domain)) if !local.is_empty() => {
            let first = local.chars().next().unwrap_or('*');
            format!("{first}***@{domain}")
        }
        _ => "your verified email".to_owned(),
    }
}
