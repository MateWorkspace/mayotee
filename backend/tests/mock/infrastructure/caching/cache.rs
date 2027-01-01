use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

use backend::domain::{
    contracts::caching::{Cache, CacheFuture, CacheKind},
    models::AppContext,
};

#[derive(Default)]
struct State {
    values: HashMap<String, (CacheKind, Vec<u8>)>,
    gets: Vec<String>,
    sets: Vec<(String, CacheKind)>,
    removes: Vec<String>,
}

#[derive(Clone, Default)]
pub struct MockCache {
    state: Arc<Mutex<State>>,
}

impl MockCache {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert_raw(&self, key: &str, kind: CacheKind, value: Vec<u8>) {
        self.state
            .lock()
            .unwrap()
            .values
            .insert(key.to_owned(), (kind, value));
    }

    pub fn raw(&self, key: &str) -> Option<Vec<u8>> {
        self.state
            .lock()
            .unwrap()
            .values
            .get(key)
            .map(|(_, value)| value.clone())
    }

    pub fn gets(&self) -> Vec<String> {
        self.state.lock().unwrap().gets.clone()
    }

    pub fn sets(&self) -> Vec<(String, CacheKind)> {
        self.state.lock().unwrap().sets.clone()
    }

    pub fn removes(&self) -> Vec<String> {
        self.state.lock().unwrap().removes.clone()
    }
}

impl Cache for MockCache {
    fn get<'a>(
        &'a self,
        _context: &'a AppContext,
        key: &'a str,
    ) -> CacheFuture<'a, Option<Vec<u8>>> {
        let key = key.to_owned();
        Box::pin(async move {
            let mut state = self.state.lock().unwrap();
            state.gets.push(key.clone());
            state.values.get(&key).map(|(_, value)| value.clone())
        })
    }

    fn set<'a>(
        &'a self,
        _context: &'a AppContext,
        key: &'a str,
        kind: CacheKind,
        value: Vec<u8>,
    ) -> CacheFuture<'a, ()> {
        let key = key.to_owned();
        Box::pin(async move {
            let mut state = self.state.lock().unwrap();
            state.sets.push((key.clone(), kind));
            state.values.insert(key, (kind, value));
        })
    }

    fn remove<'a>(&'a self, _context: &'a AppContext, key: &'a str) -> CacheFuture<'a, ()> {
        let key = key.to_owned();
        Box::pin(async move {
            let mut state = self.state.lock().unwrap();
            state.removes.push(key.clone());
            state.values.remove(&key);
        })
    }
}
