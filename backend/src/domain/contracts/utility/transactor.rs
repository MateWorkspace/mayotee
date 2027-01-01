use std::{any::Any, future::Future, pin::Pin};

use sqlx::Error;

/// A boxed future returned by [`Transactor::with_tx`].
pub type TxFuture<'a, T, E> = Pin<Box<dyn Future<Output = Result<T, E>> + Send + 'a>>;

/// Marker trait for the transaction handler passed to repository operations.
///
/// Repositories receive an implementation of this trait as a parameter when they
/// must share the transaction opened by [`Transactor::with_tx`].
pub trait TransactionContext: Send + Sync + Any {}

/// Runs one unit of work inside a single transaction.
///
/// The callback receives the transaction handler and must return a boxed future;
/// the transactor commits on success and rolls back on error, preserving the
/// callback error. Begin and commit failures surface as the callback's error type.
pub trait Transactor: Send + Sync {
    fn with_tx<'a, T, E, F>(&'a self, operation: F) -> TxFuture<'a, T, E>
    where
        F: for<'b> FnOnce(&'b mut dyn TransactionContext) -> TxFuture<'b, T, E> + Send + 'a,
        T: Send + 'a,
        E: From<Error> + Send + 'a;
}
