use std::{error::Error, fmt, str::FromStr, sync::Arc, time::Duration};

use sqlx::{
    ConnectOptions, Connection, PgConnection, PgPool,
    postgres::{PgConnectOptions, PgPoolOptions, PgSslMode},
};

use crate::{
    composition::startup_context,
    domain::{
        contracts::utility::Logger,
        models::{AppEnv, logger::Meta},
    },
};

/// PostgreSQL that always exist, tried in order to run `CREATE DATABASE`.
const MAINTENANCE_DATABASES: [&str; 2] = ["postgres", "template1"];

/// A connected PostgreSQL driver.
pub struct PostgresDriver {
    pool: PgPool,
}

impl PostgresDriver {
    /// Open the configured database, creating it when opted in and absent.
    pub async fn connect(env: &AppEnv, logger: Arc<dyn Logger>) -> Result<Self, PostgresError> {
        let ssl_mode = PgSslMode::from_str(&env.postgres_ssl_mode)
            .map_err(|_| PostgresError::InvalidSslMode)?;

        let base = PgConnectOptions::new_without_pgpass()
            .host(&env.postgres_host)
            .port(env.postgres_port)
            .username(&env.postgres_username)
            .password(&env.postgres_password)
            .ssl_mode(ssl_mode)
            .application_name(env!("CARGO_PKG_NAME"))
            .disable_statement_logging();

        let (pool, created) = open_pool(
            &base,
            &env.postgres_database,
            env.postgres_create_database,
            env.postgres_max_connections,
            env.postgres_connect_timeout,
        )
        .await?;

        logger.info(
            &startup_context(),
            "composition/driver/postgres",
            if created {
                "database created"
            } else {
                "database confirmed"
            },
            Some(&Meta::from([(
                "database".into(),
                env.postgres_database.clone().into(),
            )])),
        );

        Ok(Self { pool })
    }

    pub fn pool(&self) -> &PgPool {
        &self.pool
    }

    /// Close the pool within the shutdown deadline.
    pub async fn shutdown(&self, deadline: Duration) -> Result<(), PostgresShutdownError> {
        match tokio::time::timeout(deadline, self.pool.close()).await {
            Ok(()) => Ok(()),
            Err(_) => Err(PostgresShutdownError::Timeout),
        }
    }
}

async fn open_pool(
    base: &PgConnectOptions,
    database: &str,
    create: bool,
    max_connections: u32,
    acquire_timeout: Duration,
) -> Result<(PgPool, bool), PostgresError> {
    match open(base, database, max_connections, acquire_timeout).await {
        Ok(pool) => Ok((pool, false)),
        Err(error) if create && missing(&error) => {
            create_database(base, database).await?;
            let pool = open(base, database, max_connections, acquire_timeout)
                .await
                .map_err(|error| PostgresError::Database(DatabaseError::Connect(error)))?;
            Ok((pool, true))
        }
        Err(error) => Err(PostgresError::Database(DatabaseError::Connect(error))),
    }
}

async fn open(
    base: &PgConnectOptions,
    database: &str,
    max_connections: u32,
    acquire_timeout: Duration,
) -> Result<PgPool, sqlx::Error> {
    PgPoolOptions::new()
        .max_connections(max_connections)
        .acquire_timeout(acquire_timeout)
        .connect_with(base.clone().database(database))
        .await
}

/// True when the connection failed because the database does not exist (`3D000`).
fn missing(error: &sqlx::Error) -> bool {
    sqlstate(error).as_deref() == Some("3D000")
}

/// True when the database appeared between our check and the create (`42P04`).
fn duplicate(error: &sqlx::Error) -> bool {
    sqlstate(error).as_deref() == Some("42P04")
}

fn sqlstate(error: &sqlx::Error) -> Option<std::borrow::Cow<'_, str>> {
    error.as_database_error()?.code()
}

async fn create_database(base: &PgConnectOptions, database: &str) -> Result<(), PostgresError> {
    let mut last = None;

    for maintenance in MAINTENANCE_DATABASES {
        let mut connection =
            match PgConnection::connect_with(&base.clone().database(maintenance)).await {
                Ok(connection) => connection,
                Err(error) => {
                    last = Some(error);
                    continue;
                }
            };

        let result = sqlx::raw_sql(sqlx::AssertSqlSafe(create_statement(database)))
            .execute(&mut connection)
            .await;

        // Closing is best effort: the outcome that matters is already decided.
        let _ = connection.close().await;

        return match result {
            Ok(_) => Ok(()),
            Err(error) if duplicate(&error) => Ok(()),
            Err(error) => Err(PostgresError::Database(DatabaseError::Create(error))),
        };
    }

    Err(PostgresError::Database(DatabaseError::Create(
        last.expect("at least one maintenance database is tried"),
    )))
}

/// The `CREATE DATABASE` statement for `database`.
fn create_statement(database: &str) -> String {
    format!("CREATE DATABASE \"{}\"", database.replace('"', "\"\""))
}

/// Why the PostgreSQL driver could not start.
#[derive(Debug)]
pub enum PostgresError {
    InvalidSslMode,
    Database(DatabaseError),
}

impl fmt::Display for PostgresError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidSslMode => formatter.write_str("PostgreSQL SSL mode is invalid"),
            Self::Database(error) => error.fmt(formatter),
        }
    }
}

impl Error for PostgresError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidSslMode => None,
            Self::Database(source) => Some(source),
        }
    }
}

/// The configured database could not be opened or created.
#[derive(Debug)]
pub enum DatabaseError {
    Connect(sqlx::Error),
    Create(sqlx::Error),
}

impl fmt::Display for DatabaseError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Connect(_) => {
                formatter.write_str("could not connect to the configured PostgreSQL database")
            }
            Self::Create(_) => formatter.write_str(
                "could not create the configured PostgreSQL database; create it manually or \
                 grant the role CREATEDB",
            ),
        }
    }
}

impl Error for DatabaseError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Connect(source) | Self::Create(source) => Some(source),
        }
    }
}

/// The pool did not close within its deadline.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PostgresShutdownError {
    Timeout,
}

impl fmt::Display for PostgresShutdownError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("the PostgreSQL connection pool did not close within the deadline")
    }
}

impl Error for PostgresShutdownError {}

#[cfg(test)]
mod tests {
    use std::{borrow::Cow, error::Error, fmt};

    use sqlx::{Error as SqlxError, error::ErrorKind};

    use super::{create_statement, duplicate, missing};

    #[derive(Debug)]
    struct SqlState(&'static str);

    impl fmt::Display for SqlState {
        fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
            formatter.write_str("simulated database error")
        }
    }

    impl Error for SqlState {}

    impl sqlx::error::DatabaseError for SqlState {
        fn message(&self) -> &str {
            "simulated database error"
        }

        fn code(&self) -> Option<Cow<'_, str>> {
            Some(Cow::Borrowed(self.0))
        }

        fn as_error(&self) -> &(dyn Error + Send + Sync + 'static) {
            self
        }

        fn as_error_mut(&mut self) -> &mut (dyn Error + Send + Sync + 'static) {
            self
        }

        fn into_error(self: Box<Self>) -> Box<dyn Error + Send + Sync + 'static> {
            self
        }

        fn kind(&self) -> ErrorKind {
            ErrorKind::Other
        }
    }

    fn database_error(code: &'static str) -> SqlxError {
        SqlxError::Database(Box::new(SqlState(code)))
    }

    #[test]
    fn a_missing_database_is_recognized() {
        assert!(missing(&database_error("3D000")));
        assert!(!missing(&database_error("28P01")));
        assert!(!missing(&SqlxError::PoolTimedOut));
    }

    #[test]
    fn a_duplicate_database_is_success() {
        assert!(duplicate(&database_error("42P04")));
        assert!(!duplicate(&database_error("42501")));
    }

    #[test]
    fn the_create_statement_quotes_the_identifier() {
        assert_eq!(create_statement("mayotee"), "CREATE DATABASE \"mayotee\"");
        assert_eq!(create_statement("a\"b"), "CREATE DATABASE \"a\"\"b\"");
    }
}
