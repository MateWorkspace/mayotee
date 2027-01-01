use crate::mock::{
    infrastructure::{
        caching::api_key::MockApiKeyClaimsCache,
        repository::api_key::MockApiKeyRepository,
        utility::{api_key::MockApiKey, logger::MockLogger},
    },
    support::fixtures::{authenticated_context, claims},
};
use backend::{
    application::auth::ApiKeyAuthentication,
    domain::{
        contracts::{
            caching::ApiKeyClaimsCache, repository::api_key::ApiKeyRepository, utility::ApiKey,
        },
        models::UsecaseError,
        usecases::auth::api_key::ApiKeyAuth,
    },
};
use std::sync::Arc;

fn service() -> (
    ApiKeyAuthentication,
    MockApiKeyRepository,
    MockApiKeyClaimsCache,
    MockApiKey,
    MockLogger,
) {
    let repository = MockApiKeyRepository::new();
    let cache = MockApiKeyClaimsCache::new();
    let generator = MockApiKey::new();
    let logger = MockLogger::new();
    let service = ApiKeyAuthentication::new(
        Arc::new(repository.clone()),
        Arc::new(cache.clone()),
        Arc::new(generator.clone()),
        Arc::new(logger.clone()),
    );
    (service, repository, cache, generator, logger)
}

#[tokio::test]
async fn cached_claims_short_circuit_the_repository() {
    let (service, repository, cache, _, _) = service();
    let context = authenticated_context(&[]);
    cache.with_claims(claims(1, 2));
    let result = service.validate_api_key(&context, "may-key").await.unwrap();
    assert_eq!(result.user_id, 1);
    assert!(repository.calls().is_empty());
    assert!(cache.sets().is_empty());
}

#[tokio::test]
async fn malformed_key_and_unknown_key_are_unauthorized_without_caching() {
    let (service, repository, cache, generator, logger) = service();
    let context = authenticated_context(&[]);
    generator.well_formed(false);
    assert!(matches!(
        service.validate_api_key(&context, "bad").await,
        Err(UsecaseError::Unauthorized)
    ));
    assert!(repository.calls().is_empty());
    assert!(logger.has(
        backend::domain::models::logger::Level::Warn,
        "application/auth/api_key/validate"
    ));

    generator.well_formed(true);
    repository.push_find_auth_by_hash(Ok(None));
    assert!(matches!(
        service.validate_api_key(&context, "may-unknown").await,
        Err(UsecaseError::Unauthorized)
    ));
    assert!(cache.sets().is_empty());
    assert_eq!(
        generator.calls(),
        vec!["is_well_formed", "is_well_formed", "hash"]
    );
}

#[tokio::test]
async fn active_key_resolves_claims_and_caches_them_but_disabled_key_does_not() {
    let (service, repository, cache, _, _) = service();
    let context = authenticated_context(&[]);
    let mut auth = backend::domain::contracts::repository::api_key::ApiKeyAuth {
        api_key_id: 1,
        key_is_active: true,
        user_id: 4,
        user_name: "Ada".into(),
        user_is_active: true,
        suspended_until: None,
        role_id: 2,
        role_name: "Admin".into(),
        username: Some("ada".into()),
        email: None,
    };
    repository.push_find_auth_by_hash(Ok(Some(auth.clone())));
    let claims = service
        .validate_api_key(&context, "may-active")
        .await
        .unwrap();
    assert_eq!(claims.user_id, 4);
    assert_eq!(cache.sets().len(), 1);

    auth.key_is_active = false;
    repository.push_find_auth_by_hash(Ok(Some(auth)));
    let cache2 = MockApiKeyClaimsCache::new();
    let service = ApiKeyAuthentication::new(
        Arc::new(repository.clone()),
        Arc::new(cache2.clone()),
        Arc::new(MockApiKey::new()),
        Arc::new(MockLogger::new()),
    );
    assert!(matches!(
        service.validate_api_key(&context, "may-disabled").await,
        Err(UsecaseError::Unauthorized)
    ));
    assert!(cache2.sets().is_empty());
}
