use std::sync::Arc;

use mayotee_proto::mayotee::v1 as proto;
use tonic::{Request, Response, Status};

use crate::{
    domain::usecases::auth::password_reset::{
        CompletePasswordReset, PasswordReset, RequestPasswordReset, ResendPasswordReset,
        VerifyPasswordReset,
    },
    presentation::{
        Dependencies,
        grpc::{
            handler::auth::password_reset_err::{
                complete_error, request_error, resend_error, verify_error,
            },
            mapper::models,
            middleware::context::RequestContext,
        },
    },
};

pub(crate) struct PasswordResetHandler {
    password_reset: Arc<dyn PasswordReset>,
}

impl PasswordResetHandler {
    pub(crate) fn new(dependencies: &Dependencies) -> Self {
        Self {
            password_reset: Arc::clone(&dependencies.password_reset),
        }
    }
}

#[tonic::async_trait]
impl proto::auth_password_reset_service_server::AuthPasswordResetService for PasswordResetHandler {
    async fn request(
        &self,
        request: Request<proto::AuthPasswordResetServiceRequestRequest>,
    ) -> Result<Response<proto::AuthPasswordResetServiceRequestResponse>, Status> {
        let context = RequestContext::from_request(&request)?.0;
        let request = request.into_inner();
        let challenge = self
            .password_reset
            .request_reset(
                &context,
                RequestPasswordReset {
                    identifier: request.identifier,
                },
            )
            .await
            .map_err(request_error)?;
        Ok(Response::new(
            proto::AuthPasswordResetServiceRequestResponse {
                challenge: Some(models::password_reset_challenge(challenge)),
            },
        ))
    }

    async fn resend(
        &self,
        request: Request<proto::AuthPasswordResetServiceResendRequest>,
    ) -> Result<Response<proto::AuthPasswordResetServiceResendResponse>, Status> {
        let context = RequestContext::from_request(&request)?.0;
        let request = request.into_inner();
        let challenge = self
            .password_reset
            .resend_reset(
                &context,
                ResendPasswordReset {
                    session_id: request.session_id,
                },
            )
            .await
            .map_err(resend_error)?;
        Ok(Response::new(
            proto::AuthPasswordResetServiceResendResponse {
                challenge: Some(models::password_reset_challenge(challenge)),
            },
        ))
    }

    async fn verify(
        &self,
        request: Request<proto::AuthPasswordResetServiceVerifyRequest>,
    ) -> Result<Response<proto::AuthPasswordResetServiceVerifyResponse>, Status> {
        let context = RequestContext::from_request(&request)?.0;
        let request = request.into_inner();
        self.password_reset
            .verify_reset(
                &context,
                VerifyPasswordReset {
                    session_id: request.session_id,
                    otp: request.otp,
                },
            )
            .await
            .map_err(verify_error)?;
        Ok(Response::new(
            proto::AuthPasswordResetServiceVerifyResponse {},
        ))
    }

    async fn complete(
        &self,
        request: Request<proto::AuthPasswordResetServiceCompleteRequest>,
    ) -> Result<Response<proto::AuthPasswordResetServiceCompleteResponse>, Status> {
        let context = RequestContext::from_request(&request)?.0;
        let request = request.into_inner();
        self.password_reset
            .complete_reset(
                &context,
                CompletePasswordReset {
                    session_id: request.session_id,
                    new_password: request.new_password,
                },
            )
            .await
            .map_err(complete_error)?;
        Ok(Response::new(
            proto::AuthPasswordResetServiceCompleteResponse {},
        ))
    }
}
