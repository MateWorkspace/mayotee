use std::sync::Arc;

use crate::{
    application::shared::{
        logging::{
            authorization_error, log_password_error, log_repository_error, log_usecase_error,
            validate,
        },
        permissions::{
            USER_CREATE, USER_DELETE, USER_GET, USER_LIST, USER_RESET_PASSWORD, USER_UPDATE,
        },
    },
    domain::{
        contracts::{
            caching::ApiKeyClaimsCache,
            repository::{
                Pagination,
                api_key::ApiKeyRepository,
                base_auth::{
                    BaseAuthRepository, CreateArgs as BaseAuthCreateArgs,
                    UpdateArgs as BaseAuthUpdateArgs,
                },
                user::{CreateArgs, ListArgs, UpdateArgs, UserRepository, UserView},
            },
            utility::{
                Logger, Password, permission_guard::PermissionGuard, transactor::Transactor,
            },
            validator::{AuthValidator, UserValidator},
        },
        models::{
            AppContext, PasswordError, RepositoryError, UsecaseError, entity::User, logger::Meta,
        },
        usecases::{
            PageSlice, UsecaseFuture,
            admin::user::{CreateUser, ListUsers, ManageUser, UpdateUser},
        },
    },
    infrastructure::utility::transactor::PgTransactor,
};

pub struct UserManagement {
    users: Arc<dyn UserRepository>,
    base_auths: Arc<dyn BaseAuthRepository>,
    api_keys: Arc<dyn ApiKeyRepository>,
    api_key_cache: Arc<dyn ApiKeyClaimsCache>,
    transactor: Arc<PgTransactor>,
    permission_guard: Arc<dyn PermissionGuard>,
    auth_validator: Arc<dyn AuthValidator>,
    user_validator: Arc<dyn UserValidator>,
    password: Arc<dyn Password>,
    logger: Arc<dyn Logger>,
}

impl UserManagement {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        users: Arc<dyn UserRepository>,
        base_auths: Arc<dyn BaseAuthRepository>,
        api_keys: Arc<dyn ApiKeyRepository>,
        api_key_cache: Arc<dyn ApiKeyClaimsCache>,
        transactor: Arc<PgTransactor>,
        permission_guard: Arc<dyn PermissionGuard>,
        auth_validator: Arc<dyn AuthValidator>,
        user_validator: Arc<dyn UserValidator>,
        password: Arc<dyn Password>,
        logger: Arc<dyn Logger>,
    ) -> Self {
        Self {
            users,
            base_auths,
            api_keys,
            api_key_cache,
            transactor,
            permission_guard,
            auth_validator,
            user_validator,
            password,
            logger,
        }
    }

    async fn invalidate_user_api_keys(&self, context: &AppContext, user_id: i64, tag: &str) {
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
                    "cached api key claims could not be invalidated after a user change",
                    Some(&Meta::from([("error_code".into(), error.code().into())])),
                );
            }
        }
    }
}

impl ManageUser for UserManagement {
    fn create_user<'a>(
        &'a self,
        context: &'a AppContext,
        input: CreateUser,
    ) -> UsecaseFuture<'a, User> {
        Box::pin(async move {
            const TAG: &str = "application/admin/user/create";
            authorization_error(
                self.permission_guard.as_ref(),
                self.logger.as_ref(),
                context,
                &[USER_CREATE],
                TAG,
            )?;

            validate(
                self.logger.as_ref(),
                context,
                TAG,
                self.user_validator.name(context, &input.name),
            )?;
            validate(
                self.logger.as_ref(),
                context,
                TAG,
                self.user_validator.bio(context, &input.bio),
            )?;
            validate(
                self.logger.as_ref(),
                context,
                TAG,
                self.auth_validator.username(context, &input.username),
            )?;
            validate(
                self.logger.as_ref(),
                context,
                TAG,
                self.auth_validator.password(context, &input.password),
            )?;

            let password_hash = match self.password.hash(&input.password) {
                Ok(hash) => hash,
                Err(error) => {
                    log_password_error(self.logger.as_ref(), context, TAG, &error);
                    return Err(UsecaseError::Password(error));
                }
            };

            let create_args = CreateArgs {
                role_id: input.role_id,
                name: input.name,
                bio: input.bio,
                avatar_path: input.avatar_path,
                is_active: input.is_active,
                created_by: context.actor_id(),
            };
            let base_args = BaseAuthCreateArgs {
                user_id: 0,
                username: input.username,
                password_hash,
                email: input.email,
                created_by: context.actor_id(),
            };

            let users = Arc::clone(&self.users);
            let base_auths = Arc::clone(&self.base_auths);
            let scoped = context.clone();
            let result = self
                .transactor
                .with_tx(move |tx| {
                    let users = Arc::clone(&users);
                    let base_auths = Arc::clone(&base_auths);
                    let scoped = scoped.clone();
                    let create_args = create_args.clone();
                    let base_args = base_args.clone();
                    Box::pin(async move {
                        let user = users.create(&scoped, Some(tx), create_args).await?;
                        base_auths
                            .create(
                                &scoped,
                                Some(tx),
                                BaseAuthCreateArgs {
                                    user_id: user.id,
                                    ..base_args
                                },
                            )
                            .await?;
                        Ok::<_, UsecaseError>(user)
                    })
                })
                .await;

            match result {
                Ok(user) => {
                    let meta = Meta::from([("user_id".into(), user.id.into())]);
                    self.logger
                        .info(context, TAG, "user and credentials created", Some(&meta));
                    Ok(user)
                }
                Err(error) => {
                    log_usecase_error(self.logger.as_ref(), context, TAG, &error);
                    Err(error)
                }
            }
        })
    }

    fn update_user<'a>(
        &'a self,
        context: &'a AppContext,
        input: UpdateUser,
    ) -> UsecaseFuture<'a, User> {
        Box::pin(async move {
            const TAG: &str = "application/admin/user/update";
            authorization_error(
                self.permission_guard.as_ref(),
                self.logger.as_ref(),
                context,
                &[USER_UPDATE],
                TAG,
            )?;

            if let Some(name) = &input.name {
                validate(
                    self.logger.as_ref(),
                    context,
                    TAG,
                    self.user_validator.name(context, name),
                )?;
            }
            if let Some(bio) = &input.bio {
                validate(
                    self.logger.as_ref(),
                    context,
                    TAG,
                    self.user_validator.bio(context, bio),
                )?;
            }

            let invalidates_credentials = input.role_id.is_some()
                || input.name.is_some()
                || input.is_active.is_some()
                || input.suspended_until.is_some()
                || input.clear_suspended_until;

            match self
                .users
                .update(
                    context,
                    None,
                    input.id,
                    UpdateArgs {
                        role_id: input.role_id,
                        name: input.name,
                        bio: input.bio,
                        avatar_path: input.avatar_path,
                        clear_avatar_path: input.clear_avatar_path,
                        is_active: input.is_active,
                        suspended_until: input.suspended_until,
                        clear_suspended_until: input.clear_suspended_until,
                        updated_by: context.actor_id(),
                    },
                )
                .await
            {
                Ok(user) => {
                    if invalidates_credentials {
                        self.invalidate_user_api_keys(context, user.id, TAG).await;
                    }
                    let meta = Meta::from([("user_id".into(), user.id.into())]);
                    self.logger.info(context, TAG, "user updated", Some(&meta));
                    Ok(user)
                }
                Err(error) => {
                    log_repository_error(self.logger.as_ref(), context, TAG, &error);
                    Err(UsecaseError::Repository(error))
                }
            }
        })
    }

    fn delete_user<'a>(&'a self, context: &'a AppContext, id: i64) -> UsecaseFuture<'a, ()> {
        Box::pin(async move {
            const TAG: &str = "application/admin/user/delete";
            authorization_error(
                self.permission_guard.as_ref(),
                self.logger.as_ref(),
                context,
                &[USER_DELETE],
                TAG,
            )?;

            let users = Arc::clone(&self.users);
            let base_auths = Arc::clone(&self.base_auths);
            let api_keys = Arc::clone(&self.api_keys);
            let scoped = context.clone();
            let result = self
                .transactor
                .with_tx(move |tx| {
                    let users = Arc::clone(&users);
                    let base_auths = Arc::clone(&base_auths);
                    let api_keys = Arc::clone(&api_keys);
                    let scoped = scoped.clone();
                    Box::pin(async move {
                        if let Some(auth) =
                            base_auths.find_by_user_id(&scoped, Some(tx), id).await?
                        {
                            base_auths.delete(&scoped, Some(tx), auth.id).await?;
                        }
                        let key_hashes = api_keys.delete_by_user_id(&scoped, Some(tx), id).await?;
                        users.delete(&scoped, Some(tx), id).await?;
                        Ok::<_, UsecaseError>(key_hashes)
                    })
                })
                .await;

            match result {
                Ok(key_hashes) => {
                    for key_hash in &key_hashes {
                        self.api_key_cache.remove(context, key_hash).await;
                    }
                    let meta = Meta::from([
                        ("user_id".into(), id.into()),
                        ("api_key_count".into(), (key_hashes.len() as u64).into()),
                    ]);
                    self.logger.info(
                        context,
                        TAG,
                        "user, credentials, and api keys deleted",
                        Some(&meta),
                    );
                    Ok(())
                }
                Err(error) => {
                    log_usecase_error(self.logger.as_ref(), context, TAG, &error);
                    Err(error)
                }
            }
        })
    }

    fn reset_password<'a>(
        &'a self,
        context: &'a AppContext,
        id: i64,
        new_password: String,
    ) -> UsecaseFuture<'a, ()> {
        Box::pin(async move {
            const TAG: &str = "application/admin/user/reset_password";
            authorization_error(
                self.permission_guard.as_ref(),
                self.logger.as_ref(),
                context,
                &[USER_RESET_PASSWORD],
                TAG,
            )?;

            let result = async {
                validate(
                    self.logger.as_ref(),
                    context,
                    TAG,
                    self.auth_validator.password(context, &new_password),
                )?;
                let auth = self
                    .base_auths
                    .find_by_user_id(context, None, id)
                    .await?
                    .ok_or(RepositoryError::BaseAuthNotFound)?;
                let password_hash = match self.password.hash(&new_password) {
                    Ok(hash) => hash,
                    Err(error) => {
                        log_password_error(self.logger.as_ref(), context, TAG, &error);
                        return Err(UsecaseError::Password(error));
                    }
                };

                self.base_auths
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
                            updated_by: context.actor_id(),
                        },
                    )
                    .await?;
                Ok::<_, UsecaseError>(())
            }
            .await;

            match result {
                Ok(()) => {
                    self.logger.warn(
                        context,
                        TAG,
                        "user password reset",
                        Some(&Meta::from([("user_id".into(), id.into())])),
                    );
                    Ok(())
                }
                Err(error) => {
                    if let UsecaseError::Repository(error) = &error {
                        log_repository_error(self.logger.as_ref(), context, TAG, error);
                    } else if let UsecaseError::Password(error) = &error {
                        log_password_error(self.logger.as_ref(), context, TAG, error);
                    } else if !matches!(error, UsecaseError::Validation(_)) {
                        log_usecase_error(self.logger.as_ref(), context, TAG, &error);
                    }
                    Err(error)
                }
            }
        })
    }

    fn list_users<'a>(
        &'a self,
        context: &'a AppContext,
        request: ListUsers,
    ) -> UsecaseFuture<'a, PageSlice<UserView>> {
        Box::pin(async move {
            const TAG: &str = "application/admin/user/list";
            authorization_error(
                self.permission_guard.as_ref(),
                self.logger.as_ref(),
                context,
                &[USER_LIST],
                TAG,
            )?;

            self.users
                .list(
                    context,
                    None,
                    ListArgs {
                        role_id: request.role_id,
                        is_active: request.is_active,
                        search: request.search,
                        pagination: Pagination {
                            limit: request.page.limit,
                            offset: request.page.offset,
                        },
                    },
                )
                .await
                .map_err(|error| {
                    log_repository_error(self.logger.as_ref(), context, TAG, &error);
                    UsecaseError::Repository(error)
                })
        })
    }

    fn get_user<'a>(&'a self, context: &'a AppContext, id: i64) -> UsecaseFuture<'a, UserView> {
        Box::pin(async move {
            const TAG: &str = "application/admin/user/get";
            authorization_error(
                self.permission_guard.as_ref(),
                self.logger.as_ref(),
                context,
                &[USER_GET],
                TAG,
            )?;

            match self.users.find_by_id(context, None, id).await {
                Ok(Some(user)) => Ok(user),
                Ok(None) => {
                    self.logger.error(
                        context,
                        TAG,
                        "user was not found",
                        Some(&Meta::from([("user_id".into(), id.into())])),
                    );
                    Err(UsecaseError::Repository(RepositoryError::UserNotFound))
                }
                Err(error) => {
                    log_repository_error(self.logger.as_ref(), context, TAG, &error);
                    Err(UsecaseError::Repository(error))
                }
            }
        })
    }
}

#[allow(dead_code)]
fn _assert_password_error(_: PasswordError) {}
