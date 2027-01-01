use serde::Deserialize;

use crate::domain::usecases::profile::api_key::CreateOwnApiKey;

#[derive(utoipa::ToSchema, Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateOwnApiKeyRequest {
    pub name: String,
    #[serde(default)]
    pub description: String,
}

impl From<CreateOwnApiKeyRequest> for CreateOwnApiKey {
    fn from(value: CreateOwnApiKeyRequest) -> Self {
        Self {
            name: value.name,
            description: value.description,
        }
    }
}

#[derive(utoipa::ToSchema, Clone, Copy, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SetActiveRequest {
    pub is_active: bool,
}
