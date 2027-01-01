use std::{any::Any, future::Future, pin::Pin};

use sqlx::{
    PgPool, Postgres,
    postgres::{PgArguments, PgQueryResult, PgRow},
    query::Query,
};

use crate::{
    domain::{contracts::utility::transactor::TransactionContext, models::RepositoryError},
    infrastructure::utility::transactor::PgTransactionContext,
};

type SqlFuture<'a, T> = Pin<Box<dyn Future<Output = Result<T, sqlx::Error>> + Send + 'a>>;

/// Internal executor that runs statements on the pool or the supplied transaction.
pub(crate) enum PgExecutor<'a> {
    Pool(PgPool),
    Transaction(&'a mut PgTransactionContext),
}

impl<'a> PgExecutor<'a> {
    pub(crate) fn resolve(
        pool: &PgPool,
        tx: Option<&'a mut dyn TransactionContext>,
    ) -> Result<Self, RepositoryError> {
        match tx {
            None => Ok(Self::Pool(pool.clone())),
            Some(tx) => {
                let transaction = (tx as &mut dyn Any)
                    .downcast_mut::<PgTransactionContext>()
                    .ok_or_else(|| RepositoryError::Failure {
                        source: Box::new(std::io::Error::other(
                            "transaction context is not a PostgreSQL transaction",
                        )),
                    })?;
                Ok(Self::Transaction(transaction))
            }
        }
    }

    pub(crate) fn execute<'e, 'q: 'e>(
        &'e mut self,
        query: Query<'q, Postgres, PgArguments>,
    ) -> SqlFuture<'e, PgQueryResult> {
        Box::pin(async move {
            match self {
                Self::Pool(pool) => sqlx::Executor::execute(&*pool, query).await,
                Self::Transaction(transaction) => transaction.execute(query).await,
            }
        })
    }

    pub(crate) fn fetch_all<'e, 'q: 'e>(
        &'e mut self,
        query: Query<'q, Postgres, PgArguments>,
    ) -> SqlFuture<'e, Vec<PgRow>> {
        Box::pin(async move {
            match self {
                Self::Pool(pool) => sqlx::Executor::fetch_all(&*pool, query).await,
                Self::Transaction(transaction) => transaction.fetch_all(query).await,
            }
        })
    }

    pub(crate) fn fetch_one<'e, 'q: 'e>(
        &'e mut self,
        query: Query<'q, Postgres, PgArguments>,
    ) -> SqlFuture<'e, PgRow> {
        Box::pin(async move {
            match self {
                Self::Pool(pool) => sqlx::Executor::fetch_one(&*pool, query).await,
                Self::Transaction(transaction) => transaction.fetch_one(query).await,
            }
        })
    }

    pub(crate) fn fetch_optional<'e, 'q: 'e>(
        &'e mut self,
        query: Query<'q, Postgres, PgArguments>,
    ) -> SqlFuture<'e, Option<PgRow>> {
        Box::pin(async move {
            match self {
                Self::Pool(pool) => sqlx::Executor::fetch_optional(&*pool, query).await,
                Self::Transaction(transaction) => transaction.fetch_optional(query).await,
            }
        })
    }
}
