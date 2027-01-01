use uuid::Uuid;

use crate::domain::models::{AccessClaims, AppContext, Permission};

/// Builds request-scoped context from transport-supplied actor and request values.
///
/// The implementation generates a service-local trace ID and never derives it from
/// caller input. Access claims and the resolved permission list may be attached
/// when available.
pub trait ContextFactory: Send + Sync {
    fn create(
        &self,
        actor: Option<String>,
        request_id: Option<Uuid>,
        access: Option<AccessClaims>,
        permissions: Option<Vec<Permission>>,
    ) -> AppContext;
}
