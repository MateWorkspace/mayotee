use crate::domain::models::AppContext;

use super::StorageFuture;

/// Avatars in a bucket: put bytes, remove them, and sign a URL that reads them back.
///
/// The adapter owns the folder and the object's content type, so callers only
/// identify the avatar by its key.
pub trait AvatarStorage: Send + Sync {
    fn configured(&self) -> bool;

    fn store<'a>(
        &'a self,
        context: &'a AppContext,
        key: &'a str,
        content: Vec<u8>,
    ) -> StorageFuture<'a, ()>;

    fn remove<'a>(&'a self, context: &'a AppContext, key: &'a str) -> StorageFuture<'a, ()>;

    fn presigned_url<'a>(
        &'a self,
        context: &'a AppContext,
        key: &'a str,
    ) -> StorageFuture<'a, String>;
}
