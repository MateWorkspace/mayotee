use std::sync::{Arc, Mutex};

use backend::domain::{
    contracts::caching::{CacheFuture, EmailVerificationCache, EmailVerificationState},
    models::AppContext,
};

#[derive(Default)]
struct State {
    get: Option<EmailVerificationState>,
    sets: Vec<(i64, EmailVerificationState)>,
    removes: Vec<i64>,
}

#[derive(Clone, Default)]
pub struct MockEmailVerificationCache {
    state: Arc<Mutex<State>>,
}

impl MockEmailVerificationCache {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_state(&self, state: EmailVerificationState) -> &Self {
        self.state.lock().unwrap().get = Some(state);
        self
    }

    pub fn removes(&self) -> Vec<i64> {
        self.state.lock().unwrap().removes.clone()
    }

    pub fn sets(&self) -> Vec<(i64, EmailVerificationState)> {
        self.state.lock().unwrap().sets.clone()
    }
}

impl EmailVerificationCache for MockEmailVerificationCache {
    fn get<'a>(
        &'a self,
        _context: &'a AppContext,
        _user_id: i64,
    ) -> CacheFuture<'a, Option<EmailVerificationState>> {
        Box::pin(async move { self.state.lock().unwrap().get.clone() })
    }

    fn set<'a>(
        &'a self,
        _context: &'a AppContext,
        user_id: i64,
        value: &'a EmailVerificationState,
    ) -> CacheFuture<'a, ()> {
        let value = value.clone();
        Box::pin(async move {
            self.state.lock().unwrap().sets.push((user_id, value));
        })
    }

    fn remove<'a>(&'a self, _context: &'a AppContext, user_id: i64) -> CacheFuture<'a, ()> {
        Box::pin(async move {
            self.state.lock().unwrap().removes.push(user_id);
        })
    }
}
