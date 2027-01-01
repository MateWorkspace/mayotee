use uuid::Uuid;

use crate::domain::models::{AccessClaims, Permission};

/// Request-scoped metadata propagated through contracts and usecases.
///
/// `actor` is an opaque caller label. `access` is present only after a successful
/// access-token validation and is the sole source of the acting identity; it may be
/// absent and must not be treated as proof of authorization on its own.
/// `permissions` carries the permission list resolved for the active request.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AppContext {
    pub actor: Option<String>,
    pub request_id: Option<Uuid>,
    pub trace_id: Uuid,
    pub access: Option<AccessClaims>,
    pub permissions: Vec<Permission>,
}

impl AppContext {
    /// The acting user id, present only for an authenticated context.
    pub fn actor_id(&self) -> Option<i64> {
        self.access.as_ref().map(|access| access.user_id)
    }
}
