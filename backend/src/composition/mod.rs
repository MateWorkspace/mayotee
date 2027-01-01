pub mod application;
pub mod driver;
pub mod infrastructure;
pub mod launcher;
pub mod lifecycle;
pub mod presentation;

pub use launcher::launch;

use uuid::Uuid;

use crate::domain::models::AppContext;

/// A request-independent context for startup and background log lines.
pub(crate) fn startup_context() -> AppContext {
    AppContext {
        actor: Some("system".into()),
        request_id: None,
        trace_id: Uuid::new_v4(),
        access: None,
        permissions: Vec::new(),
    }
}
