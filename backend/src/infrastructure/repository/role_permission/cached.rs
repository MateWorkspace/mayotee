use std::sync::Arc;

use crate::domain::{
    contracts::{
        caching::PermissionListCache,
        repository::{
            Pagination, RepositoryFuture,
            role_permission::{GrantArgs, RolePermissionRepository},
        },
        utility::transactor::TransactionContext,
    },
    models::{AppContext, entity::RolePermission},
};

/// Cache-aside decorator for the role-to-permission lookup.
///
/// `find_by_role_slug` reads through the permission-list cache; grants and
/// revocations invalidate the cached lists. Reads inside a transaction bypass the
/// cache so they never observe uncommitted state.
pub struct CachedRolePermission {
    repository: Arc<dyn RolePermissionRepository>,
    permission_list: Arc<dyn PermissionListCache>,
}

impl CachedRolePermission {
    pub fn new(
        repository: Arc<dyn RolePermissionRepository>,
        permission_list: Arc<dyn PermissionListCache>,
    ) -> Self {
        Self {
            repository,
            permission_list,
        }
    }
}

impl RolePermissionRepository for CachedRolePermission {
    fn grant<'a>(
        &'a self,
        context: &'a AppContext,
        tx: Option<&'a mut dyn TransactionContext>,
        input: GrantArgs,
    ) -> RepositoryFuture<'a, RolePermission> {
        Box::pin(async move {
            let result = self.repository.grant(context, tx, input).await;
            self.permission_list.invalidate(context).await;
            result
        })
    }

    fn find<'a>(
        &'a self,
        context: &'a AppContext,
        tx: Option<&'a mut dyn TransactionContext>,
        role_id: i64,
        permission_id: i64,
    ) -> RepositoryFuture<'a, Option<RolePermission>> {
        self.repository.find(context, tx, role_id, permission_id)
    }

    fn find_by_role_slug<'a>(
        &'a self,
        context: &'a AppContext,
        tx: Option<&'a mut dyn TransactionContext>,
        role_slug: &'a str,
    ) -> RepositoryFuture<'a, Vec<String>> {
        if tx.is_some() {
            return self.repository.find_by_role_slug(context, tx, role_slug);
        }

        Box::pin(async move {
            if let Some(permissions) = self.permission_list.get(context, role_slug).await {
                return Ok(permissions);
            }

            let permissions = self
                .repository
                .find_by_role_slug(context, None, role_slug)
                .await?;
            self.permission_list
                .set(context, role_slug, &permissions)
                .await;

            Ok(permissions)
        })
    }

    fn list_by_role<'a>(
        &'a self,
        context: &'a AppContext,
        tx: Option<&'a mut dyn TransactionContext>,
        role_id: i64,
        pagination: Pagination,
    ) -> RepositoryFuture<'a, Vec<RolePermission>> {
        self.repository
            .list_by_role(context, tx, role_id, pagination)
    }

    fn revoke<'a>(
        &'a self,
        context: &'a AppContext,
        tx: Option<&'a mut dyn TransactionContext>,
        role_id: i64,
        permission_id: i64,
    ) -> RepositoryFuture<'a, ()> {
        Box::pin(async move {
            let result = self
                .repository
                .revoke(context, tx, role_id, permission_id)
                .await;
            self.permission_list.invalidate(context).await;
            result
        })
    }
}
