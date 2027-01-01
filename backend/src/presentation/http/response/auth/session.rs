use serde::Serialize;

use crate::domain::usecases::auth::session::{SessionSnapshot, SessionTokens, SessionUser};

/// The session body returned by sign-in and refresh.
#[derive(utoipa::ToSchema, Clone, Debug, Serialize)]
pub struct SessionResponse {
    pub access_token: String,
    pub refresh_token: String,
    pub user: SessionUserResponse,
    pub permissions: Vec<String>,
}

/// The body returned by `GET /v1/auth/me`: who the caller is right now.
#[derive(utoipa::ToSchema, Clone, Debug, Serialize)]
pub struct WhoamiResponse {
    pub user: SessionUserResponse,
    pub permissions: Vec<String>,
}

#[derive(utoipa::ToSchema, Clone, Debug, Serialize)]
pub struct SessionUserResponse {
    pub id: i64,
    pub name: String,
    pub role_id: i64,
    pub role_name: String,
    pub username: Option<String>,
    pub email: Option<String>,
}

impl From<SessionUser> for SessionUserResponse {
    fn from(value: SessionUser) -> Self {
        Self {
            id: value.id,
            name: value.name,
            role_id: value.role_id,
            role_name: value.role_name,
            username: value.username,
            email: value.email,
        }
    }
}

fn permission_slugs(snapshot: SessionSnapshot) -> (SessionUserResponse, Vec<String>) {
    let SessionSnapshot { user, permissions } = snapshot;
    (
        user.into(),
        permissions
            .into_iter()
            .map(|permission| permission.slug)
            .collect(),
    )
}

impl From<SessionSnapshot> for WhoamiResponse {
    fn from(value: SessionSnapshot) -> Self {
        let (user, permissions) = permission_slugs(value);
        Self { user, permissions }
    }
}

impl From<SessionTokens> for SessionResponse {
    fn from(value: SessionTokens) -> Self {
        let SessionTokens {
            access_token,
            refresh_token,
            snapshot,
        } = value;
        let (user, permissions) = permission_slugs(snapshot);
        Self {
            access_token,
            refresh_token,
            user,
            permissions,
        }
    }
}
