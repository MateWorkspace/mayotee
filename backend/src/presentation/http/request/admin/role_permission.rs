use serde::Deserialize;

use crate::domain::usecases::admin::role_permission::GrantPermission;

#[derive(utoipa::ToSchema, Clone, Copy, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GrantPermissionRequest {
    pub permission_id: i64,
}

impl GrantPermissionRequest {
    pub(crate) fn into_grant(self, role_id: i64) -> GrantPermission {
        GrantPermission {
            role_id,
            permission_id: self.permission_id,
        }
    }
}

/// Both segments of `/roles/{id}/permissions/{permission_id}`.
///
/// Field names must match the route parameter names.
#[derive(utoipa::ToSchema, utoipa::IntoParams, Clone, Copy, Debug, Deserialize)]
#[into_params(parameter_in = Path)]
pub struct RolePermissionPath {
    pub id: i64,
    pub permission_id: i64,
}
