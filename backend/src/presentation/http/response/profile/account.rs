use serde::Serialize;

use crate::domain::models::entity::{BaseAuth, User};

use super::super::model::AuditResponse;

/// The caller's own account.
///
/// Carries the credential record beside the identity so the account page needs
/// one request. `avatar_url` is presigned and short-lived; it is never stored.
#[derive(utoipa::ToSchema, Clone, Debug, Serialize)]
pub struct AccountResponse {
    pub id: i64,
    pub role_id: i64,
    pub name: String,
    pub bio: String,
    pub is_active: bool,
    pub credentials: Option<AccountCredentialsResponse>,
    /// Short-lived URL for the current avatar, or `null` when there is none.
    pub avatar_url: Option<String>,
    pub audit: AuditResponse,
}

/// The credential record, minus anything secret.
#[derive(utoipa::ToSchema, Clone, Debug, Serialize)]
pub struct AccountCredentialsResponse {
    pub username: String,
    pub email: Option<String>,
    pub is_email_verified: bool,
}

pub(crate) fn account_credentials(value: BaseAuth) -> AccountCredentialsResponse {
    AccountCredentialsResponse {
        username: value.username,
        email: value.email,
        is_email_verified: value.is_email_verified,
    }
}

pub(crate) fn account(
    value: User,
    credentials: Option<BaseAuth>,
    avatar_url: Option<String>,
) -> AccountResponse {
    AccountResponse {
        id: value.id,
        role_id: value.role_id,
        name: value.name,
        bio: value.bio,
        is_active: value.is_active,
        credentials: credentials.map(account_credentials),
        avatar_url,
        audit: AuditResponse::new(value.created_at, value.updated_at),
    }
}
