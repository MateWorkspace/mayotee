use crate::mock::{
    infrastructure::{
        caching::api_key::MockApiKeyClaimsCache,
        repository::api_key::MockApiKeyRepository,
        utility::{api_key::MockApiKey, logger::MockLogger},
        validator::api_key::MockApiKeyValidator,
    },
    support::fixtures::{api_key, authenticated_context, open_context},
};
use backend::{
    application::profile::OwnApiKeyManagement,
    domain::{
        contracts::repository::api_key::ApiKeyRepository,
        models::{RepositoryError, UsecaseError},
        usecases::profile::ManageOwnApiKey,
    },
};
use std::sync::Arc;

fn service() -> (
    OwnApiKeyManagement,
    MockApiKeyRepository,
    MockApiKeyClaimsCache,
) {
    let repository = MockApiKeyRepository::new();
    let cache = MockApiKeyClaimsCache::new();
    let service = OwnApiKeyManagement::new(
        Arc::new(repository.clone()),
        Arc::new(cache.clone()),
        Arc::new(MockApiKey::new()),
        Arc::new(MockApiKeyValidator::new()),
        Arc::new(MockLogger::new()),
    );
    (service, repository, cache)
}

#[tokio::test]
async fn every_self_service_operation_rejects_a_context_without_claims() {
    let (service, repository, _) = service();
    let context = open_context();
    assert!(matches!(
        service
            .list_own_api_keys(
                &context,
                backend::domain::usecases::Page {
                    limit: 10,
                    offset: 0
                }
            )
            .await,
        Err(UsecaseError::Unauthorized)
    ));
    assert!(matches!(
        service
            .create_own_api_key(
                &context,
                backend::domain::usecases::profile::CreateOwnApiKey {
                    name: "prod".into(),
                    description: String::new()
                }
            )
            .await,
        Err(UsecaseError::Unauthorized)
    ));
    assert!(repository.calls().is_empty());
}

#[tokio::test]
async fn another_users_key_cannot_be_rotated_disabled_or_deleted() {
    let (service, repository, cache) = service();
    let context = authenticated_context(&[]);
    repository.push_find_by_id(Ok(Some(api_key(1, 99, "other"))));
    assert!(matches!(
        service.rotate_own_api_key(&context, 1).await,
        Err(UsecaseError::Forbidden)
    ));
    repository.push_find_by_id(Ok(Some(api_key(1, 99, "other"))));
    assert!(matches!(
        service.set_own_api_key_active(&context, 1, false).await,
        Err(UsecaseError::Forbidden)
    ));
    repository.push_find_by_id(Ok(Some(api_key(1, 99, "other"))));
    assert!(matches!(
        service.delete_own_api_key(&context, 1).await,
        Err(UsecaseError::Forbidden)
    ));
    assert!(cache.removes().is_empty());
    assert_eq!(repository.calls().len(), 3);
}

#[tokio::test]
async fn deleting_an_owned_key_removes_the_cache_entry_after_repository_delete() {
    let (service, repository, cache) = service();
    repository.push_find_by_id(Ok(Some(api_key(1, 10, "owned"))));
    repository.push_delete(Ok(api_key(1, 10, "owned")));
    service
        .delete_own_api_key(&authenticated_context(&[]), 1)
        .await
        .unwrap();
    assert_eq!(cache.removes(), vec!["owned"]);
    repository.push_find_by_id(Ok(None));
    assert!(matches!(
        service
            .delete_own_api_key(&authenticated_context(&[]), 2)
            .await,
        Err(UsecaseError::Repository(RepositoryError::ApiKeyNotFound))
    ));
}
