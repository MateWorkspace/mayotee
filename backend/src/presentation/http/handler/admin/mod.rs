use std::sync::Arc;

use utoipa_axum::router::OpenApiRouter;

use crate::presentation::http::Dependencies;

pub(crate) mod api_key;
pub(crate) mod api_key_err;
pub(crate) mod permission;
pub(crate) mod permission_err;
pub(crate) mod role;
pub(crate) mod role_err;
pub(crate) mod role_permission;
pub(crate) mod role_permission_err;
pub(crate) mod user;
pub(crate) mod user_err;

pub(crate) fn routes() -> OpenApiRouter<Arc<Dependencies>> {
    OpenApiRouter::new()
        .merge(api_key::routes())
        .merge(role::routes())
        .merge(role_permission::routes())
        .merge(permission::routes())
        .merge(user::routes())
}
