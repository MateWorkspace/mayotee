use backend::domain::{
    models::CacheBackend,
    usecases::{
        admin::api_key::{CreateApiKey, ManageApiKey},
        auth::api_key::ApiKeyAuth,
    },
};

use crate::support::{fixtures, runtime};

#[tokio::test]
async fn cached_claims_use_the_configured_redis_database_and_test_namespace() {
    let context = runtime::begin().await;
    assert_eq!(context.env().cache_backend, CacheBackend::Redis);
    let admin = fixtures::seed_admin(&context.pool).await;
    let scope = fixtures::admin_context(&admin);
    let open_scope = fixtures::test_context();
    let issued = context
        .application
        .manage_api_key
        .create_api_key(
            &scope,
            CreateApiKey {
                user_id: admin.user_id,
                name: "redis-cache".into(),
                description: String::new(),
            },
        )
        .await
        .unwrap();
    context
        .application
        .validate_api_key
        .validate_api_key(&open_scope, &issued.raw)
        .await
        .unwrap();

    let pattern = format!("{}:api_key:hash:*", context.env().cache_namespace);
    let mut redis = context.redis();
    let mut cursor = "0".to_owned();
    let mut keys = Vec::new();
    loop {
        let (next, batch): (String, Vec<String>) = redis::cmd("SCAN")
            .arg(&cursor)
            .arg("MATCH")
            .arg(&pattern)
            .arg("COUNT")
            .arg(100)
            .query_async(&mut redis)
            .await
            .unwrap();
        keys.extend(batch);
        cursor = next;
        if cursor == "0" {
            break;
        }
    }
    assert_eq!(keys.len(), 1);
    assert!(keys[0].starts_with(&context.env().cache_namespace));

    let db_info: String = redis::cmd("CLIENT")
        .arg("INFO")
        .query_async(&mut redis)
        .await
        .unwrap();
    let expected_db = context.env().redis_database;
    assert!(
        db_info.contains(&format!("db={expected_db}")),
        "connection should use configured database {expected_db}"
    );
}
