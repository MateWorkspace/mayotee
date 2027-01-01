use serde::Deserialize;

use crate::domain::usecases::profile::account::UpdateAccount;

#[derive(utoipa::ToSchema, Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
/// Fields left `null` or absent are unchanged.
///
/// An empty string clears a contact field, and `clear_email` explicitly clears
/// the stored email address. `avatar_path` is deliberately absent: the object
/// key belongs to the avatar endpoints.
pub struct UpdateAccountRequest {
    pub name: Option<String>,
    pub bio: Option<String>,
    pub username: Option<String>,
    pub email: Option<String>,
    #[serde(default)]
    pub clear_email: bool,
}

impl From<UpdateAccountRequest> for UpdateAccount {
    fn from(value: UpdateAccountRequest) -> Self {
        Self {
            name: value.name,
            bio: value.bio,
            username: value.username,
            email: value.email,
            clear_email: value.clear_email,
        }
    }
}
