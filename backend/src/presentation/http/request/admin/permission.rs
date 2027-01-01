use serde::Deserialize;

use crate::domain::usecases::admin::permission::ListPermissions;

#[derive(utoipa::IntoParams, utoipa::ToSchema, Clone, Debug, Deserialize)]
#[into_params(parameter_in = Query)]
pub struct ListPermissionsQuery {
    pub name_contains: Option<String>,
    #[serde(default = "crate::presentation::http::request::page::default_limit")]
    #[param(required = false, default = 10)]
    pub limit: u32,
    #[serde(default)]
    #[param(required = false, default = 0)]
    pub offset: u32,
}

impl ListPermissionsQuery {
    pub(crate) fn into_list(self) -> ListPermissions {
        ListPermissions {
            name_contains: self.name_contains,
            page: crate::presentation::http::request::page::page_from(self.limit, self.offset),
        }
    }
}
