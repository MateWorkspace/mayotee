use crate::domain::{
    contracts::storage::{AvatarStorage, StorageFuture},
    models::{AppContext, StorageError},
};

/// An avatar store that was never configured.
#[derive(Clone, Copy, Debug, Default)]
pub struct DisabledAvatarStorage;

impl DisabledAvatarStorage {
    pub const fn new() -> Self {
        Self
    }
}

impl AvatarStorage for DisabledAvatarStorage {
    fn configured(&self) -> bool {
        false
    }

    fn store<'a>(
        &'a self,
        _context: &'a AppContext,
        _key: &'a str,
        _content: Vec<u8>,
    ) -> StorageFuture<'a, ()> {
        Box::pin(async move { Err(StorageError::NotConfigured) })
    }

    fn remove<'a>(&'a self, _context: &'a AppContext, _key: &'a str) -> StorageFuture<'a, ()> {
        Box::pin(async move { Err(StorageError::NotConfigured) })
    }

    fn presigned_url<'a>(
        &'a self,
        _context: &'a AppContext,
        _key: &'a str,
    ) -> StorageFuture<'a, String> {
        Box::pin(async move { Err(StorageError::NotConfigured) })
    }
}
