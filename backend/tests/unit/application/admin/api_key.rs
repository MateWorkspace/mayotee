use crate::mock::{
    infrastructure::{
        caching::api_key::MockApiKeyClaimsCache,
        repository::api_key::{Call, MockApiKeyRepository},
        utility::{api_key::MockApiKey, logger::MockLogger, permission_guard::MockPermissionGuard},
        validator::api_key::MockApiKeyValidator,
    },
    support::fixtures::{all_permissions_context, api_key},
};
use backend::{
    application::admin::ApiKeyManagement,
    domain::{
        contracts::{
            caching::ApiKeyClaimsCache, repository::api_key::ApiKeyRepository,
            utility::PermissionGuard, validator::ApiKeyValidator,
        },
        models::{ApiKeyError, RepositoryError, UsecaseError, logger::Level},
        usecases::{
            Page, PageSlice,
            admin::api_key::{CreateApiKey, ListApiKeys, ManageApiKey, SetApiKeyActive},
        },
    },
};
use std::{sync::Arc, time::Duration};

fn service() -> (
    ApiKeyManagement,
    MockApiKeyRepository,
    MockApiKeyClaimsCache,
    MockApiKey,
    MockPermissionGuard,
    MockLogger,
) {
    let repository = MockApiKeyRepository::new();
    let cache = MockApiKeyClaimsCache::new();
    let generator = MockApiKey::new();
    let guard = MockPermissionGuard::allowing();
    let logger = MockLogger::new();
    let service = ApiKeyManagement::new(
        Arc::new(repository.clone()),
        Arc::new(cache.clone()),
        Arc::new(generator.clone()),
        Arc::new(MockApiKeyValidator::new()),
        Arc::new(guard.clone()),
        Arc::new(logger.clone()),
    );
    (service, repository, cache, generator, guard, logger)
}

#[tokio::test]
async fn lists_trim_blank_filters_and_map_pagination() {
    let (service, repository, _, _, guard, _) = service();
    let context = all_permissions_context();
    repository.push_list_all(Ok(PageSlice::new(vec![api_key(1, 2, "h")], 1)));
    let result = service
        .list_api_keys(
            &context,
            ListApiKeys {
                name_contains: Some("  ".into()),
                page: Page {
                    limit: 5,
                    offset: 10,
                },
            },
        )
        .await
        .unwrap();
    assert_eq!(result.total, 1);
    assert_eq!(guard.calls()[0], vec!["apikey:list"]);
    match &repository.calls()[0] {
        Call::ListAll { filter, tx, .. } => {
            assert!(filter.name_contains.is_none());
            assert_eq!(filter.pagination.limit, 5);
            assert_eq!(filter.pagination.offset, 10);
            assert!(!tx);
        }
        other => panic!("unexpected call {other:?}"),
    }
}

#[tokio::test]
async fn create_validates_then_returns_the_raw_key_once_and_maps_args() {
    let (service, repository, _, generator, _, logger) = service();
    let context = all_permissions_context();
    repository.push_create(Ok(api_key(7, 5, "hash-new")));
    let issued = service
        .create_api_key(
            &context,
            CreateApiKey {
                user_id: 5,
                name: "prod".into(),
                description: "release".into(),
            },
        )
        .await
        .unwrap();
    assert_eq!(issued.raw, "may-raw-secret");
    assert_eq!(issued.key.id, 7);
    assert_eq!(generator.calls(), vec!["generate"]);
    match &repository.calls()[0] {
        Call::Create { input, .. } => {
            assert_eq!(input.user_id, 5);
            assert_eq!(input.name, "prod");
            assert_eq!(input.created_by, Some(10));
            assert_eq!(input.hashed_key, "hash-new");
        }
        other => panic!("unexpected call {other:?}"),
    }
    assert!(logger.has(Level::Info, "application/admin/api_key/create"));
}

#[tokio::test]
async fn denied_permission_stops_before_validation_generation_or_repository() {
    let repository = MockApiKeyRepository::new();
    let guard = MockPermissionGuard::denying();
    let logger = MockLogger::new();
    let generator = MockApiKey::new();
    let service = ApiKeyManagement::new(
        Arc::new(repository.clone()),
        Arc::new(MockApiKeyClaimsCache::new()),
        Arc::new(generator.clone()),
        Arc::new(MockApiKeyValidator::new()),
        Arc::new(guard.clone()),
        Arc::new(logger.clone()),
    );
    let error = service
        .create_api_key(
            &all_permissions_context(),
            CreateApiKey {
                user_id: 1,
                name: "x".into(),
                description: String::new(),
            },
        )
        .await
        .unwrap_err();
    assert!(matches!(error, UsecaseError::Forbidden));
    assert!(repository.calls().is_empty());
    assert!(generator.calls().is_empty());
    assert!(logger.has(Level::Error, "application/admin/api_key/create"));
}

#[tokio::test]
async fn rotate_invalidates_only_the_old_hash_after_persistence() {
    let (service, repository, cache, _, _, _) = service();
    let context = all_permissions_context();
    repository.push_find_by_id(Ok(Some(api_key(1, 5, "old-hash"))));
    let mut rotated = api_key(1, 5, "new-hash");
    rotated.redacted = "may-new…cret".into();
    repository.push_rotate(Ok(rotated.clone()));
    let issued = service.rotate_api_key(&context, 1).await.unwrap();
    assert_eq!(issued.key.hashed_key, "new-hash");
    assert_eq!(cache.removes(), vec!["old-hash"]);
    match &repository.calls()[1] {
        Call::Rotate { input, .. } => {
            assert_eq!(input.hashed_key, "hash-new");
            assert_eq!(input.updated_by, Some(10));
        }
        other => panic!("unexpected call {other:?}"),
    }
}

#[tokio::test]
async fn rotate_missing_key_and_generator_failure_do_not_touch_cache() {
    let (service, repository, cache, generator, _, _) = service();
    let context = all_permissions_context();
    repository.push_find_by_id(Ok(None));
    let error = service.rotate_api_key(&context, 99).await.unwrap_err();
    assert!(matches!(
        error,
        UsecaseError::Repository(RepositoryError::ApiKeyNotFound)
    ));
    assert!(cache.removes().is_empty());

    generator.generated(Err(ApiKeyError::GenerationFailed));
    repository.push_find_by_id(Ok(Some(api_key(1, 5, "old"))));
    repository.push_rotate(Ok(api_key(1, 5, "new")));
    let error = service.rotate_api_key(&context, 1).await.unwrap_err();
    assert!(matches!(
        error,
        UsecaseError::ApiKey(ApiKeyError::GenerationFailed)
    ));
    assert!(cache.removes().is_empty());
    assert_eq!(generator.calls().len(), 1);
}

#[tokio::test]
async fn set_active_requires_an_existing_key_and_clears_its_cached_hash() {
    let (service, repository, cache, _, _, _) = service();
    let context = all_permissions_context();
    repository.push_find_by_id(Ok(Some(api_key(1, 5, "old"))));
    repository.push_set_active(Ok(api_key(1, 5, "old")));
    service
        .set_api_key_active(
            &context,
            SetApiKeyActive {
                id: 1,
                is_active: false,
            },
        )
        .await
        .unwrap();
    assert_eq!(cache.removes(), vec!["old"]);
}
