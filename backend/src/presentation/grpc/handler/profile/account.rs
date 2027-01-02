use std::sync::Arc;

use mayotee_proto::mayotee::v1 as proto;
use tonic::{Request, Response, Status};

use crate::{
    domain::usecases::profile::account::{ManageAccount, UpdateAccount},
    presentation::{
        Dependencies,
        grpc::{
            handler::profile::account_err::{get_account_error, update_account_error},
            mapper::models,
            middleware::context::RequestContext,
        },
    },
};

pub(crate) struct AccountHandler {
    manage_account: Arc<dyn ManageAccount>,
}

impl AccountHandler {
    pub(crate) fn new(dependencies: &Dependencies) -> Self {
        Self {
            manage_account: Arc::clone(&dependencies.manage_account),
        }
    }
}

#[tonic::async_trait]
impl proto::profile_account_service_server::ProfileAccountService for AccountHandler {
    async fn get(
        &self,
        request: Request<proto::ProfileAccountServiceGetRequest>,
    ) -> Result<Response<proto::ProfileAccountServiceGetResponse>, Status> {
        let context = RequestContext::from_request(&request)?.0;
        let detail = self
            .manage_account
            .get_account(&context)
            .await
            .map_err(get_account_error)?;
        Ok(Response::new(proto::ProfileAccountServiceGetResponse {
            account: Some(models::account(detail)),
        }))
    }

    async fn update(
        &self,
        request: Request<proto::ProfileAccountServiceUpdateRequest>,
    ) -> Result<Response<proto::ProfileAccountServiceUpdateResponse>, Status> {
        let context = RequestContext::from_request(&request)?.0;
        let request = request.into_inner();
        let detail = self
            .manage_account
            .update_account(
                &context,
                UpdateAccount {
                    name: request.name,
                    bio: request.bio,
                    username: request.username,
                    email: request.email,
                    clear_email: request.clear_email,
                },
            )
            .await
            .map_err(update_account_error)?;
        Ok(Response::new(proto::ProfileAccountServiceUpdateResponse {
            account: Some(models::account(detail)),
        }))
    }
}
