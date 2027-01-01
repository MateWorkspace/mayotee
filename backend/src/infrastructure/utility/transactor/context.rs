use std::{future::Future, pin::Pin};

use sqlx::{
    Executor, Postgres,
    postgres::{PgArguments, PgQueryResult, PgRow},
    query::Query,
};

use crate::domain::contracts::utility::transactor::TransactionContext;

type SqlFuture<'a, T> = Pin<Box<dyn Future<Output = Result<T, sqlx::Error>> + Send + 'a>>;

/// PostgreSQL transaction handler passed to repository operations.
pub struct PgTransactionContext {
    transaction: sqlx::Transaction<'static, Postgres>,
}

impl PgTransactionContext {
    pub(crate) fn new(transaction: sqlx::Transaction<'static, Postgres>) -> Self {
        Self { transaction }
    }

    pub(crate) async fn commit(self) -> Result<(), sqlx::Error> {
        self.transaction.commit().await
    }

    pub(crate) async fn rollback(self) -> Result<(), sqlx::Error> {
        self.transaction.rollback().await
    }

    pub(crate) fn execute<'a, 'q: 'a>(
        &'a mut self,
        query: Query<'q, Postgres, PgArguments>,
    ) -> SqlFuture<'a, PgQueryResult> {
        Box::pin(async move { (&mut *self.transaction).execute(query).await })
    }

    pub(crate) fn fetch_all<'a, 'q: 'a>(
        &'a mut self,
        query: Query<'q, Postgres, PgArguments>,
    ) -> SqlFuture<'a, Vec<PgRow>> {
        Box::pin(async move { (&mut *self.transaction).fetch_all(query).await })
    }

    pub(crate) fn fetch_one<'a, 'q: 'a>(
        &'a mut self,
        query: Query<'q, Postgres, PgArguments>,
    ) -> SqlFuture<'a, PgRow> {
        Box::pin(async move { (&mut *self.transaction).fetch_one(query).await })
    }

    pub(crate) fn fetch_optional<'a, 'q: 'a>(
        &'a mut self,
        query: Query<'q, Postgres, PgArguments>,
    ) -> SqlFuture<'a, Option<PgRow>> {
        Box::pin(async move { (&mut *self.transaction).fetch_optional(query).await })
    }
}

impl TransactionContext for PgTransactionContext {}
