use std::sync::Arc;

use crate::{
    application::shared::{
        logging::{authorization_error, log_repository_error, validate},
        permissions::{ROLE_CREATE, ROLE_DELETE, ROLE_LIST, ROLE_UPDATE},
    },
    domain::{
        contracts::{
            repository::{
                Pagination,
                role::{CreateArgs, ListArgs, RoleRepository, UpdateArgs},
            },
            utility::{Logger, permission_guard::PermissionGuard},
            validator::RoleValidator,
        },
        models::{AppContext, UsecaseError, entity::Role, logger::Meta},
        usecases::{
            PageSlice, UsecaseFuture,
            admin::role::{CreateRole, ListRoles, ManageRole, UpdateRole},
        },
    },
};

pub struct RoleManagement {
    roles: Arc<dyn RoleRepository>,
    permission_guard: Arc<dyn PermissionGuard>,
    validator: Arc<dyn RoleValidator>,
    logger: Arc<dyn Logger>,
}

impl RoleManagement {
    pub fn new(
        roles: Arc<dyn RoleRepository>,
        permission_guard: Arc<dyn PermissionGuard>,
        validator: Arc<dyn RoleValidator>,
        logger: Arc<dyn Logger>,
    ) -> Self {
        Self {
            roles,
            permission_guard,
            validator,
            logger,
        }
    }
}

impl ManageRole for RoleManagement {
    fn create_role<'a>(
        &'a self,
        context: &'a AppContext,
        input: CreateRole,
    ) -> UsecaseFuture<'a, Role> {
        Box::pin(async move {
            const TAG: &str = "application/admin/role/create";
            authorization_error(
                self.permission_guard.as_ref(),
                self.logger.as_ref(),
                context,
                &[ROLE_CREATE],
                TAG,
            )?;

            validate(
                self.logger.as_ref(),
                context,
                TAG,
                self.validator.slug(context, &input.slug),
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

            match self
                .roles
                .create(
                    context,
                    None,
                    CreateArgs {
                        slug: input.slug,
                        name: input.name,
                        description: input.description,
                        is_default: input.is_default,
                        created_by: context.actor_id(),
                    },
                )
                .await
            {
                Ok(role) => {
                    let meta = Meta::from([("role_id".into(), role.id.into())]);
                    self.logger.info(context, TAG, "role created", Some(&meta));
                    Ok(role)
                }
                Err(error) => {
                    log_repository_error(self.logger.as_ref(), context, TAG, &error);
                    Err(UsecaseError::Repository(error))
                }
            }
        })
    }

    fn update_role<'a>(
        &'a self,
        context: &'a AppContext,
        input: UpdateRole,
    ) -> UsecaseFuture<'a, Role> {
        Box::pin(async move {
            const TAG: &str = "application/admin/role/update";
            authorization_error(
                self.permission_guard.as_ref(),
                self.logger.as_ref(),
                context,
                &[ROLE_UPDATE],
                TAG,
            )?;

            if let Some(name) = &input.name {
                validate(
                    self.logger.as_ref(),
                    context,
                    TAG,
                    self.validator.name(context, name),
                )?;
            }
            if let Some(description) = &input.description {
                validate(
                    self.logger.as_ref(),
                    context,
                    TAG,
                    self.validator.description(context, description),
                )?;
            }

            match self
                .roles
                .update(
                    context,
                    None,
                    input.id,
                    UpdateArgs {
                        name: input.name,
                        description: input.description,
                        is_default: input.is_default,
                        updated_by: context.actor_id(),
                    },
                )
                .await
            {
                Ok(role) => {
                    let meta = Meta::from([("role_id".into(), role.id.into())]);
                    self.logger.info(context, TAG, "role updated", Some(&meta));
                    Ok(role)
                }
                Err(error) => {
                    log_repository_error(self.logger.as_ref(), context, TAG, &error);
                    Err(UsecaseError::Repository(error))
                }
            }
        })
    }

    fn delete_role<'a>(&'a self, context: &'a AppContext, id: i64) -> UsecaseFuture<'a, ()> {
        Box::pin(async move {
            const TAG: &str = "application/admin/role/delete";
            authorization_error(
                self.permission_guard.as_ref(),
                self.logger.as_ref(),
                context,
                &[ROLE_DELETE],
                TAG,
            )?;

            match self.roles.delete(context, None, id).await {
                Ok(()) => {
                    let meta = Meta::from([("role_id".into(), id.into())]);
                    self.logger.info(context, TAG, "role deleted", Some(&meta));
                    Ok(())
                }
                Err(error) => {
                    log_repository_error(self.logger.as_ref(), context, TAG, &error);
                    Err(UsecaseError::Repository(error))
                }
            }
        })
    }

    fn list_roles<'a>(
        &'a self,
        context: &'a AppContext,
        request: ListRoles,
    ) -> UsecaseFuture<'a, PageSlice<Role>> {
        Box::pin(async move {
            const TAG: &str = "application/admin/role/list";
            authorization_error(
                self.permission_guard.as_ref(),
                self.logger.as_ref(),
                context,
                &[ROLE_LIST],
                TAG,
            )?;

            self.roles
                .list(
                    context,
                    None,
                    ListArgs {
                        is_default: request.is_default,
                        name_contains: request.name_contains,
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
}
