//! Admin API-key routes reuse the same wire shapes as the self-service routes.

pub use crate::presentation::http::response::profile::api_key::{
    ApiKeyListResponse, ApiKeyResponse, IssuedApiKeyResponse,
};
pub(crate) use crate::presentation::http::response::profile::api_key::{api_key, issued};
