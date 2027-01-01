use std::sync::{Arc, Mutex};

use backend::domain::{
    contracts::utility::ContextFactory,
    models::{AccessClaims, AppContext, Permission},
};
use uuid::Uuid;

#[derive(Clone)]
pub struct MockContextFactory {
    trace_id: Uuid,
    calls: Arc<Mutex<usize>>,
}

impl Default for MockContextFactory {
    fn default() -> Self {
        Self {
            trace_id: Uuid::from_u128(99),
            calls: Arc::new(Mutex::new(0)),
        }
    }
}

impl MockContextFactory {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn calls(&self) -> usize {
        *self.calls.lock().unwrap()
    }
}

impl ContextFactory for MockContextFactory {
    fn create(
        &self,
        actor: Option<String>,
        request_id: Option<Uuid>,
        access: Option<AccessClaims>,
        permissions: Option<Vec<Permission>>,
    ) -> AppContext {
        *self.calls.lock().unwrap() += 1;
        AppContext {
            actor,
            request_id,
            trace_id: self.trace_id,
            access,
            permissions: permissions.unwrap_or_default(),
        }
    }
}
