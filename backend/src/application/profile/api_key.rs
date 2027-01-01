use std::sync::Arc;

use crate::{
    application::shared::logging::{log_api_key_error, log_repository_error, validate},
    domain::{
        contracts::{
            caching::ApiKeyClaimsCache,
            repository::api_key::{ApiKeyRepository, CreateArgs, RotateArgs},
            utility::{ApiKey as ApiKeyGenerator, Logger},
            validator::ApiKeyValidator,
        },
        models::{AppContext, RepositoryError, UsecaseError, entity::ApiKey, logger::Meta},
        usecases::{
            Page, PageSlice, UsecaseFuture,
            auth::api_key::IssuedApiKey,
            profile::api_key::{CreateOwnApiKey, ManageOwnApiKey},
        },
    },
};

pub struct OwnApiKeyManagement {
    api_keys: Arc<dyn ApiKeyRepository>,
    cache: Arc<dyn ApiKeyClaimsCache>,
    generator: Arc<dyn ApiKeyGenerator>,
    validator: Arc<dyn ApiKeyValidator>,
    logger: Arc<dyn Logger>,
}

impl OwnApiKeyManagement {
    pub fn new(
        api_keys: Arc<dyn ApiKeyRepository>,
        cache: Arc<dyn ApiKeyClaimsCache>,
        generator: Arc<dyn ApiKeyGenerator>,
        validator: Arc<dyn ApiKeyValidator>,
        logger: Arc<dyn Logger>,
    ) -> Self {
        Self {
            api_keys,
            cache,
            generator,
            validator,
            logger,
        }
    }

    fn owner(&self, context: &AppContext, tag: &str) -> Result<i64, UsecaseError> {
        match context.actor_id() {
            Some(id) => Ok(id),
            None => {
                self.logger.error(
                    context,
                    tag,
                    "api key management rejected because the context has no authenticated claims",
                    None,
                );
                Err(UsecaseError::Unauthorized)
            }
        }
    }

    async fn owned(
        &self,
        context: &AppContext,
        id: i64,
        tag: &str,
    ) -> Result<ApiKey, UsecaseError> {
        match self.api_keys.find_by_id(context, None, id).await {
            Ok(Some(key)) if Some(key.user_id) == context.actor_id() => Ok(key),
            Ok(Some(_)) => {
                self.logger.warn(
                    context,
                    tag,
                    "api key management rejected because the key belongs to another user",
                    Some(&Meta::from([("api_key_id".into(), id.into())])),
                );
                Err(UsecaseError::Forbidden)
            }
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

impl ManageOwnApiKey for OwnApiKeyManagement {
    fn list_own_api_keys<'a>(
        &'a self,
        context: &'a AppContext,
        page: Page,
    ) -> UsecaseFuture<'a, PageSlice<ApiKey>> {
        Box::pin(async move {
            const TAG: &str = "application/profile/api_key/list";
            let user_id = self.owner(context, TAG)?;
            self.api_keys
                .list_by_user(
                    context,
                    None,
                    user_id,
                    crate::domain::contracts::repository::Pagination {
                        limit: page.limit,
                        offset: page.offset,
                    },
                )
                .await
                .map_err(|error| {
                    log_repository_error(self.logger.as_ref(), context, TAG, &error);
                    UsecaseError::Repository(error)
                })
        })
    }

    fn create_own_api_key<'a>(
        &'a self,
        context: &'a AppContext,
        input: CreateOwnApiKey,
    ) -> UsecaseFuture<'a, IssuedApiKey> {
        Box::pin(async move {
            const TAG: &str = "application/profile/api_key/create";
            let user_id = self.owner(context, TAG)?;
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
                        user_id,
                        name: input.name,
                        description: input.description,
                        redacted: generated.redacted,
                        hashed_key: generated.hash,
                        created_by: Some(user_id),
                    },
                )
                .await
            {
                Ok(key) => {
                    let meta = Meta::from([("api_key_id".into(), key.id.into())]);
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

    fn rotate_own_api_key<'a>(
        &'a self,
        context: &'a AppContext,
        id: i64,
    ) -> UsecaseFuture<'a, IssuedApiKey> {
        Box::pin(async move {
            const TAG: &str = "application/profile/api_key/rotate";
            let key = self.owned(context, id, TAG).await?;
            let generated = match self.generator.generate() {
                Ok(generated) => generated,
                Err(error) => {
                    log_api_key_error(self.logger.as_ref(), context, TAG, &error);
                    return Err(UsecaseError::ApiKey(error));
                }
            };

            let old_hash = key.hashed_key;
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
                    self.cache.remove(context, &old_hash).await;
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

    fn set_own_api_key_active<'a>(
        &'a self,
        context: &'a AppContext,
        id: i64,
        is_active: bool,
    ) -> UsecaseFuture<'a, ApiKey> {
        Box::pin(async move {
            const TAG: &str = "application/profile/api_key/set_active";
            let key = self.owned(context, id, TAG).await?;
            let hashed_key = key.hashed_key.clone();

            match self
                .api_keys
                .set_active(context, None, id, is_active, context.actor_id())
                .await
            {
                Ok(updated) => {
                    self.cache.remove(context, &hashed_key).await;
                    let meta = Meta::from([
                        ("api_key_id".into(), updated.id.into()),
                        ("is_active".into(), is_active.into()),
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

    fn delete_own_api_key<'a>(&'a self, context: &'a AppContext, id: i64) -> UsecaseFuture<'a, ()> {
        Box::pin(async move {
            const TAG: &str = "application/profile/api_key/delete";
            self.owned(context, id, TAG).await?;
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
