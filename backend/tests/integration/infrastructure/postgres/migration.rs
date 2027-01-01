use backend::composition::lifecycle::apply_migrations;

use crate::support::runtime;

#[tokio::test]
async fn migrations_create_the_full_schema_and_are_idempotent() {
    let context = runtime::begin().await;
    apply_migrations(&context.pool)
        .await
        .expect("reapplying migrations should be safe");
    let tables: Vec<String> = sqlx::query_scalar(
        "SELECT table_name::text FROM information_schema.tables \
         WHERE table_schema = 'public' AND table_type = 'BASE TABLE'",
    )
    .fetch_all(&context.pool)
    .await
    .unwrap();
    for expected in [
        "roles",
        "permissions",
        "users",
        "base_auths",
        "role_permission",
        "api_keys",
        "email_verifications",
        "password_resets",
        "_sqlx_migrations",
    ] {
        assert!(
            tables.iter().any(|table| table == expected),
            "missing table {expected}"
        );
    }
}
