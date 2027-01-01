use std::sync::Arc;

use crate::{
    application::shared::logging::{log_password_error, log_repository_error, validate},
    domain::{
        contracts::{
            repository::base_auth::{BaseAuthRepository, UpdateArgs as BaseAuthUpdateArgs},
            utility::{Logger, Password},
            validator::AuthValidator,
        },
        models::{AppContext, RepositoryError, UsecaseError, logger::Meta},
        usecases::{
            UsecaseFuture,
            profile::password::{ChangePassword, ChangePasswordInput},
        },
    },
};

pub struct PasswordChange {
    base_auths: Arc<dyn BaseAuthRepository>,
    auth_validator: Arc<dyn AuthValidator>,
    password: Arc<dyn Password>,
    logger: Arc<dyn Logger>,
}

impl PasswordChange {
    pub fn new(
        base_auths: Arc<dyn BaseAuthRepository>,
        auth_validator: Arc<dyn AuthValidator>,
        password: Arc<dyn Password>,
        logger: Arc<dyn Logger>,
    ) -> Self {
        Self {
            base_auths,
            auth_validator,
            password,
            logger,
        }
    }
}

impl ChangePassword for PasswordChange {
    fn change_password<'a>(
        &'a self,
        context: &'a AppContext,
        input: ChangePasswordInput,
    ) -> UsecaseFuture<'a, ()> {
        Box::pin(async move {
            const TAG: &str = "application/profile/password/change";
            let Some(user_id) = context.actor_id() else {
                self.logger.error(
                    context,
                    TAG,
                    "password change rejected because the context has no authenticated claims",
                    None,
                );
                return Err(UsecaseError::Unauthorized);
            };

            validate(
                self.logger.as_ref(),
                context,
                TAG,
                self.auth_validator.password(context, &input.new_password),
            )?;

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

            if let Err(error) = self
                .password
                .compare(&auth.password_hash, &input.current_password)
            {
                log_password_error(self.logger.as_ref(), context, TAG, &error);
                return Err(UsecaseError::Password(error));
            }

            let password_hash = match self.password.hash(&input.new_password) {
                Ok(hash) => hash,
                Err(error) => {
                    log_password_error(self.logger.as_ref(), context, TAG, &error);
                    return Err(UsecaseError::Password(error));
                }
            };

            match self
                .base_auths
                .update(
                    context,
                    None,
                    auth.id,
                    BaseAuthUpdateArgs {
                        username: None,
                        password_hash: Some(password_hash),
                        email: None,
                        clear_email: false,
                        is_email_verified: None,
                        updated_by: Some(user_id),
                    },
                )
                .await
            {
                Ok(_) => {
                    let meta = Meta::from([("user_id".into(), user_id.into())]);
                    self.logger
                        .info(context, TAG, "password changed", Some(&meta));
                    Ok(())
                }
                Err(error) => {
                    log_repository_error(self.logger.as_ref(), context, TAG, &error);
                    Err(UsecaseError::Repository(error))
                }
            }
        })
    }
}
