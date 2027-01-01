pub mod api_key;
pub mod base_auth;
pub mod email_verification;
pub mod future;
pub mod password_reset;
pub mod permission;
pub mod role;
pub mod role_permission;
pub mod user;

pub use api_key::ApiKeyRepository;
pub use base_auth::BaseAuthRepository;
pub use email_verification::EmailVerificationRepository;
pub use future::RepositoryFuture;
pub use password_reset::PasswordResetRepository;
pub use permission::PermissionRepository;
pub use role::RoleRepository;
pub use role_permission::RolePermissionRepository;
pub use user::UserRepository;

/// Offset pagination shared by list operations.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct Pagination {
    pub limit: u32,
    pub offset: u32,
}
