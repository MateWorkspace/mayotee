use std::{collections::HashMap, sync::Arc};

use crate::{
    application::shared::{
        logging::{authorization_error, log_repository_error},
        permissions::{PERMISSION_GROUPS, PERMISSION_LIST},
    },
    domain::{
        contracts::{
            repository::{
                Pagination,
                permission::{ListArgs, PermissionRepository},
            },
            utility::{Logger, permission_guard::PermissionGuard},
        },
        models::{
            AppContext, UsecaseError, entity::Permission,
            permissions::group::PERMISSION_GROUPS as DOMAIN_PERMISSION_GROUPS,
        },
        usecases::{
            PageSlice, UsecaseFuture,
            admin::permission::{
                GroupedPermission, ListPermissions, ManagePermission, PermissionGroup,
            },
        },
    },
};

pub struct PermissionManagement {
    permissions: Arc<dyn PermissionRepository>,
    permission_guard: Arc<dyn PermissionGuard>,
    logger: Arc<dyn Logger>,
}

impl PermissionManagement {
    pub fn new(
        permissions: Arc<dyn PermissionRepository>,
        permission_guard: Arc<dyn PermissionGuard>,
        logger: Arc<dyn Logger>,
    ) -> Self {
        Self {
            permissions,
            permission_guard,
            logger,
        }
    }
}

impl ManagePermission for PermissionManagement {
    fn list_permissions<'a>(
        &'a self,
        context: &'a AppContext,
        request: ListPermissions,
    ) -> UsecaseFuture<'a, PageSlice<Permission>> {
        Box::pin(async move {
            const TAG: &str = "application/admin/permission/list";
            authorization_error(
                self.permission_guard.as_ref(),
                self.logger.as_ref(),
                context,
                &[PERMISSION_LIST],
                TAG,
            )?;

            self.permissions
                .list(
                    context,
                    None,
                    ListArgs {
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

    fn list_grouped_permissions<'a>(
        &'a self,
        context: &'a AppContext,
    ) -> UsecaseFuture<'a, Vec<PermissionGroup>> {
        Box::pin(async move {
            const TAG: &str = "application/admin/permission/list_grouped";
            authorization_error(
                self.permission_guard.as_ref(),
                self.logger.as_ref(),
                context,
                &[PERMISSION_LIST],
                TAG,
            )?;

            let slugs = PERMISSION_GROUPS
                .iter()
                .flat_map(|(_, _, group)| group.iter().map(|&slug| slug.to_owned()))
                .collect();
            let permissions = self
                .permissions
                .list_by_slugs(context, None, slugs)
                .await
                .map_err(|error| {
                    log_repository_error(self.logger.as_ref(), context, TAG, &error);
                    UsecaseError::Repository(error)
                })?;

            Ok(registered_permission_groups(permissions))
        })
    }
}

fn registered_permission_groups(permissions: Vec<Permission>) -> Vec<PermissionGroup> {
    let mut permissions: HashMap<_, _> = permissions
        .into_iter()
        .map(|permission| (permission.slug.clone(), permission))
        .collect();

    DOMAIN_PERMISSION_GROUPS
        .iter()
        .filter_map(|&(resource, label, slugs)| {
            let permissions: Vec<_> = slugs
                .iter()
                .filter_map(|&slug| {
                    let permission = permissions.remove(slug)?;
                    let action = slug.strip_prefix(resource)?.strip_prefix(':')?;
                    Some(GroupedPermission {
                        permission,
                        action: action.to_owned(),
                    })
                })
                .collect();

            if permissions.is_empty() {
                return None;
            }

            Some(PermissionGroup {
                resource: resource.to_owned(),
                label: label.to_owned(),
                permissions,
            })
        })
        .collect()
}
