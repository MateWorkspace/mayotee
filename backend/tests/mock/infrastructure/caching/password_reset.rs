use std::sync::{Arc, Mutex};

use backend::domain::{
    contracts::caching::{CacheFuture, PasswordResetCache, PasswordResetState},
    models::AppContext,
};

#[derive(Default)]
struct State {
    get: Option<PasswordResetState>,
    sets: Vec<(String, PasswordResetState)>,
    removes: Vec<String>,
}

#[derive(Clone, Default)]
pub struct MockPasswordResetCache {
    state: Arc<Mutex<State>>,
}

impl MockPasswordResetCache {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_state(&self, state: PasswordResetState) -> &Self {
        self.state.lock().unwrap().get = Some(state);
        self
    }

    pub fn removes(&self) -> Vec<String> {
        self.state.lock().unwrap().removes.clone()
    }

    pub fn sets(&self) -> Vec<(String, PasswordResetState)> {
        self.state.lock().unwrap().sets.clone()
    }
}

impl PasswordResetCache for MockPasswordResetCache {
    fn get<'a>(
        &'a self,
        _context: &'a AppContext,
        _session_id: &'a str,
    ) -> CacheFuture<'a, Option<PasswordResetState>> {
        Box::pin(async move { self.state.lock().unwrap().get.clone() })
    }

    fn set<'a>(
        &'a self,
        _context: &'a AppContext,
        session_id: &'a str,
        value: &'a PasswordResetState,
    ) -> CacheFuture<'a, ()> {
        let session_id = session_id.to_owned();
        let value = value.clone();
        Box::pin(async move {
            self.state.lock().unwrap().sets.push((session_id, value));
        })
    }

    fn remove<'a>(&'a self, _context: &'a AppContext, session_id: &'a str) -> CacheFuture<'a, ()> {
        let session_id = session_id.to_owned();
        Box::pin(async move {
            self.state.lock().unwrap().removes.push(session_id);
        })
    }
}
