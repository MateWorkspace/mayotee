use std::sync::{Arc, Mutex};

use backend::{
    application::admin::ApiKeyManagement,
    domain::{
        contracts::{
            caching::{ApiKeyClaimsCache, CacheFuture},
            repository::{
                Pagination, RepositoryFuture,
                api_key::{ApiKeyAuth, ApiKeyRepository, CreateArgs, ListArgs, RotateArgs},
            },
            utility::{Logger, transactor::TransactionContext},
            validator::ApiKeyValidator,
        },
        models::{
            AccessClaims, ApiKeyError, AppContext, Permission, RepositoryError, UsecaseError,
            ValidatorError, entity::ApiKey, logger::Meta,
        },
        usecases::{
            Page,
            admin::api_key::{
                CreateApiKey, ListApiKeys, ListUserApiKeys, ManageApiKey, SetApiKeyActive,
            },
        },
    },
    infrastructure::utility::permission_guard::ContextPermission,
};
use chrono::Utc;

struct NoopLogger;

impl Logger for NoopLogger {
    fn log(
        &self,
        _: &AppContext,
        _: backend::domain::models::logger::Level,
        _: &str,
        _: &str,
        _: Option<&Meta>,
    ) {
    }
}

struct FixedGenerator;

impl backend::domain::contracts::utility::ApiKey for FixedGenerator {
    fn generate(
        &self,
    ) -> Result<backend::domain::contracts::utility::GeneratedApiKey, ApiKeyError> {
        Ok(backend::domain::contracts::utility::GeneratedApiKey {
            raw: "may-new-secret".into(),
            hash: "hash-new".into(),
            redacted: "may-new…cret".into(),
        })
    }

    fn hash(&self, _: &str) -> Result<String, ApiKeyError> {
        Ok("hash-new".into())
    }

    fn is_well_formed(&self, _: &str) -> bool {
        true
    }
}

struct AlwaysValid;

impl ApiKeyValidator for AlwaysValid {
    fn name(&self, _: &AppContext, _: &str) -> Result<(), ValidatorError> {
        Ok(())
    }

    fn description(&self, _: &AppContext, _: &str) -> Result<(), ValidatorError> {
        Ok(())
    }
}

#[derive(Default)]
struct FakeState {
    keys: Vec<ApiKey>,
    removed_hashes: Vec<String>,
}

struct FakeApiKeys {
    state: Arc<Mutex<FakeState>>,
}

impl FakeApiKeys {
    fn new(state: Arc<Mutex<FakeState>>) -> Self {
        Self { state }
    }

    fn key(id: i64, user_id: i64, hashed_key: &str, is_active: bool) -> ApiKey {
        ApiKey {
            id,
            user_id,
            user_name: "Ada".into(),
            name: "production".into(),
            description: "desc".into(),
            redacted: "may-abc…1234".into(),
            hashed_key: hashed_key.into(),
            is_active,
            created_at: Utc::now(),
            updated_at: None,
            created_by: Some(1),
            updated_by: None,
        }
    }
}

impl ApiKeyRepository for FakeApiKeys {
    fn create<'a>(
        &'a self,
        _: &'a AppContext,
        _: Option<&'a mut dyn TransactionContext>,
        input: CreateArgs,
    ) -> RepositoryFuture<'a, ApiKey> {
        Box::pin(async move {
            let mut state = self.state.lock().unwrap();
            let key = ApiKey {
                id: 10,
                user_id: input.user_id,
                user_name: "Ada".into(),
                name: input.name,
                description: input.description,
                redacted: input.redacted,
                hashed_key: input.hashed_key,
                is_active: true,
                created_at: Utc::now(),
                updated_at: None,
                created_by: input.created_by,
                updated_by: None,
            };
            state.keys.push(key.clone());
            Ok(key)
        })
    }

    fn find_by_id<'a>(
        &'a self,
        _: &'a AppContext,
        _: Option<&'a mut dyn TransactionContext>,
        id: i64,
    ) -> RepositoryFuture<'a, Option<ApiKey>> {
        Box::pin(async move {
            Ok(self
                .state
                .lock()
                .unwrap()
                .keys
                .iter()
                .find(|key| key.id == id)
                .cloned())
        })
    }

    fn list_by_user<'a>(
        &'a self,
        _: &'a AppContext,
        _: Option<&'a mut dyn TransactionContext>,
        user_id: i64,
        _: Pagination,
    ) -> RepositoryFuture<'a, backend::domain::usecases::PageSlice<ApiKey>> {
        Box::pin(async move {
            let keys = self
                .state
                .lock()
                .unwrap()
                .keys
                .iter()
                .filter(|key| key.user_id == user_id)
                .cloned()
                .collect();
            Ok(backend::domain::usecases::PageSlice::of(keys))
        })
    }

    fn list_all<'a>(
        &'a self,
        _: &'a AppContext,
        _: Option<&'a mut dyn TransactionContext>,
        _: ListArgs,
    ) -> RepositoryFuture<'a, backend::domain::usecases::PageSlice<ApiKey>> {
        Box::pin(async move {
            let keys = self.state.lock().unwrap().keys.clone();
            Ok(backend::domain::usecases::PageSlice::of(keys))
        })
    }

    fn hashes_by_user<'a>(
        &'a self,
        _: &'a AppContext,
        _: Option<&'a mut dyn TransactionContext>,
        _: i64,
    ) -> RepositoryFuture<'a, Vec<String>> {
        Box::pin(async { Ok(Vec::new()) })
    }

    fn rotate<'a>(
        &'a self,
        _: &'a AppContext,
        _: Option<&'a mut dyn TransactionContext>,
        id: i64,
        input: RotateArgs,
    ) -> RepositoryFuture<'a, ApiKey> {
        Box::pin(async move {
            let mut state = self.state.lock().unwrap();
            let key = state.keys.iter_mut().find(|key| key.id == id).unwrap();
            key.redacted = input.redacted;
            key.hashed_key = input.hashed_key;
            key.updated_by = input.updated_by;
            Ok(key.clone())
        })
    }

    fn set_active<'a>(
        &'a self,
        _: &'a AppContext,
        _: Option<&'a mut dyn TransactionContext>,
        id: i64,
        is_active: bool,
        updated_by: Option<i64>,
    ) -> RepositoryFuture<'a, ApiKey> {
        Box::pin(async move {
            let mut state = self.state.lock().unwrap();
            let key = state.keys.iter_mut().find(|key| key.id == id).unwrap();
            key.is_active = is_active;
            key.updated_by = updated_by;
            Ok(key.clone())
        })
    }

    fn delete<'a>(
        &'a self,
        _: &'a AppContext,
        _: Option<&'a mut dyn TransactionContext>,
        id: i64,
    ) -> RepositoryFuture<'a, ApiKey> {
        Box::pin(async move {
            let mut state = self.state.lock().unwrap();
            let Some(index) = state.keys.iter().position(|key| key.id == id) else {
                return Err(RepositoryError::ApiKeyNotFound);
            };
            Ok(state.keys.remove(index))
        })
    }

    fn delete_by_user_id<'a>(
        &'a self,
        _: &'a AppContext,
        _: Option<&'a mut dyn TransactionContext>,
        _: i64,
    ) -> RepositoryFuture<'a, Vec<String>> {
        Box::pin(async { Ok(Vec::new()) })
    }

    fn find_auth_by_hash<'a>(
        &'a self,
        _: &'a AppContext,
        _: Option<&'a mut dyn TransactionContext>,
        _: &'a str,
    ) -> RepositoryFuture<'a, Option<ApiKeyAuth>> {
        Box::pin(async { Ok(None) })
    }
}

struct FakeCache {
    state: Arc<Mutex<FakeState>>,
}

impl ApiKeyClaimsCache for FakeCache {
    fn get<'a>(&'a self, _: &'a AppContext, _: &'a str) -> CacheFuture<'a, Option<AccessClaims>> {
        Box::pin(async { None })
    }

    fn set<'a>(
        &'a self,
        _: &'a AppContext,
        _: &'a str,
        _: &'a AccessClaims,
    ) -> CacheFuture<'a, ()> {
        Box::pin(async {})
    }

    fn remove<'a>(&'a self, _: &'a AppContext, key_hash: &'a str) -> CacheFuture<'a, ()> {
        Box::pin(async move {
            self.state
                .lock()
                .unwrap()
                .removed_hashes
                .push(key_hash.to_owned());
        })
    }
}

fn permission(slug: &str) -> Permission {
    Permission {
        id: 1,
        slug: slug.into(),
        name: slug.into(),
        description: String::new(),
        created_at: Utc::now(),
    }
}

fn context(permissions: &[&str]) -> AppContext {
    AppContext {
        actor: Some("Admin".into()),
        request_id: None,
        trace_id: uuid::Uuid::new_v4(),
        access: Some(AccessClaims {
            user_id: 1,
            role_id: 2,
            name: "Admin".into(),
            role_name: "Administrator".into(),
            username: Some("admin".into()),
            email: None,
        }),
        permissions: permissions.iter().map(|slug| permission(slug)).collect(),
    }
}

fn management(state: Arc<Mutex<FakeState>>) -> ApiKeyManagement {
    ApiKeyManagement::new(
        Arc::new(FakeApiKeys::new(Arc::clone(&state))),
        Arc::new(FakeCache { state }),
        Arc::new(FixedGenerator),
        Arc::new(AlwaysValid),
        Arc::new(ContextPermission::new()),
        Arc::new(NoopLogger),
    )
}

#[tokio::test]
async fn every_operation_requires_its_permission() {
    let state = Arc::new(Mutex::new(FakeState::default()));
    let usecase = management(Arc::clone(&state));
    let empty = context(&[]);

    assert!(matches!(
        usecase
            .list_api_keys(
                &empty,
                ListApiKeys {
                    name_contains: None,
                    page: Page {
                        limit: 10,
                        offset: 0
                    }
                }
            )
            .await,
        Err(UsecaseError::Forbidden)
    ));
    assert!(matches!(
        usecase
            .list_user_api_keys(
                &empty,
                ListUserApiKeys {
                    user_id: 1,
                    page: Page {
                        limit: 10,
                        offset: 0
                    }
                }
            )
            .await,
        Err(UsecaseError::Forbidden)
    ));
    assert!(matches!(
        usecase
            .create_api_key(
                &empty,
                CreateApiKey {
                    user_id: 1,
                    name: "prod".into(),
                    description: String::new()
                }
            )
            .await,
        Err(UsecaseError::Forbidden)
    ));
    assert!(matches!(
        usecase.rotate_api_key(&empty, 1).await,
        Err(UsecaseError::Forbidden)
    ));
    assert!(matches!(
        usecase
            .set_api_key_active(
                &empty,
                SetApiKeyActive {
                    id: 1,
                    is_active: false
                }
            )
            .await,
        Err(UsecaseError::Forbidden)
    ));
    assert!(matches!(
        usecase.delete_api_key(&empty, 1).await,
        Err(UsecaseError::Forbidden)
    ));
}

#[tokio::test]
async fn create_list_and_mutations_work_with_cache_invalidation() {
    let state = Arc::new(Mutex::new(FakeState {
        keys: vec![FakeApiKeys::key(5, 1, "hash-old", true)],
        removed_hashes: Vec::new(),
    }));
    let usecase = management(Arc::clone(&state));

    let created = usecase
        .create_api_key(
            &context(&["apikey:create"]),
            CreateApiKey {
                user_id: 1,
                name: "production".into(),
                description: "desc".into(),
            },
        )
        .await
        .expect("created key");
    assert_eq!(created.raw, "may-new-secret");
    assert_eq!(created.key.hashed_key, "hash-new");
    assert_eq!(created.key.user_id, 1);

    let all = usecase
        .list_api_keys(
            &context(&["apikey:list"]),
            ListApiKeys {
                name_contains: Some(" prod ".into()),
                page: Page {
                    limit: 10,
                    offset: 0,
                },
            },
        )
        .await
        .expect("listed keys");
    assert!(all.items.iter().any(|key| key.id == 5));
    assert!(all.items.iter().any(|key| key.id == 10));

    let user_keys = usecase
        .list_user_api_keys(
            &context(&["apikey:list"]),
            ListUserApiKeys {
                user_id: 1,
                page: Page {
                    limit: 10,
                    offset: 0,
                },
            },
        )
        .await
        .expect("listed user keys");
    assert_eq!(user_keys.items.len(), 2);

    let rotated = usecase
        .rotate_api_key(&context(&["apikey:rotate"]), 5)
        .await
        .expect("rotated");
    assert_eq!(rotated.raw, "may-new-secret");
    assert_eq!(rotated.key.hashed_key, "hash-new");

    // Restore the old digest to exercise set_active/delete invalidation paths.
    state.lock().unwrap().keys[0].hashed_key = "hash-old".into();
    let active = usecase
        .set_api_key_active(
            &context(&["apikey:update"]),
            SetApiKeyActive {
                id: 5,
                is_active: false,
            },
        )
        .await
        .expect("set active");
    assert!(!active.is_active);

    usecase
        .delete_api_key(&context(&["apikey:delete"]), 5)
        .await
        .expect("deleted");

    let removed = &state.lock().unwrap().removed_hashes;
    assert_eq!(removed.iter().filter(|hash| *hash == "hash-old").count(), 3);
}

#[tokio::test]
async fn missing_key_is_reported_as_not_found() {
    let state = Arc::new(Mutex::new(FakeState::default()));
    let usecase = management(state);

    assert!(matches!(
        usecase
            .rotate_api_key(&context(&["apikey:rotate"]), 99)
            .await,
        Err(UsecaseError::Repository(RepositoryError::ApiKeyNotFound))
    ));
    assert!(matches!(
        usecase
            .delete_api_key(&context(&["apikey:delete"]), 99)
            .await,
        Err(UsecaseError::Repository(RepositoryError::ApiKeyNotFound))
    ));
}
