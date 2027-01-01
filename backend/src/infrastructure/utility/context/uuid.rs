use uuid::Uuid;

use crate::domain::{
    contracts::utility::context::ContextFactory,
    models::{AccessClaims, AppContext, Permission},
};

/// Builds AppContext with a fresh service-local trace ID.
#[derive(Clone, Copy, Debug, Default)]
pub struct UuidContextFactory;

impl UuidContextFactory {
    pub const fn new() -> Self {
        Self
    }
}

impl ContextFactory for UuidContextFactory {
    fn create(
        &self,
        actor: Option<String>,
        request_id: Option<Uuid>,
        access: Option<AccessClaims>,
        permissions: Option<Vec<Permission>>,
    ) -> AppContext {
        AppContext {
            actor,
            request_id,
            trace_id: Uuid::new_v4(),
            access,
            permissions: permissions.unwrap_or_default(),
        }
    }
}
