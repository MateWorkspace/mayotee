use std::sync::Arc;

use mayotee_proto::mayotee::v1 as proto;
use tonic::{Request, Response, Status};

use crate::{
    domain::usecases::profile::email_verify::{ManageEmailVerification, VerifyEmail},
    presentation::{
        Dependencies,
        grpc::{
            handler::profile::email_verify_err::{send_error, verify_error},
            mapper::models,
            middleware::context::RequestContext,
        },
    },
};

pub(crate) struct EmailVerificationHandler {
    manage_email_verification: Arc<dyn ManageEmailVerification>,
}

impl EmailVerificationHandler {
    pub(crate) fn new(dependencies: &Dependencies) -> Self {
        Self {
            manage_email_verification: Arc::clone(&dependencies.manage_email_verification),
        }
    }
}

#[tonic::async_trait]
impl proto::profile_email_verification_service_server::ProfileEmailVerificationService
    for EmailVerificationHandler
{
    async fn send(
        &self,
        request: Request<proto::ProfileEmailVerificationServiceSendRequest>,
    ) -> Result<Response<proto::ProfileEmailVerificationServiceSendResponse>, Status> {
        let context = RequestContext::from_request(&request)?.0;
        let challenge = self
            .manage_email_verification
            .send_email_verification(&context)
            .await
            .map_err(send_error)?;
        Ok(Response::new(
            proto::ProfileEmailVerificationServiceSendResponse {
                challenge: Some(models::email_verification_challenge(challenge)),
            },
        ))
    }

    async fn verify(
        &self,
        request: Request<proto::ProfileEmailVerificationServiceVerifyRequest>,
    ) -> Result<Response<proto::ProfileEmailVerificationServiceVerifyResponse>, Status> {
        let context = RequestContext::from_request(&request)?.0;
        let request = request.into_inner();
        self.manage_email_verification
            .verify_email(
                &context,
                VerifyEmail {
                    session_id: request.session_id,
                    otp: request.otp,
                },
            )
            .await
            .map_err(verify_error)?;
        Ok(Response::new(
            proto::ProfileEmailVerificationServiceVerifyResponse {},
        ))
    }
}
