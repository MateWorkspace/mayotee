mod routes;

pub use crate::presentation::Dependencies;
pub use middleware::RequestContext;
pub use routes::router;

pub(crate) mod handler;
pub(crate) mod middleware;
pub mod openapi;
pub mod request;
pub mod response;

/// HTTP-only settings that are not usecase dependencies.
pub struct HttpConfig {
    /// Public gateway base, used as the OpenAPI `servers` entry.
    pub public_api_base_url: String,
    /// Exact browser origins allowed to call the API.
    pub cors_origins: Vec<String>,
}
