use std::sync::{Arc, Mutex};

use backend::domain::{
    contracts::caching::{CacheFuture, PermissionListCache},
    models::AppContext,
};

#[derive(Default)]
struct State {
    get: Option<Vec<String>>,
    sets: Vec<(String, Vec<String>)>,
    invalidations: usize,
}

#[derive(Clone, Default)]
pub struct MockPermissionListCache {
    state: Arc<Mutex<State>>,
}

impl MockPermissionListCache {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_permissions(&self, permissions: Vec<String>) -> &Self {
        self.state.lock().unwrap().get = Some(permissions);
        self
    }

    pub fn sets(&self) -> Vec<(String, Vec<String>)> {
        self.state.lock().unwrap().sets.clone()
    }

    pub fn invalidations(&self) -> usize {
        self.state.lock().unwrap().invalidations
    }
}

impl PermissionListCache for MockPermissionListCache {
    fn get<'a>(
        &'a self,
        _context: &'a AppContext,
        _role_slug: &'a str,
    ) -> CacheFuture<'a, Option<Vec<String>>> {
        Box::pin(async move { self.state.lock().unwrap().get.clone() })
    }

    fn set<'a>(
        &'a self,
        _context: &'a AppContext,
        role_slug: &'a str,
        permissions: &'a [String],
    ) -> CacheFuture<'a, ()> {
        let role_slug = role_slug.to_owned();
        let permissions = permissions.to_vec();
        Box::pin(async move {
            self.state
                .lock()
                .unwrap()
                .sets
                .push((role_slug, permissions));
        })
    }

    fn invalidate<'a>(&'a self, _context: &'a AppContext) -> CacheFuture<'a, ()> {
        Box::pin(async move {
            self.state.lock().unwrap().invalidations += 1;
        })
    }
}
