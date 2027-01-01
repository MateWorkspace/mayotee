use serde::Serialize;

#[derive(utoipa::ToSchema, Clone, Debug, Serialize)]
pub struct AvatarResponse {
    /// Presigned, short-lived, and regenerated on every upload.
    pub url: String,
}
