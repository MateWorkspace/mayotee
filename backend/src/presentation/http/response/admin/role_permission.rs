use serde::Serialize;

#[derive(utoipa::ToSchema, Clone, Debug, Serialize)]
pub struct PermissionSlugListResponse {
    pub data: Vec<String>,
}
