use serde::Serialize;

use crate::domain::{contracts::repository::user::UserView, models::entity::User};

use super::super::{model::AuditResponse, page::PageResponse};

#[derive(utoipa::ToSchema, Clone, Debug, Serialize)]
pub struct UserResponse {
    pub id: i64,
    pub role_id: i64,
    pub name: String,
    pub bio: String,
    pub avatar_path: Option<String>,
    pub is_active: bool,
    pub suspended_until: Option<String>,
    pub audit: AuditResponse,
}

#[derive(utoipa::ToSchema, Clone, Debug, Serialize)]
pub struct UserViewResponse {
    #[serde(flatten)]
    pub user: UserResponse,
    pub username: Option<String>,
    pub email: Option<String>,
}

#[derive(utoipa::ToSchema, Clone, Debug, Serialize)]
pub struct UserListResponse {
    pub data: Vec<UserViewResponse>,
    pub page: PageResponse,
}

pub(crate) fn user(value: User) -> UserResponse {
    UserResponse {
        id: value.id,
        role_id: value.role_id,
        name: value.name,
        bio: value.bio,
        avatar_path: value.avatar_path,
        is_active: value.is_active,
        suspended_until: value.suspended_until.map(|at| at.to_rfc3339()),
        audit: AuditResponse::new(value.created_at, value.updated_at),
    }
}

pub(crate) fn user_view(value: UserView) -> UserViewResponse {
    UserViewResponse {
        user: user(value.user),
        username: value.username,
        email: value.email,
    }
}
