use crate::domain::{
    contracts::storage::{ObjectScope, ObjectStorage, StorageFuture},
    models::{AppContext, StorageError},
};

pub struct DisabledObjectStorage;

impl ObjectStorage for DisabledObjectStorage {
    fn configured(&self) -> bool {
        false
    }

    fn store<'a>(
        &'a self,
        _context: &'a AppContext,
        _scope: ObjectScope,
        _key: &'a str,
        _content: Vec<u8>,
        _content_type: &'a str,
    ) -> StorageFuture<'a, ()> {
        Box::pin(async move { Err(StorageError::NotConfigured) })
    }

    fn remove<'a>(
        &'a self,
        _context: &'a AppContext,
        _scope: ObjectScope,
        _key: &'a str,
    ) -> StorageFuture<'a, ()> {
        Box::pin(async move { Err(StorageError::NotConfigured) })
    }

    fn presigned_url<'a>(
        &'a self,
        _context: &'a AppContext,
        _scope: ObjectScope,
        _key: &'a str,
    ) -> StorageFuture<'a, String> {
        Box::pin(async move { Err(StorageError::NotConfigured) })
    }
}
