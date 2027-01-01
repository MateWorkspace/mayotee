use crate::domain::models::AppContext;

use super::StorageFuture;

/// What an object is, and therefore which folder it lives in.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ObjectScope {
    Avatar,
    ProductImage,
}

/// Objects in a bucket: put bytes, remove them, and sign a URL that reads them back.
pub trait ObjectStorage: Send + Sync {
    fn configured(&self) -> bool;

    fn store<'a>(
        &'a self,
        context: &'a AppContext,
        scope: ObjectScope,
        key: &'a str,
        content: Vec<u8>,
        content_type: &'a str,
    ) -> StorageFuture<'a, ()>;

    fn remove<'a>(
        &'a self,
        context: &'a AppContext,
        scope: ObjectScope,
        key: &'a str,
    ) -> StorageFuture<'a, ()>;

    fn presigned_url<'a>(
        &'a self,
        context: &'a AppContext,
        scope: ObjectScope,
        key: &'a str,
    ) -> StorageFuture<'a, String>;
}
