use backend::domain::{
    models::{AccessClaims, AppContext, Permission, UsecaseError},
    usecases::{UsecaseFuture, misc::CreateAppContext},
};
use std::sync::{Arc, Mutex};
use uuid::Uuid;

#[derive(Default)]
struct State {
    open_error: Option<UsecaseError>,
    system_error: Option<UsecaseError>,
    authenticated_error: Option<UsecaseError>,
    calls: Vec<String>,
}

#[derive(Clone, Default)]
pub struct MockCreateAppContext {
    state: Arc<Mutex<State>>,
}

impl MockCreateAppContext {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn fail_open(&self, error: UsecaseError) -> &Self {
        self.state.lock().unwrap().open_error = Some(error);
        self
    }
    pub fn fail_system(&self, error: UsecaseError) -> &Self {
        self.state.lock().unwrap().system_error = Some(error);
        self
    }
    pub fn fail_authenticated(&self, error: UsecaseError) -> &Self {
        self.state.lock().unwrap().authenticated_error = Some(error);
        self
    }
    pub fn calls(&self) -> Vec<String> {
        self.state.lock().unwrap().calls.clone()
    }
}

impl CreateAppContext for MockCreateAppContext {
    fn create<'a>(
        &'a self,
        actor: Option<String>,
        request_id: Option<Uuid>,
        access: Option<AccessClaims>,
        permissions: Option<Vec<Permission>>,
    ) -> UsecaseFuture<'a, AppContext> {
        self.state.lock().unwrap().calls.push("create".into());
        Box::pin(async move {
            Ok(AppContext {
                actor,
                request_id,
                trace_id: Uuid::from_u128(100),
                access,
                permissions: permissions.unwrap_or_default(),
            })
        })
    }
    fn create_open<'a>(&'a self, request_id: Option<Uuid>) -> UsecaseFuture<'a, AppContext> {
        let error = {
            let mut s = self.state.lock().unwrap();
            s.calls.push("open".into());
            s.open_error.take()
        };
        Box::pin(async move {
            if let Some(error) = error {
                return Err(error);
            }
            Ok(AppContext {
                actor: Some("open".into()),
                request_id,
                trace_id: Uuid::from_u128(101),
                access: None,
                permissions: Vec::new(),
            })
        })
    }
    fn create_system<'a>(&'a self, request_id: Option<Uuid>) -> UsecaseFuture<'a, AppContext> {
        let error = {
            let mut s = self.state.lock().unwrap();
            s.calls.push("system".into());
            s.system_error.take()
        };
        Box::pin(async move {
            if let Some(error) = error {
                return Err(error);
            }
            Ok(AppContext {
                actor: Some("system".into()),
                request_id,
                trace_id: Uuid::from_u128(102),
                access: None,
                permissions: Vec::new(),
            })
        })
    }
    fn create_authenticated<'a>(
        &'a self,
        claims: AccessClaims,
        request_id: Option<Uuid>,
        permissions: Option<Vec<Permission>>,
    ) -> UsecaseFuture<'a, AppContext> {
        let error = {
            let mut s = self.state.lock().unwrap();
            s.calls.push(format!("authenticated:{}", claims.user_id));
            s.authenticated_error.take()
        };
        Box::pin(async move {
            if let Some(error) = error {
                return Err(error);
            }
            let actor = Some(claims.name.clone());
            Ok(AppContext {
                actor,
                request_id,
                trace_id: Uuid::from_u128(103),
                access: Some(claims),
                permissions: permissions.unwrap_or_default(),
            })
        })
    }
}
