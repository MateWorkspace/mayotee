use crate::mock::infrastructure::caching::permission_list::MockPermissionListCache;
use crate::mock::infrastructure::repository::role_permission::MockRolePermissionRepository;
use crate::mock::infrastructure::utility::transactor::MockTransactionContext;
use crate::mock::support::fixtures::{authenticated_context, role_permission};
use backend::domain::{
    contracts::repository::{
        RepositoryFuture,
        role_permission::{GrantArgs, RolePermissionRepository},
    },
    models::{RepositoryError, entity::RolePermission},
};
use backend::infrastructure::repository::CachedRolePermission;
use std::sync::Arc;

#[tokio::test]
async fn reads_through_cache_and_transactions_bypass_it() {
    let repository = MockRolePermissionRepository::new();
    let cache = MockPermissionListCache::new();
    let adapter = CachedRolePermission::new(Arc::new(repository.clone()), Arc::new(cache.clone()));
    let context = authenticated_context(&[]);

    repository.push_find_by_role_slug(Ok(vec!["user:list".into()]));
    assert_eq!(
        adapter
            .find_by_role_slug(&context, None, "admin")
            .await
            .unwrap(),
        vec!["user:list"]
    );
    assert_eq!(
        cache.sets(),
        vec![("admin".into(), vec!["user:list".into()])]
    );

    let cached = MockPermissionListCache::new();
    cached.with_permissions(vec!["role:list".into()]);
    let adapter = CachedRolePermission::new(Arc::new(repository.clone()), Arc::new(cached.clone()));
    assert_eq!(
        adapter
            .find_by_role_slug(&context, None, "admin")
            .await
            .unwrap(),
        vec!["role:list"]
    );
    assert!(cached.sets().is_empty());

    let mut tx = MockTransactionContext;
    repository.push_find_by_role_slug(Ok(vec!["user:get".into()]));
    assert_eq!(
        adapter
            .find_by_role_slug(&context, Some(&mut tx), "admin")
            .await
            .unwrap(),
        vec!["user:get"]
    );
    assert_eq!(cache.sets().len(), 1);
}

#[tokio::test]
async fn grant_and_revoke_invalidate_even_when_the_write_fails() {
    let repository = MockRolePermissionRepository::new();
    let cache = MockPermissionListCache::new();
    let adapter = CachedRolePermission::new(Arc::new(repository.clone()), Arc::new(cache.clone()));
    let context = authenticated_context(&[]);
    repository.push_grant(Ok(role_permission(1, 2, 3)));
    adapter
        .grant(
            &context,
            None,
            GrantArgs {
                role_id: 2,
                permission_id: 3,
                created_by: Some(10),
            },
        )
        .await
        .unwrap();
    repository.push_grant(Err(RepositoryError::Conflict));
    assert!(
        adapter
            .grant(
                &context,
                None,
                GrantArgs {
                    role_id: 2,
                    permission_id: 3,
                    created_by: None
                }
            )
            .await
            .is_err()
    );
    repository.push_revoke(Ok(()));
    adapter.revoke(&context, None, 2, 3).await.unwrap();
    assert_eq!(cache.invalidations(), 3);
}
