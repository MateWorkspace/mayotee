use serde::Deserialize;

use crate::domain::usecases::admin::api_key::{CreateApiKey, ListApiKeys, SetApiKeyActive};

#[derive(utoipa::IntoParams, utoipa::ToSchema, Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct ListApiKeysQuery {
    #[serde(default)]
    #[param(required = false, default = 10)]
    pub limit: u32,
    #[serde(default)]
    #[param(required = false, default = 0)]
    pub offset: u32,
    pub name_contains: Option<String>,
}

impl ListApiKeysQuery {
    pub(crate) fn into_list(self) -> ListApiKeys {
        ListApiKeys {
            name_contains: self
                .name_contains
                .map(|value| value.trim().to_owned())
                .filter(|value| !value.is_empty()),
            page: crate::presentation::http::request::page::page_from(self.limit, self.offset),
        }
    }
}

#[derive(utoipa::ToSchema, Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateApiKeyRequest {
    pub user_id: i64,
    pub name: String,
    #[serde(default)]
    pub description: String,
}

impl From<CreateApiKeyRequest> for CreateApiKey {
    fn from(value: CreateApiKeyRequest) -> Self {
        Self {
            user_id: value.user_id,
            name: value.name,
            description: value.description,
        }
    }
}

#[derive(utoipa::ToSchema, Clone, Copy, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SetApiKeyActiveRequest {
    pub is_active: bool,
}

impl SetApiKeyActiveRequest {
    pub(crate) fn into_input(self, id: i64) -> SetApiKeyActive {
        SetApiKeyActive {
            id,
            is_active: self.is_active,
        }
    }
}
