use std::sync::{Arc, Mutex};

use backend::domain::contracts::utility::transactor::{TransactionContext, Transactor, TxFuture};
use sqlx::Error;

#[derive(Clone, Copy, Debug, Default)]
pub struct MockTransactionContext;

impl TransactionContext for MockTransactionContext {}

#[derive(Clone, Default)]
pub struct MockTransactor {
    calls: Arc<Mutex<Vec<String>>>,
}

impl MockTransactor {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn calls(&self) -> Vec<String> {
        self.calls.lock().unwrap().clone()
    }
}

impl Transactor for MockTransactor {
    fn with_tx<'a, T, E, F>(&'a self, operation: F) -> TxFuture<'a, T, E>
    where
        F: for<'b> FnOnce(&'b mut dyn TransactionContext) -> TxFuture<'b, T, E> + Send + 'a,
        T: Send + 'a,
        E: From<Error> + Send + 'a,
    {
        Box::pin(async move {
            self.calls.lock().unwrap().push("begin".into());
            let mut transaction = MockTransactionContext;
            let result = operation(&mut transaction).await;
            self.calls.lock().unwrap().push("end".into());
            result
        })
    }
}
