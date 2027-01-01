/// The multipart body accepted by the avatar upload.
///
/// The handler reads the part directly; this schema exists only for the document.
#[derive(utoipa::ToSchema)]
pub struct AvatarUploadRequest {
    /// JPEG or PNG, decoded at most 5 MiB.
    #[schema(value_type = String, format = Binary)]
    pub avatar: String,
}
