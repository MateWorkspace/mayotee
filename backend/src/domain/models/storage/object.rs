//! Object keys are domain vocabulary, not a storage detail.

use uuid::Uuid;

/// The object key for one avatar, `{uuid}.{extension}`.
pub fn avatar_key(extension: &str) -> String {
    let extension = extension.trim_start_matches('.');
    format!("{}.{extension}", Uuid::new_v4())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_avatar_key_is_one_uuid_and_an_extension() {
        let key = avatar_key(".png");
        assert!(key.ends_with(".png"));
        assert_eq!(key.matches('/').count(), 0);
        assert_eq!(key.len(), 36 + 4);
    }

    #[test]
    fn two_uploads_never_share_a_key() {
        assert_ne!(avatar_key("jpg"), avatar_key("jpg"));
    }
}
