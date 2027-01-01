use std::sync::Arc;

use crate::{
    application::shared::logging::{log_repository_error, log_storage_error},
    domain::{
        contracts::{
            repository::user::{UpdateArgs, UserRepository},
            storage::{ObjectScope, ObjectStorage},
            utility::Logger,
        },
        models::{
            AppContext, RepositoryError, StorageError, UsecaseError, entity::User, logger::Meta,
            storage::avatar_key,
        },
        usecases::{
            UsecaseFuture,
            profile::avatar::{AvatarResult, ManageAvatar, UploadAvatar},
        },
    },
};

const MAX_AVATAR_BYTES: usize = 5 * 1024 * 1024;
const MAX_AVATAR_EDGE: u32 = 4096;

pub struct AvatarManagement {
    users: Arc<dyn UserRepository>,
    storage: Arc<dyn ObjectStorage>,
    logger: Arc<dyn Logger>,
}

impl AvatarManagement {
    pub fn new(
        users: Arc<dyn UserRepository>,
        storage: Arc<dyn ObjectStorage>,
        logger: Arc<dyn Logger>,
    ) -> Self {
        Self {
            users,
            storage,
            logger,
        }
    }

    fn actor(&self, context: &AppContext, tag: &str) -> Result<i64, UsecaseError> {
        match context.actor_id() {
            Some(id) => Ok(id),
            None => {
                self.logger.error(
                    context,
                    tag,
                    "avatar operation rejected because the context has no authenticated claims",
                    None,
                );
                Err(UsecaseError::Unauthorized)
            }
        }
    }

    async fn find_own_user(
        &self,
        context: &AppContext,
        user_id: i64,
        tag: &str,
    ) -> Result<User, UsecaseError> {
        match self.users.find_by_id(context, None, user_id).await {
            Ok(Some(view)) => Ok(view.user),
            Ok(None) => {
                self.logger.error(
                    context,
                    tag,
                    "the signed-in user's record was not found",
                    Some(&Meta::from([("user_id".into(), user_id.into())])),
                );
                Err(UsecaseError::Repository(RepositoryError::UserNotFound))
            }
            Err(error) => {
                log_repository_error(self.logger.as_ref(), context, tag, &error);
                Err(UsecaseError::Repository(error))
            }
        }
    }

    async fn set_avatar_path(
        &self,
        context: &AppContext,
        user_id: i64,
        avatar_path: Option<String>,
        tag: &str,
    ) -> Result<(), UsecaseError> {
        match self
            .users
            .update(
                context,
                None,
                user_id,
                UpdateArgs {
                    role_id: None,
                    name: None,
                    bio: None,
                    avatar_path: avatar_path.clone(),
                    clear_avatar_path: avatar_path.is_none(),
                    is_active: None,
                    suspended_until: None,
                    clear_suspended_until: false,
                    updated_by: Some(user_id),
                },
            )
            .await
        {
            Ok(_) => Ok(()),
            Err(error) => {
                log_repository_error(self.logger.as_ref(), context, tag, &error);
                Err(UsecaseError::Repository(error))
            }
        }
    }

    fn validated_extension(
        &self,
        context: &AppContext,
        tag: &str,
        input: &UploadAvatar,
    ) -> Result<&'static str, UsecaseError> {
        let fail = |logger: &dyn Logger| {
            let error = StorageError::WriteFailed;
            log_storage_error(logger, context, tag, &error);
            UsecaseError::Storage(error)
        };
        if input.content.is_empty() || input.content.len() > MAX_AVATAR_BYTES {
            return Err(fail(self.logger.as_ref()));
        }

        let format = image::guess_format(&input.content).map_err(|_| fail(self.logger.as_ref()))?;
        let extension = match format {
            image::ImageFormat::Jpeg => "jpg",
            image::ImageFormat::Png => "png",
            _ => return Err(fail(self.logger.as_ref())),
        };
        let dimensions =
            image::ImageReader::with_format(std::io::Cursor::new(&input.content), format)
                .into_dimensions()
                .map_err(|_| fail(self.logger.as_ref()))?;
        if dimensions.0 == 0
            || dimensions.1 == 0
            || dimensions.0 > MAX_AVATAR_EDGE
            || dimensions.1 > MAX_AVATAR_EDGE
        {
            return Err(fail(self.logger.as_ref()));
        }
        Ok(extension)
    }
}

impl ManageAvatar for AvatarManagement {
    fn upload_avatar<'a>(
        &'a self,
        context: &'a AppContext,
        input: UploadAvatar,
    ) -> UsecaseFuture<'a, AvatarResult> {
        Box::pin(async move {
            const TAG: &str = "application/profile/avatar/upload";
            let user_id = self.actor(context, TAG)?;
            if !self.storage.configured() {
                let error = StorageError::NotConfigured;
                log_storage_error(self.logger.as_ref(), context, TAG, &error);
                return Err(UsecaseError::Storage(error));
            }
            let extension = self.validated_extension(context, TAG, &input)?;
            let content_type = match extension {
                "png" => "image/png",
                _ => "image/jpeg",
            };
            let object_key = avatar_key(extension);

            if let Err(error) = self
                .storage
                .store(
                    context,
                    ObjectScope::Avatar,
                    &object_key,
                    input.content,
                    content_type,
                )
                .await
            {
                log_storage_error(self.logger.as_ref(), context, TAG, &error);
                return Err(UsecaseError::Storage(error));
            }

            let previous = self.find_own_user(context, user_id, TAG).await?.avatar_path;
            self.set_avatar_path(context, user_id, Some(object_key.clone()), TAG)
                .await?;

            if let Some(previous) = previous.filter(|previous| previous != &object_key)
                && let Err(error) = self
                    .storage
                    .remove(context, ObjectScope::Avatar, &previous)
                    .await
            {
                log_storage_error(self.logger.as_ref(), context, TAG, &error);
            }

            let url = match self
                .storage
                .presigned_url(context, ObjectScope::Avatar, &object_key)
                .await
            {
                Ok(url) => url,
                Err(error) => {
                    log_storage_error(self.logger.as_ref(), context, TAG, &error);
                    return Err(UsecaseError::Storage(error));
                }
            };
            self.logger.info(
                context,
                TAG,
                "avatar stored",
                Some(&Meta::from([("user_id".into(), user_id.into())])),
            );
            Ok(AvatarResult { url })
        })
    }

    fn remove_avatar<'a>(&'a self, context: &'a AppContext) -> UsecaseFuture<'a, ()> {
        Box::pin(async move {
            const TAG: &str = "application/profile/avatar/remove";
            let user_id = self.actor(context, TAG)?;
            if !self.storage.configured() {
                let error = StorageError::NotConfigured;
                log_storage_error(self.logger.as_ref(), context, TAG, &error);
                return Err(UsecaseError::Storage(error));
            }
            let previous = self.find_own_user(context, user_id, TAG).await?.avatar_path;
            self.set_avatar_path(context, user_id, None, TAG).await?;
            if let Some(previous) = previous
                && let Err(error) = self
                    .storage
                    .remove(context, ObjectScope::Avatar, &previous)
                    .await
            {
                log_storage_error(self.logger.as_ref(), context, TAG, &error);
            }
            self.logger.info(
                context,
                TAG,
                "avatar removed",
                Some(&Meta::from([("user_id".into(), user_id.into())])),
            );
            Ok(())
        })
    }

    fn read_avatar_url<'a>(&'a self, context: &'a AppContext) -> UsecaseFuture<'a, Option<String>> {
        Box::pin(async move {
            const TAG: &str = "application/profile/avatar/read";
            let user_id = self.actor(context, TAG)?;
            if !self.storage.configured() {
                return Ok(None);
            }
            let avatar_path = self.find_own_user(context, user_id, TAG).await?.avatar_path;
            match avatar_path {
                None => Ok(None),
                Some(object_key) => match self
                    .storage
                    .presigned_url(context, ObjectScope::Avatar, &object_key)
                    .await
                {
                    Ok(url) => Ok(Some(url)),
                    Err(error) => {
                        log_storage_error(self.logger.as_ref(), context, TAG, &error);
                        Ok(None)
                    }
                },
            }
        })
    }
}
