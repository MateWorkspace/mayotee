use std::sync::{Arc, Mutex};

use backend::domain::{
    contracts::caching::{ApiKeyClaimsCache, CacheFuture},
    models::{AccessClaims, AppContext},
};

#[derive(Default)]
struct State {
    get: Option<AccessClaims>,
    sets: Vec<(String, AccessClaims)>,
    removes: Vec<String>,
}

#[derive(Clone, Default)]
pub struct MockApiKeyClaimsCache {
    state: Arc<Mutex<State>>,
}

impl MockApiKeyClaimsCache {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_claims(&self, claims: AccessClaims) -> &Self {
        self.state.lock().unwrap().get = Some(claims);
        self
    }

    pub fn sets(&self) -> Vec<(String, AccessClaims)> {
        self.state.lock().unwrap().sets.clone()
    }

    pub fn removes(&self) -> Vec<String> {
        self.state.lock().unwrap().removes.clone()
    }
}

impl ApiKeyClaimsCache for MockApiKeyClaimsCache {
    fn get<'a>(
        &'a self,
        _context: &'a AppContext,
        _key_hash: &'a str,
    ) -> CacheFuture<'a, Option<AccessClaims>> {
        Box::pin(async move { self.state.lock().unwrap().get.clone() })
    }

    fn set<'a>(
        &'a self,
        _context: &'a AppContext,
        key_hash: &'a str,
        claims: &'a AccessClaims,
    ) -> CacheFuture<'a, ()> {
        let key_hash = key_hash.to_owned();
        let claims = claims.clone();
        Box::pin(async move {
            self.state.lock().unwrap().sets.push((key_hash, claims));
        })
    }

    fn remove<'a>(&'a self, _context: &'a AppContext, key_hash: &'a str) -> CacheFuture<'a, ()> {
        let key_hash = key_hash.to_owned();
        Box::pin(async move {
            self.state.lock().unwrap().removes.push(key_hash);
        })
    }
}
