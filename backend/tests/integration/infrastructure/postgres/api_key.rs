use backend::{
    domain::{
        contracts::repository::{
            Pagination,
            api_key::{ApiKeyRepository, CreateArgs, ListArgs, RotateArgs},
        },
        models::RepositoryError,
    },
    infrastructure::repository::PostgresApiKey,
};

use crate::support::{fixtures, runtime};

#[tokio::test]
async fn api_keys_round_trip_auth_rotation_and_deletion_by_user() {
    let context = runtime::begin().await;
    let member = fixtures::seed_member(&context.pool).await;
    let repository = PostgresApiKey::new(context.pool.clone(), context.logger.clone());
    let scope = fixtures::test_context();

    let key = repository
        .create(
            &scope,
            None,
            CreateArgs {
                user_id: member.user_id,
                name: "production".into(),
                description: "release".into(),
                redacted: "may-abc…1234".into(),
                hashed_key: "digest-one".into(),
                created_by: Some(member.user_id),
            },
        )
        .await
        .unwrap();

    let duplicate = repository
        .create(
            &scope,
            None,
            CreateArgs {
                user_id: member.user_id,
                name: "production".into(),
                description: String::new(),
                redacted: "may-xyz…9999".into(),
                hashed_key: "digest-two".into(),
                created_by: None,
            },
        )
        .await
        .unwrap_err();
    assert!(matches!(duplicate, RepositoryError::ApiKeyNameConflict));

    let auth = repository
        .find_auth_by_hash(&scope, None, "digest-one")
        .await
        .unwrap()
        .expect("active key should resolve an owner");
    assert_eq!(auth.user_id, member.user_id);
    assert_eq!(auth.role_name, "Member");
    assert!(auth.is_usable(chrono::Utc::now()));

    let rotated = repository
        .rotate(
            &scope,
            None,
            key.id,
            RotateArgs {
                redacted: "may-new…0000".into(),
                hashed_key: "digest-two".into(),
                updated_by: Some(member.user_id),
            },
        )
        .await
        .unwrap();
    assert_eq!(rotated.id, key.id);
    assert!(
        repository
            .find_auth_by_hash(&scope, None, "digest-one")
            .await
            .unwrap()
            .is_none()
    );
    assert!(
        repository
            .find_auth_by_hash(&scope, None, "digest-two")
            .await
            .unwrap()
            .is_some()
    );

    let all = repository
        .list_all(
            &scope,
            None,
            ListArgs {
                name_contains: Some("production".into()),
                pagination: Pagination {
                    limit: 10,
                    offset: 0,
                },
            },
        )
        .await
        .unwrap();
    assert_eq!(all.total, 1);
    assert_eq!(all.items[0].user_name, "Mia Member");

    let hashes = repository
        .delete_by_user_id(&scope, None, member.user_id)
        .await
        .unwrap();
    assert_eq!(hashes, vec!["digest-two"]);
    assert_eq!(
        repository
            .list_by_user(
                &scope,
                None,
                member.user_id,
                Pagination {
                    limit: 10,
                    offset: 0
                },
            )
            .await
            .unwrap()
            .total,
        0
    );
}
