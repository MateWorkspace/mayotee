use std::sync::Arc;

use utoipa_axum::router::OpenApiRouter;

use crate::presentation::http::Dependencies;

pub(crate) mod account;
pub(crate) mod account_err;
pub(crate) mod api_key;
pub(crate) mod api_key_err;
pub(crate) mod avatar;
pub(crate) mod avatar_err;
pub(crate) mod email_verify;
pub(crate) mod email_verify_err;
pub(crate) mod password;
pub(crate) mod password_err;

pub(crate) fn routes() -> OpenApiRouter<Arc<Dependencies>> {
    OpenApiRouter::new()
        .merge(account::routes())
        .merge(password::routes())
        .merge(api_key::routes())
        .merge(avatar::routes())
        .merge(email_verify::routes())
}
