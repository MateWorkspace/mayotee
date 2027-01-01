use std::sync::Arc;

use crate::{
    application::shared::{
        logging::{authorization_error, log_repository_error},
        permissions::{ROLE_GRANT, ROLE_LIST},
    },
    domain::{
        contracts::{
            repository::{
                Pagination,
                permission::PermissionRepository,
                role_permission::{GrantArgs, RolePermissionRepository},
            },
            utility::{Logger, permission_guard::PermissionGuard},
        },
        models::{AppContext, UsecaseError, logger::Meta},
        usecases::{
            UsecaseFuture,
            admin::role_permission::{GrantPermission, ManageRolePermission},
        },
    },
};

pub struct RolePermissionManagement {
    role_permissions: Arc<dyn RolePermissionRepository>,
    permissions: Arc<dyn PermissionRepository>,
    permission_guard: Arc<dyn PermissionGuard>,
    logger: Arc<dyn Logger>,
}

impl RolePermissionManagement {
    pub fn new(
        role_permissions: Arc<dyn RolePermissionRepository>,
        permissions: Arc<dyn PermissionRepository>,
        permission_guard: Arc<dyn PermissionGuard>,
        logger: Arc<dyn Logger>,
    ) -> Self {
        Self {
            role_permissions,
            permissions,
            permission_guard,
            logger,
        }
    }
}

impl ManageRolePermission for RolePermissionManagement {
    fn get_role_permissions<'a>(
        &'a self,
        context: &'a AppContext,
        id: i64,
    ) -> UsecaseFuture<'a, Vec<String>> {
        Box::pin(async move {
            const TAG: &str = "application/admin/role_permission/get_role_permissions";
            authorization_error(
                self.permission_guard.as_ref(),
                self.logger.as_ref(),
                context,
                &[ROLE_LIST],
                TAG,
            )?;

            let grants = self
                .role_permissions
                .list_by_role(
                    context,
                    None,
                    id,
                    Pagination {
                        limit: 500,
                        offset: 0,
                    },
                )
                .await
                .map_err(|error| {
                    log_repository_error(self.logger.as_ref(), context, TAG, &error);
                    UsecaseError::Repository(error)
                })?;

            let mut slugs = Vec::with_capacity(grants.len());
            for grant in grants {
                match self
                    .permissions
                    .find_by_id(context, None, grant.permission_id)
                    .await
                {
                    Ok(Some(permission)) => slugs.push(permission.slug),
                    Ok(None) => {
                        self.logger.warn(
                            context,
                            TAG,
                            "a granted permission no longer exists and was skipped",
                            Some(&Meta::from([(
                                "permission_id".into(),
                                grant.permission_id.into(),
                            )])),
                        );
                    }
                    Err(error) => {
                        log_repository_error(self.logger.as_ref(), context, TAG, &error);
                        return Err(UsecaseError::Repository(error));
                    }
                }
            }

            Ok(slugs)
        })
    }

    fn grant_permission<'a>(
        &'a self,
        context: &'a AppContext,
        input: GrantPermission,
    ) -> UsecaseFuture<'a, ()> {
        Box::pin(async move {
            const TAG: &str = "application/admin/role_permission/grant";
            authorization_error(
                self.permission_guard.as_ref(),
                self.logger.as_ref(),
                context,
                &[ROLE_GRANT],
                TAG,
            )?;

            match self
                .role_permissions
                .grant(
                    context,
                    None,
                    GrantArgs {
                        role_id: input.role_id,
                        permission_id: input.permission_id,
                        created_by: context.actor_id(),
                    },
                )
                .await
            {
                Ok(grant) => {
                    let meta = Meta::from([
                        ("role_id".into(), input.role_id.into()),
                        ("permission_id".into(), input.permission_id.into()),
                        ("role_permission_id".into(), grant.id.into()),
                    ]);
                    self.logger
                        .info(context, TAG, "permission granted to role", Some(&meta));
                    Ok(())
                }
                Err(error) => {
                    log_repository_error(self.logger.as_ref(), context, TAG, &error);
                    Err(UsecaseError::Repository(error))
                }
            }
        })
    }

    fn revoke_permission<'a>(
        &'a self,
        context: &'a AppContext,
        input: GrantPermission,
    ) -> UsecaseFuture<'a, ()> {
        Box::pin(async move {
            const TAG: &str = "application/admin/role_permission/revoke";
            authorization_error(
                self.permission_guard.as_ref(),
                self.logger.as_ref(),
                context,
                &[ROLE_GRANT],
                TAG,
            )?;

            match self
                .role_permissions
                .revoke(context, None, input.role_id, input.permission_id)
                .await
            {
                Ok(()) => {
                    let meta = Meta::from([
                        ("role_id".into(), input.role_id.into()),
                        ("permission_id".into(), input.permission_id.into()),
                    ]);
                    self.logger
                        .info(context, TAG, "permission revoked from role", Some(&meta));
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
