use std::sync::Arc;

use crate::{
    application::shared::logging::{log_repository_error, log_storage_error, validate},
    domain::{
        contracts::{
            caching::{ApiKeyClaimsCache, EmailVerificationCache, PasswordResetCache},
            repository::{
                api_key::ApiKeyRepository,
                base_auth::{BaseAuthRepository, UpdateArgs as BaseAuthUpdateArgs},
                email_verification::EmailVerificationRepository,
                password_reset::PasswordResetRepository,
                user::{UpdateArgs, UserRepository},
            },
            storage::{ObjectScope, ObjectStorage},
            utility::Logger,
            validator::{AuthValidator, UserValidator},
        },
        models::{AppContext, RepositoryError, UsecaseError, logger::Meta},
        usecases::{
            UsecaseFuture,
            profile::account::{AccountDetail, ManageAccount, UpdateAccount},
        },
    },
};

pub struct AccountManagement {
    users: Arc<dyn UserRepository>,
    base_auths: Arc<dyn BaseAuthRepository>,
    api_keys: Arc<dyn ApiKeyRepository>,
    api_key_cache: Arc<dyn ApiKeyClaimsCache>,
    email_verifications: Arc<dyn EmailVerificationRepository>,
    email_verification_cache: Arc<dyn EmailVerificationCache>,
    password_resets: Arc<dyn PasswordResetRepository>,
    password_reset_cache: Arc<dyn PasswordResetCache>,
    storage: Arc<dyn ObjectStorage>,
    validator: Arc<dyn UserValidator>,
    auth_validator: Arc<dyn AuthValidator>,
    logger: Arc<dyn Logger>,
}

impl AccountManagement {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        users: Arc<dyn UserRepository>,
        base_auths: Arc<dyn BaseAuthRepository>,
        api_keys: Arc<dyn ApiKeyRepository>,
        api_key_cache: Arc<dyn ApiKeyClaimsCache>,
        email_verifications: Arc<dyn EmailVerificationRepository>,
        email_verification_cache: Arc<dyn EmailVerificationCache>,
        password_resets: Arc<dyn PasswordResetRepository>,
        password_reset_cache: Arc<dyn PasswordResetCache>,
        storage: Arc<dyn ObjectStorage>,
        validator: Arc<dyn UserValidator>,
        auth_validator: Arc<dyn AuthValidator>,
        logger: Arc<dyn Logger>,
    ) -> Self {
        Self {
            users,
            base_auths,
            api_keys,
            api_key_cache,
            email_verifications,
            email_verification_cache,
            password_resets,
            password_reset_cache,
            storage,
            validator,
            auth_validator,
            logger,
        }
    }

    async fn invalidate_api_keys(&self, context: &AppContext, user_id: i64, tag: &str) {
        match self.api_keys.hashes_by_user(context, None, user_id).await {
            Ok(hashes) => {
                for hash in hashes {
                    self.api_key_cache.remove(context, &hash).await;
                }
            }
            Err(error) => {
                self.logger.warn(
                    context,
                    tag,
                    "cached api key claims could not be invalidated after an account change",
                    Some(&Meta::from([("error_code".into(), error.code().into())])),
                );
            }
        }
    }

    fn actor(&self, context: &AppContext, tag: &str) -> Result<i64, UsecaseError> {
        match context.actor_id() {
            Some(id) => Ok(id),
            None => {
                self.logger.error(
                    context,
                    tag,
                    "profile operation rejected because the context has no authenticated claims",
                    None,
                );
                Err(UsecaseError::Unauthorized)
            }
        }
    }

    async fn avatar_url(
        &self,
        context: &AppContext,
        avatar_path: Option<&str>,
        tag: &str,
    ) -> Option<String> {
        match avatar_path {
            None => None,
            Some(_) if !self.storage.configured() => None,
            Some(key) => match self
                .storage
                .presigned_url(context, ObjectScope::Avatar, key)
                .await
            {
                Ok(url) => Some(url),
                Err(error) => {
                    log_storage_error(self.logger.as_ref(), context, tag, &error);
                    None
                }
            },
        }
    }
}

impl ManageAccount for AccountManagement {
    fn get_account<'a>(&'a self, context: &'a AppContext) -> UsecaseFuture<'a, AccountDetail> {
        Box::pin(async move {
            const TAG: &str = "application/profile/account/get";
            let user_id = self.actor(context, TAG)?;

            let view = match self.users.find_by_id(context, None, user_id).await {
                Ok(Some(view)) => view,
                Ok(None) => {
                    self.logger.error(
                        context,
                        TAG,
                        "the signed-in user's record was not found",
                        Some(&Meta::from([("user_id".into(), user_id.into())])),
                    );
                    return Err(UsecaseError::Repository(RepositoryError::UserNotFound));
                }
                Err(error) => {
                    log_repository_error(self.logger.as_ref(), context, TAG, &error);
                    return Err(UsecaseError::Repository(error));
                }
            };

            let credentials = match self
                .base_auths
                .find_by_user_id(context, None, user_id)
                .await
            {
                Ok(credentials) => credentials,
                Err(error) => {
                    log_repository_error(self.logger.as_ref(), context, TAG, &error);
                    return Err(UsecaseError::Repository(error));
                }
            };

            let avatar_url = self
                .avatar_url(context, view.user.avatar_path.as_deref(), TAG)
                .await;
            Ok(AccountDetail {
                user: view.user,
                credentials,
                avatar_url,
            })
        })
    }

    fn update_account<'a>(
        &'a self,
        context: &'a AppContext,
        input: UpdateAccount,
    ) -> UsecaseFuture<'a, AccountDetail> {
        Box::pin(async move {
            const TAG: &str = "application/profile/account/update";
            let user_id = self.actor(context, TAG)?;
            let renames = input.name.is_some();

            if let Some(name) = &input.name {
                validate(
                    self.logger.as_ref(),
                    context,
                    TAG,
                    self.validator.name(context, name),
                )?;
            }
            if let Some(bio) = &input.bio {
                validate(
                    self.logger.as_ref(),
                    context,
                    TAG,
                    self.validator.bio(context, bio),
                )?;
            }
            if let Some(username) = &input.username {
                validate(
                    self.logger.as_ref(),
                    context,
                    TAG,
                    self.auth_validator.username(context, username),
                )?;
            }

            let user = match self
                .users
                .update(
                    context,
                    None,
                    user_id,
                    UpdateArgs {
                        role_id: None,
                        name: input.name,
                        bio: input.bio,
                        avatar_path: None,
                        clear_avatar_path: false,
                        is_active: None,
                        suspended_until: None,
                        clear_suspended_until: false,
                        updated_by: Some(user_id),
                    },
                )
                .await
            {
                Ok(user) => user,
                Err(error) => {
                    log_repository_error(self.logger.as_ref(), context, TAG, &error);
                    return Err(UsecaseError::Repository(error));
                }
            };

            if renames {
                self.invalidate_api_keys(context, user_id, TAG).await;
            }

            let touches_credentials =
                input.username.is_some() || input.email.is_some() || input.clear_email;
            if touches_credentials {
                let auth = match self
                    .base_auths
                    .find_by_user_id(context, None, user_id)
                    .await
                {
                    Ok(Some(auth)) => auth,
                    Ok(None) => {
                        self.logger.error(
                            context,
                            TAG,
                            "credentials were not found for the signed-in user",
                            Some(&Meta::from([("user_id".into(), user_id.into())])),
                        );
                        return Err(UsecaseError::Repository(RepositoryError::BaseAuthNotFound));
                    }
                    Err(error) => {
                        log_repository_error(self.logger.as_ref(), context, TAG, &error);
                        return Err(UsecaseError::Repository(error));
                    }
                };

                let email_changed = if input.clear_email {
                    auth.email.is_some()
                } else {
                    match &input.email {
                        None => false,
                        Some(value) if value.is_empty() => auth.email.is_some(),
                        Some(value) => auth.email.as_deref() != Some(value.as_str()),
                    }
                };
                let auth_id = auth.id;

                if let Err(error) = self
                    .base_auths
                    .update(
                        context,
                        None,
                        auth_id,
                        BaseAuthUpdateArgs {
                            username: input.username,
                            password_hash: None,
                            email: input.email.clone().filter(|value| !value.is_empty()),
                            clear_email: input.clear_email || input.email.as_deref() == Some(""),
                            is_email_verified: email_changed.then_some(false),
                            updated_by: Some(user_id),
                        },
                    )
                    .await
                {
                    log_repository_error(self.logger.as_ref(), context, TAG, &error);
                    return Err(UsecaseError::Repository(error));
                }

                if email_changed {
                    match self
                        .email_verifications
                        .find_by_user(context, None, user_id)
                        .await
                    {
                        Ok(Some(_)) => {
                            if let Err(error) = self
                                .email_verifications
                                .delete_by_user(context, None, user_id)
                                .await
                            {
                                log_repository_error(self.logger.as_ref(), context, TAG, &error);
                            }
                            self.email_verification_cache.remove(context, user_id).await;
                        }
                        Ok(None) => {
                            self.email_verification_cache.remove(context, user_id).await;
                        }
                        Err(error) => {
                            log_repository_error(self.logger.as_ref(), context, TAG, &error)
                        }
                    }

                    match self
                        .password_resets
                        .find_by_user(context, None, user_id)
                        .await
                    {
                        Ok(Some(reset)) => {
                            if let Err(error) = self
                                .password_resets
                                .delete_by_user(context, None, user_id)
                                .await
                            {
                                log_repository_error(self.logger.as_ref(), context, TAG, &error);
                            }
                            self.password_reset_cache
                                .remove(context, &reset.session_id)
                                .await;
                        }
                        Ok(None) => {}
                        Err(error) => {
                            log_repository_error(self.logger.as_ref(), context, TAG, &error)
                        }
                    }
                }
            }

            let credentials = self
                .base_auths
                .find_by_user_id(context, None, user_id)
                .await
                .ok()
                .flatten();
            let avatar_url = self
                .avatar_url(context, user.avatar_path.as_deref(), TAG)
                .await;
            self.logger.info(
                context,
                TAG,
                "account updated",
                Some(&Meta::from([("user_id".into(), user.id.into())])),
            );
            Ok(AccountDetail {
                user,
                credentials,
                avatar_url,
            })
        })
    }
}
