use sqlx::PgPool;

use super::LaunchError;

/// Apply schema migrations against the configured PostgreSQL pool.
pub async fn apply(pool: &PgPool) -> Result<(), LaunchError> {
    sqlx::migrate!("./database/migrations")
        .run(pool)
        .await
        .map_err(LaunchError::Migration)?;
    Ok(())
}
