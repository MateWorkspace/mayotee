mod routes;

pub use middleware::RequestContext;
pub use routes::router;

pub(crate) mod handler;
pub(crate) mod middleware;
pub mod openapi;
pub mod request;
pub mod response;

use std::sync::Arc;

use crate::domain::{
    models::AppInfo,
    usecases::{
        admin::{ManageApiKey, ManagePermission, ManageRole, ManageRolePermission, ManageUser},
        auth::{ApiKeyAuth, PasswordReset, Session},
        misc::CreateAppContext,
        profile::{
            ChangePassword, ManageAccount, ManageAvatar, ManageEmailVerification, ManageOwnApiKey,
        },
    },
};

/// HTTP-only settings that are not usecase dependencies.
pub struct HttpConfig {
    /// Public gateway base, used as the OpenAPI `servers` entry.
    pub public_api_base_url: String,
    /// Exact browser origins allowed to call the API.
    pub cors_origins: Vec<String>,
}

/// Usecase dependencies supplied by composition.
pub struct Dependencies {
    /// Compiled service metadata, also served by `GET /v1/version`.
    pub app_info: AppInfo,
    pub create_app_context: Arc<dyn CreateAppContext>,
    pub session: Arc<dyn Session>,
    pub password_reset: Arc<dyn PasswordReset>,
    pub validate_api_key: Arc<dyn ApiKeyAuth>,

    pub manage_api_key: Arc<dyn ManageApiKey>,
    pub manage_role: Arc<dyn ManageRole>,
    pub manage_role_permission: Arc<dyn ManageRolePermission>,
    pub manage_permission: Arc<dyn ManagePermission>,
    pub manage_user: Arc<dyn ManageUser>,

    pub manage_account: Arc<dyn ManageAccount>,
    pub change_password: Arc<dyn ChangePassword>,
    pub manage_avatar: Arc<dyn ManageAvatar>,
    pub manage_own_api_key: Arc<dyn ManageOwnApiKey>,
    pub manage_email_verification: Arc<dyn ManageEmailVerification>,
}
