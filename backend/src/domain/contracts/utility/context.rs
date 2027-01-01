use uuid::Uuid;

use crate::domain::models::AppContext;

/// Builds request-scoped context from transport-supplied actor and request values.
///
/// The implementation generates a service-local trace ID and never derives it from
/// caller input.
pub trait ContextFactory: Send + Sync {
    fn create(&self, actor: Option<String>, request_id: Option<Uuid>) -> AppContext;
}
