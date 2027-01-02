use std::{path::PathBuf, time::Duration};

use backend::domain::models::AppEnv;

/// Load `.env.integration` without process environment overrides.
pub fn load() -> AppEnv {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(".env.integration");
    let mut env = backend::config::env::load_file(&path)
        .unwrap_or_else(|error| panic!("could not load {}: {error}", path.display()));

    assert!(
        env.postgres_database.ends_with("_test"),
        "integration database must end with _test, got {}",
        env.postgres_database
    );
    assert!(
        !env.postgres_create_database,
        "integration tests must target an existing database"
    );
    assert!(
        env.cache_namespace
            .split(':')
            .next()
            .is_some_and(|namespace| namespace.ends_with("_test")),
        "cache namespace must end its root with _test, got {}",
        env.cache_namespace
    );

    // Keep flow tests deterministic and fast while still using the real adapters.
    env.http_addr = "127.0.0.1:0".parse().unwrap();
    env.grpc_addr = "127.0.0.1:0".parse().unwrap();
    env.shutdown_timeout = Duration::from_secs(5);
    env.auth_bcrypt_cost = 4;

    // Core flows use capture adapters for external delivery/storage. Dedicated
    // adapter tests opt in explicitly rather than touching production services.
    env.s3_uri.clear();
    env.smtp_relays.clear();
    env.smtp_from.clear();

    env
}
