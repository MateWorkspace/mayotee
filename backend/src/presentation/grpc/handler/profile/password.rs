use std::sync::Arc;

use mayotee_proto::mayotee::v1 as proto;
use tonic::{Request, Response, Status};

use crate::{
    domain::usecases::profile::password::{ChangePassword, ChangePasswordInput},
    presentation::{
        Dependencies,
        grpc::{
            handler::profile::password_err::change_password_error,
            middleware::context::RequestContext,
        },
    },
};

pub(crate) struct PasswordHandler {
    change_password: Arc<dyn ChangePassword>,
}

impl PasswordHandler {
    pub(crate) fn new(dependencies: &Dependencies) -> Self {
        Self {
            change_password: Arc::clone(&dependencies.change_password),
        }
    }
}

#[tonic::async_trait]
impl proto::profile_password_service_server::ProfilePasswordService for PasswordHandler {
    async fn change(
        &self,
        request: Request<proto::ProfilePasswordServiceChangeRequest>,
    ) -> Result<Response<proto::ProfilePasswordServiceChangeResponse>, Status> {
        let context = RequestContext::from_request(&request)?.0;
        let request = request.into_inner();
        self.change_password
            .change_password(
                &context,
                ChangePasswordInput {
                    current_password: request.current_password,
                    new_password: request.new_password,
                },
            )
            .await
            .map_err(change_password_error)?;
        Ok(Response::new(
            proto::ProfilePasswordServiceChangeResponse {},
        ))
    }
}
