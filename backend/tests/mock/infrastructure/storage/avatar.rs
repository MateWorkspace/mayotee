use std::sync::{Arc, Mutex};

use backend::domain::{
    contracts::storage::{AvatarStorage, StorageFuture},
    models::{AppContext, StorageError},
};

#[derive(Default)]
struct State {
    configured: bool,
    store: Option<Result<(), StorageError>>,
    remove: Option<Result<(), StorageError>>,
    presign: Option<Result<String, StorageError>>,
    stored: Vec<(String, Vec<u8>)>,
    removed: Vec<String>,
    presigned: Vec<String>,
}

#[derive(Clone)]
pub struct MockAvatarStorage {
    state: Arc<Mutex<State>>,
}

impl Default for MockAvatarStorage {
    fn default() -> Self {
        Self {
            state: Arc::new(Mutex::new(State {
                configured: true,
                ..State::default()
            })),
        }
    }
}

impl MockAvatarStorage {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn configured(&self, value: bool) -> &Self {
        self.state.lock().unwrap().configured = value;
        self
    }

    pub fn store_result(&self, value: Result<(), StorageError>) -> &Self {
        self.state.lock().unwrap().store = Some(value);
        self
    }

    pub fn remove_result(&self, value: Result<(), StorageError>) -> &Self {
        self.state.lock().unwrap().remove = Some(value);
        self
    }

    pub fn presign_result(&self, value: Result<String, StorageError>) -> &Self {
        self.state.lock().unwrap().presign = Some(value);
        self
    }

    pub fn stored(&self) -> Vec<(String, Vec<u8>)> {
        self.state.lock().unwrap().stored.clone()
    }

    pub fn removed(&self) -> Vec<String> {
        self.state.lock().unwrap().removed.clone()
    }

    pub fn presigned(&self) -> Vec<String> {
        self.state.lock().unwrap().presigned.clone()
    }
}

impl AvatarStorage for MockAvatarStorage {
    fn configured(&self) -> bool {
        self.state.lock().unwrap().configured
    }

    fn store<'a>(
        &'a self,
        _context: &'a AppContext,
        key: &'a str,
        content: Vec<u8>,
    ) -> StorageFuture<'a, ()> {
        let key = key.to_owned();
        Box::pin(async move {
            let mut state = self.state.lock().unwrap();
            state.stored.push((key, content));
            state.store.take().unwrap_or(Ok(()))
        })
    }

    fn remove<'a>(&'a self, _context: &'a AppContext, key: &'a str) -> StorageFuture<'a, ()> {
        let key = key.to_owned();
        Box::pin(async move {
            let mut state = self.state.lock().unwrap();
            state.removed.push(key);
            state.remove.take().unwrap_or(Ok(()))
        })
    }

    fn presigned_url<'a>(
        &'a self,
        _context: &'a AppContext,
        key: &'a str,
    ) -> StorageFuture<'a, String> {
        let key = key.to_owned();
        Box::pin(async move {
            let mut state = self.state.lock().unwrap();
            state.presigned.push(key.clone());
            state
                .presign
                .take()
                .unwrap_or_else(|| Ok(format!("https://storage.test/{key}")))
        })
    }
}
