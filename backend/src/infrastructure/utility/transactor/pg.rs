use sqlx::PgPool;

use crate::domain::contracts::utility::transactor::{TransactionContext, Transactor, TxFuture};

use super::context::PgTransactionContext;

/// PostgreSQL transaction scope backed by a connection pool.
pub struct PgTransactor {
    pool: PgPool,
}

impl PgTransactor {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

impl Transactor for PgTransactor {
    fn with_tx<'a, T, E, F>(&'a self, operation: F) -> TxFuture<'a, T, E>
    where
        F: for<'b> FnOnce(&'b mut dyn TransactionContext) -> TxFuture<'b, T, E> + Send + 'a,
        T: Send + 'a,
        E: From<sqlx::Error> + Send + 'a,
    {
        Box::pin(async move {
            let mut context = PgTransactionContext::new(self.pool.begin().await.map_err(E::from)?);

            match operation(&mut context).await {
                Ok(value) => {
                    context.commit().await.map_err(E::from)?;
                    Ok(value)
                }
                Err(error) => {
                    let _ = context.rollback().await;
                    Err(error)
                }
            }
        })
    }
}
