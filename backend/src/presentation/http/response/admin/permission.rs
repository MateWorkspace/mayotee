use serde::Serialize;

use crate::domain::{models::entity::Permission, usecases::admin::permission::PermissionGroup};

use super::super::page::PageResponse;

#[derive(utoipa::ToSchema, Clone, Debug, Serialize)]
pub struct PermissionResponse {
    pub id: i64,
    pub slug: String,
    pub name: String,
    pub description: String,
    pub created_at: String,
}

#[derive(utoipa::ToSchema, Clone, Debug, Serialize)]
pub struct PermissionListResponse {
    pub data: Vec<PermissionResponse>,
    pub page: PageResponse,
}

#[derive(utoipa::ToSchema, Serialize)]
pub struct PermissionGroupListResponse {
    pub data: Vec<PermissionGroupResponse>,
}

#[derive(utoipa::ToSchema, Serialize)]
pub struct PermissionGroupResponse {
    pub resource: String,
    pub label: String,
    pub permissions: Vec<GroupedPermissionResponse>,
}

#[derive(utoipa::ToSchema, Serialize)]
pub struct GroupedPermissionResponse {
    #[serde(flatten)]
    pub permission: PermissionResponse,
    pub action: String,
}

pub(crate) fn permission(value: Permission) -> PermissionResponse {
    PermissionResponse {
        id: value.id,
        slug: value.slug,
        name: value.name,
        description: value.description,
        created_at: value.created_at.to_rfc3339(),
    }
}

pub(crate) fn permission_group(group: PermissionGroup) -> PermissionGroupResponse {
    PermissionGroupResponse {
        resource: group.resource,
        label: group.label,
        permissions: group
            .permissions
            .into_iter()
            .map(|entry| GroupedPermissionResponse {
                permission: permission(entry.permission),
                action: entry.action,
            })
            .collect(),
    }
}
