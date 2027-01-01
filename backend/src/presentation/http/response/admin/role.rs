use serde::Serialize;

use crate::domain::models::entity::Role;

use super::super::{model::AuditResponse, page::PageResponse};

#[derive(utoipa::ToSchema, Clone, Debug, Serialize)]
pub struct RoleResponse {
    pub id: i64,
    pub slug: String,
    pub name: String,
    pub description: String,
    pub is_default: bool,
    pub audit: AuditResponse,
}

#[derive(utoipa::ToSchema, Clone, Debug, Serialize)]
pub struct RoleListResponse {
    pub data: Vec<RoleResponse>,
    pub page: PageResponse,
}

pub(crate) fn role(value: Role) -> RoleResponse {
    RoleResponse {
        id: value.id,
        slug: value.slug,
        name: value.name,
        description: value.description,
        is_default: value.is_default,
        audit: AuditResponse::new(value.created_at, value.updated_at),
    }
}
