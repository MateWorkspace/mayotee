use std::sync::Arc;

use mayotee_proto::mayotee::v1 as proto;
use tonic::{Request, Response, Status};

use crate::{
    domain::usecases::auth::{RefreshInput, Session, SignInInput},
    presentation::{
        Dependencies,
        grpc::{
            handler::auth::session_err::{refresh_error, sign_in_error, whoami_error},
            mapper::models,
            middleware::context::RequestContext,
        },
    },
};

pub(crate) struct SessionHandler {
    session: Arc<dyn Session>,
}

impl SessionHandler {
    pub(crate) fn new(dependencies: &Dependencies) -> Self {
        Self {
            session: Arc::clone(&dependencies.session),
        }
    }
}

#[tonic::async_trait]
impl proto::auth_session_service_server::AuthSessionService for SessionHandler {
    async fn sign_in(
        &self,
        request: Request<proto::AuthSessionServiceSignInRequest>,
    ) -> Result<Response<proto::AuthSessionServiceSignInResponse>, Status> {
        let context = RequestContext::from_request(&request)?.0;
        let request = request.into_inner();
        let tokens = self
            .session
            .sign_in(
                &context,
                SignInInput {
                    username: request.username,
                    password: request.password,
                },
            )
            .await
            .map_err(sign_in_error)?;
        Ok(Response::new(proto::AuthSessionServiceSignInResponse {
            tokens: Some(models::session_tokens(tokens)),
        }))
    }

    async fn refresh(
        &self,
        request: Request<proto::AuthSessionServiceRefreshRequest>,
    ) -> Result<Response<proto::AuthSessionServiceRefreshResponse>, Status> {
        let context = RequestContext::from_request(&request)?.0;
        let request = request.into_inner();
        let tokens = self
            .session
            .refresh(
                &context,
                RefreshInput {
                    refresh_token: request.refresh_token,
                },
            )
            .await
            .map_err(refresh_error)?;
        Ok(Response::new(proto::AuthSessionServiceRefreshResponse {
            tokens: Some(models::session_tokens(tokens)),
        }))
    }

    async fn who_am_i(
        &self,
        request: Request<proto::AuthSessionServiceWhoAmIRequest>,
    ) -> Result<Response<proto::AuthSessionServiceWhoAmIResponse>, Status> {
        let context = RequestContext::from_request(&request)?.0;
        let snapshot = self.session.whoami(&context).await.map_err(whoami_error)?;
        Ok(Response::new(proto::AuthSessionServiceWhoAmIResponse {
            snapshot: Some(models::session_snapshot(snapshot)),
        }))
    }
}
