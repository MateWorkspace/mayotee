use std::sync::Arc;

use crate::{
    application::shared::{
        logging::{authorization_error, log_api_key_error, log_repository_error, validate},
        permissions::{APIKEY_CREATE, APIKEY_DELETE, APIKEY_LIST, APIKEY_ROTATE, APIKEY_UPDATE},
    },
    domain::{
        contracts::{
            caching::ApiKeyClaimsCache,
            repository::{
                Pagination,
                api_key::{ApiKeyRepository, CreateArgs, ListArgs, RotateArgs},
            },
            utility::{ApiKey as ApiKeyGenerator, Logger, permission_guard::PermissionGuard},
            validator::ApiKeyValidator,
        },
        models::{AppContext, RepositoryError, UsecaseError, entity::ApiKey, logger::Meta},
        usecases::{
            PageSlice, UsecaseFuture,
            admin::api_key::{
                CreateApiKey, ListApiKeys, ListUserApiKeys, ManageApiKey, SetApiKeyActive,
            },
            auth::api_key::IssuedApiKey,
        },
    },
};

/// Administrator API key management across users.
pub struct ApiKeyManagement {
    api_keys: Arc<dyn ApiKeyRepository>,
    cache: Arc<dyn ApiKeyClaimsCache>,
    generator: Arc<dyn ApiKeyGenerator>,
    validator: Arc<dyn ApiKeyValidator>,
    permission_guard: Arc<dyn PermissionGuard>,
    logger: Arc<dyn Logger>,
}

impl ApiKeyManagement {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        api_keys: Arc<dyn ApiKeyRepository>,
        cache: Arc<dyn ApiKeyClaimsCache>,
        generator: Arc<dyn ApiKeyGenerator>,
        validator: Arc<dyn ApiKeyValidator>,
        permission_guard: Arc<dyn PermissionGuard>,
        logger: Arc<dyn Logger>,
    ) -> Self {
        Self {
            api_keys,
            cache,
            generator,
            validator,
            permission_guard,
            logger,
        }
    }

    async fn find(&self, context: &AppContext, id: i64, tag: &str) -> Result<ApiKey, UsecaseError> {
        match self.api_keys.find_by_id(context, None, id).await {
            Ok(Some(key)) => Ok(key),
            Ok(None) => {
                self.logger.error(
                    context,
                    tag,
                    "api key was not found",
                    Some(&Meta::from([("api_key_id".into(), id.into())])),
                );
                Err(UsecaseError::Repository(RepositoryError::ApiKeyNotFound))
            }
            Err(error) => {
                log_repository_error(self.logger.as_ref(), context, tag, &error);
                Err(UsecaseError::Repository(error))
            }
        }
    }
}

impl ManageApiKey for ApiKeyManagement {
    fn list_api_keys<'a>(
        &'a self,
        context: &'a AppContext,
        input: ListApiKeys,
    ) -> UsecaseFuture<'a, PageSlice<ApiKey>> {
        Box::pin(async move {
            const TAG: &str = "application/admin/api_key/list";
            authorization_error(
                self.permission_guard.as_ref(),
                self.logger.as_ref(),
                context,
                &[APIKEY_LIST],
                TAG,
            )?;

            self.api_keys
                .list_all(
                    context,
                    None,
                    ListArgs {
                        name_contains: input
                            .name_contains
                            .map(|value| value.trim().to_owned())
                            .filter(|value| !value.is_empty()),
                        pagination: Pagination {
                            limit: input.page.limit,
                            offset: input.page.offset,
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

    fn list_user_api_keys<'a>(
        &'a self,
        context: &'a AppContext,
        input: ListUserApiKeys,
    ) -> UsecaseFuture<'a, PageSlice<ApiKey>> {
        Box::pin(async move {
            const TAG: &str = "application/admin/api_key/list_user";
            authorization_error(
                self.permission_guard.as_ref(),
                self.logger.as_ref(),
                context,
                &[APIKEY_LIST],
                TAG,
            )?;

            self.api_keys
                .list_by_user(
                    context,
                    None,
                    input.user_id,
                    Pagination {
                        limit: input.page.limit,
                        offset: input.page.offset,
                    },
                )
                .await
                .map_err(|error| {
                    log_repository_error(self.logger.as_ref(), context, TAG, &error);
                    UsecaseError::Repository(error)
                })
        })
    }

    fn create_api_key<'a>(
        &'a self,
        context: &'a AppContext,
        input: CreateApiKey,
    ) -> UsecaseFuture<'a, IssuedApiKey> {
        Box::pin(async move {
            const TAG: &str = "application/admin/api_key/create";
            authorization_error(
                self.permission_guard.as_ref(),
                self.logger.as_ref(),
                context,
                &[APIKEY_CREATE],
                TAG,
            )?;

            validate(
                self.logger.as_ref(),
                context,
                TAG,
                self.validator.name(context, &input.name),
            )?;
            validate(
                self.logger.as_ref(),
                context,
                TAG,
                self.validator.description(context, &input.description),
            )?;

            let generated = match self.generator.generate() {
                Ok(generated) => generated,
                Err(error) => {
                    log_api_key_error(self.logger.as_ref(), context, TAG, &error);
                    return Err(UsecaseError::ApiKey(error));
                }
            };

            match self
                .api_keys
                .create(
                    context,
                    None,
                    CreateArgs {
                        user_id: input.user_id,
                        name: input.name,
                        description: input.description,
                        redacted: generated.redacted,
                        hashed_key: generated.hash,
                        created_by: context.actor_id(),
                    },
                )
                .await
            {
                Ok(key) => {
                    let meta = Meta::from([
                        ("api_key_id".into(), key.id.into()),
                        ("user_id".into(), key.user_id.into()),
                    ]);
                    self.logger
                        .info(context, TAG, "api key created", Some(&meta));
                    Ok(IssuedApiKey {
                        key,
                        raw: generated.raw,
                    })
                }
                Err(error) => {
                    log_repository_error(self.logger.as_ref(), context, TAG, &error);
                    Err(UsecaseError::Repository(error))
                }
            }
        })
    }

    fn rotate_api_key<'a>(
        &'a self,
        context: &'a AppContext,
        id: i64,
    ) -> UsecaseFuture<'a, IssuedApiKey> {
        Box::pin(async move {
            const TAG: &str = "application/admin/api_key/rotate";
            authorization_error(
                self.permission_guard.as_ref(),
                self.logger.as_ref(),
                context,
                &[APIKEY_ROTATE],
                TAG,
            )?;

            let key = self.find(context, id, TAG).await?;
            let generated = match self.generator.generate() {
                Ok(generated) => generated,
                Err(error) => {
                    log_api_key_error(self.logger.as_ref(), context, TAG, &error);
                    return Err(UsecaseError::ApiKey(error));
                }
            };

            match self
                .api_keys
                .rotate(
                    context,
                    None,
                    id,
                    RotateArgs {
                        redacted: generated.redacted,
                        hashed_key: generated.hash,
                        updated_by: context.actor_id(),
                    },
                )
                .await
            {
                Ok(rotated) => {
                    self.cache.remove(context, &key.hashed_key).await;
                    let meta = Meta::from([("api_key_id".into(), rotated.id.into())]);
                    self.logger.warn(
                        context,
                        TAG,
                        "api key rotated; the previous key no longer authenticates",
                        Some(&meta),
                    );
                    Ok(IssuedApiKey {
                        key: rotated,
                        raw: generated.raw,
                    })
                }
                Err(error) => {
                    log_repository_error(self.logger.as_ref(), context, TAG, &error);
                    Err(UsecaseError::Repository(error))
                }
            }
        })
    }

    fn set_api_key_active<'a>(
        &'a self,
        context: &'a AppContext,
        input: SetApiKeyActive,
    ) -> UsecaseFuture<'a, ApiKey> {
        Box::pin(async move {
            const TAG: &str = "application/admin/api_key/set_active";
            authorization_error(
                self.permission_guard.as_ref(),
                self.logger.as_ref(),
                context,
                &[APIKEY_UPDATE],
                TAG,
            )?;

            let key = self.find(context, input.id, TAG).await?;
            match self
                .api_keys
                .set_active(context, None, input.id, input.is_active, context.actor_id())
                .await
            {
                Ok(updated) => {
                    self.cache.remove(context, &key.hashed_key).await;
                    let meta = Meta::from([
                        ("api_key_id".into(), updated.id.into()),
                        ("is_active".into(), input.is_active.into()),
                    ]);
                    self.logger
                        .warn(context, TAG, "api key activation changed", Some(&meta));
                    Ok(updated)
                }
                Err(error) => {
                    log_repository_error(self.logger.as_ref(), context, TAG, &error);
                    Err(UsecaseError::Repository(error))
                }
            }
        })
    }

    fn delete_api_key<'a>(&'a self, context: &'a AppContext, id: i64) -> UsecaseFuture<'a, ()> {
        Box::pin(async move {
            const TAG: &str = "application/admin/api_key/delete";
            authorization_error(
                self.permission_guard.as_ref(),
                self.logger.as_ref(),
                context,
                &[APIKEY_DELETE],
                TAG,
            )?;

            match self.api_keys.delete(context, None, id).await {
                Ok(deleted) => {
                    self.cache.remove(context, &deleted.hashed_key).await;
                    let meta = Meta::from([("api_key_id".into(), id.into())]);
                    self.logger
                        .warn(context, TAG, "api key deleted", Some(&meta));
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
