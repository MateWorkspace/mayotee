use serde::Deserialize;

use crate::domain::usecases::admin::role::{CreateRole, ListRoles, UpdateRole};

#[derive(utoipa::ToSchema, Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateRoleRequest {
    pub slug: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub is_default: bool,
}

impl From<CreateRoleRequest> for CreateRole {
    fn from(value: CreateRoleRequest) -> Self {
        Self {
            slug: value.slug,
            name: value.name,
            description: value.description,
            is_default: value.is_default,
        }
    }
}

#[derive(utoipa::ToSchema, Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UpdateRoleRequest {
    pub name: Option<String>,
    pub description: Option<String>,
    pub is_default: Option<bool>,
}

impl UpdateRoleRequest {
    pub(crate) fn into_update(self, id: i64) -> UpdateRole {
        UpdateRole {
            id,
            name: self.name,
            description: self.description,
            is_default: self.is_default,
        }
    }
}

#[derive(utoipa::IntoParams, utoipa::ToSchema, Clone, Debug, Deserialize)]
#[into_params(parameter_in = Query)]
pub struct ListRolesQuery {
    pub is_default: Option<bool>,
    pub name_contains: Option<String>,
    #[serde(default = "crate::presentation::http::request::page::default_limit")]
    #[param(required = false, default = 10)]
    pub limit: u32,
    #[serde(default)]
    #[param(required = false, default = 0)]
    pub offset: u32,
}

impl ListRolesQuery {
    pub(crate) fn into_list(self) -> ListRoles {
        ListRoles {
            is_default: self.is_default,
            name_contains: self.name_contains,
            page: crate::presentation::http::request::page::page_from(self.limit, self.offset),
        }
    }
}
