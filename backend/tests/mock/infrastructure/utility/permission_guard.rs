use std::sync::{Arc, Mutex};

use backend::domain::{
    contracts::utility::PermissionGuard,
    models::{AppContext, Permission},
};

#[derive(Clone)]
pub struct MockPermissionGuard {
    allowed: Arc<Mutex<bool>>,
    calls: Arc<Mutex<Vec<Vec<String>>>>,
}

impl Default for MockPermissionGuard {
    fn default() -> Self {
        Self::allowing()
    }
}

impl MockPermissionGuard {
    pub fn allowing() -> Self {
        Self {
            allowed: Arc::new(Mutex::new(true)),
            calls: Arc::new(Mutex::new(Vec::new())),
        }
    }

    pub fn denying() -> Self {
        Self {
            allowed: Arc::new(Mutex::new(false)),
            calls: Arc::new(Mutex::new(Vec::new())),
        }
    }

    pub fn calls(&self) -> Vec<Vec<String>> {
        self.calls.lock().unwrap().clone()
    }
}

impl PermissionGuard for MockPermissionGuard {
    fn check(&self, _context: &AppContext, permissions: &[Permission]) -> bool {
        *self.allowed.lock().unwrap()
    }

    fn check_slugs(&self, _context: &AppContext, required: &[&str]) -> bool {
        self.calls
            .lock()
            .unwrap()
            .push(required.iter().map(|value| (*value).to_owned()).collect());
        *self.allowed.lock().unwrap()
    }
}
