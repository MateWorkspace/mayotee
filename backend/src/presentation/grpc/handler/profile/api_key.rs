use std::sync::Arc;

use mayotee_proto::mayotee::v1 as proto;
use tonic::{Request, Response, Status};

use crate::{
    domain::usecases::{
        PageSlice,
        profile::api_key::{CreateOwnApiKey, ManageOwnApiKey},
    },
    presentation::{
        Dependencies,
        grpc::{
            handler::profile::api_key_err::{
                own_create_error, own_delete_error, own_list_error, own_rotate_error,
                own_set_active_error,
            },
            mapper::{common, models},
            middleware::context::RequestContext,
        },
    },
};

pub(crate) struct OwnApiKeyHandler {
    manage_own_api_key: Arc<dyn ManageOwnApiKey>,
}

impl OwnApiKeyHandler {
    pub(crate) fn new(dependencies: &Dependencies) -> Self {
        Self {
            manage_own_api_key: Arc::clone(&dependencies.manage_own_api_key),
        }
    }

    fn list_response(
        page: crate::domain::usecases::Page,
        result: PageSlice<crate::domain::models::entity::ApiKey>,
    ) -> proto::ProfileApiKeyServiceListResponse {
        proto::ProfileApiKeyServiceListResponse {
            data: result.items.into_iter().map(models::api_key).collect(),
            page: Some(common::page_response(page, result.total)),
        }
    }
}

#[tonic::async_trait]
impl proto::profile_api_key_service_server::ProfileApiKeyService for OwnApiKeyHandler {
    async fn list(
        &self,
        request: Request<proto::ProfileApiKeyServiceListRequest>,
    ) -> Result<Response<proto::ProfileApiKeyServiceListResponse>, Status> {
        let context = RequestContext::from_request(&request)?.0;
        let request = request.into_inner();
        let page = common::page(request.page.as_ref());
        let result = self
            .manage_own_api_key
            .list_own_api_keys(&context, page)
            .await
            .map_err(own_list_error)?;
        Ok(Response::new(Self::list_response(page, result)))
    }

    async fn create(
        &self,
        request: Request<proto::ProfileApiKeyServiceCreateRequest>,
    ) -> Result<Response<proto::ProfileApiKeyServiceCreateResponse>, Status> {
        let context = RequestContext::from_request(&request)?.0;
        let request = request.into_inner();
        let issued = self
            .manage_own_api_key
            .create_own_api_key(
                &context,
                CreateOwnApiKey {
                    name: request.name,
                    description: request.description,
                },
            )
            .await
            .map_err(own_create_error)?;
        Ok(Response::new(proto::ProfileApiKeyServiceCreateResponse {
            issued: Some(models::issued_api_key(issued)),
        }))
    }

    async fn rotate(
        &self,
        request: Request<proto::ProfileApiKeyServiceRotateRequest>,
    ) -> Result<Response<proto::ProfileApiKeyServiceRotateResponse>, Status> {
        let context = RequestContext::from_request(&request)?.0;
        let request = request.into_inner();
        let issued = self
            .manage_own_api_key
            .rotate_own_api_key(&context, request.id)
            .await
            .map_err(own_rotate_error)?;
        Ok(Response::new(proto::ProfileApiKeyServiceRotateResponse {
            issued: Some(models::issued_api_key(issued)),
        }))
    }

    async fn set_active(
        &self,
        request: Request<proto::ProfileApiKeyServiceSetActiveRequest>,
    ) -> Result<Response<proto::ProfileApiKeyServiceSetActiveResponse>, Status> {
        let context = RequestContext::from_request(&request)?.0;
        let request = request.into_inner();
        let key = self
            .manage_own_api_key
            .set_own_api_key_active(&context, request.id, request.is_active)
            .await
            .map_err(own_set_active_error)?;
        Ok(Response::new(
            proto::ProfileApiKeyServiceSetActiveResponse {
                api_key: Some(models::api_key(key)),
            },
        ))
    }

    async fn delete(
        &self,
        request: Request<proto::ProfileApiKeyServiceDeleteRequest>,
    ) -> Result<Response<proto::ProfileApiKeyServiceDeleteResponse>, Status> {
        let context = RequestContext::from_request(&request)?.0;
        let request = request.into_inner();
        self.manage_own_api_key
            .delete_own_api_key(&context, request.id)
            .await
            .map_err(own_delete_error)?;
        Ok(Response::new(proto::ProfileApiKeyServiceDeleteResponse {}))
    }
}
