use std::sync::Arc;

use uuid::Uuid;

use crate::domain::{
    contracts::utility::ContextFactory,
    models::{AccessClaims, AppContext, Permission, UsecaseError},
    usecases::{UsecaseFuture, misc::CreateAppContext},
};

pub struct AppContextCreator {
    factory: Arc<dyn ContextFactory>,
}

impl AppContextCreator {
    pub fn new(factory: Arc<dyn ContextFactory>) -> Self {
        Self { factory }
    }

    fn build(
        &self,
        actor: &str,
        request_id: Option<Uuid>,
        access: Option<AccessClaims>,
        permissions: Option<Vec<Permission>>,
    ) -> Result<AppContext, UsecaseError> {
        Ok(self
            .factory
            .create(Some(actor.to_owned()), request_id, access, permissions))
    }
}

impl CreateAppContext for AppContextCreator {
    fn create<'a>(
        &'a self,
        actor: Option<String>,
        request_id: Option<Uuid>,
        access: Option<AccessClaims>,
        permissions: Option<Vec<Permission>>,
    ) -> UsecaseFuture<'a, AppContext> {
        Box::pin(async move { Ok(self.factory.create(actor, request_id, access, permissions)) })
    }

    fn create_open<'a>(&'a self, request_id: Option<Uuid>) -> UsecaseFuture<'a, AppContext> {
        Box::pin(async move { self.build("open", request_id, None, None) })
    }

    fn create_system<'a>(&'a self, request_id: Option<Uuid>) -> UsecaseFuture<'a, AppContext> {
        Box::pin(async move { self.build("system", request_id, None, None) })
    }

    fn create_authenticated<'a>(
        &'a self,
        claims: AccessClaims,
        request_id: Option<Uuid>,
        permissions: Option<Vec<Permission>>,
    ) -> UsecaseFuture<'a, AppContext> {
        Box::pin(async move {
            let actor = claims.name.clone();
            self.build(&actor, request_id, Some(claims), permissions)
        })
    }
}
