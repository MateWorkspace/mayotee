use std::sync::Arc;

use mayotee_proto::mayotee::v1 as proto;
use tonic::{Request, Response, Status};

use crate::{
    domain::usecases::admin::api_key::{
        CreateApiKey, ListApiKeys, ListUserApiKeys, ManageApiKey, SetApiKeyActive,
    },
    presentation::{
        Dependencies,
        grpc::{
            handler::admin::api_key_err::{
                create_error, delete_error, list_error, list_user_error, rotate_error,
                set_active_error,
            },
            mapper::{common, models},
            middleware::context::RequestContext,
        },
    },
};

pub(crate) struct AdminApiKeyHandler {
    manage_api_key: Arc<dyn ManageApiKey>,
}

impl AdminApiKeyHandler {
    pub(crate) fn new(dependencies: &Dependencies) -> Self {
        Self {
            manage_api_key: Arc::clone(&dependencies.manage_api_key),
        }
    }
}

#[tonic::async_trait]
impl proto::admin_api_key_service_server::AdminApiKeyService for AdminApiKeyHandler {
    async fn list(
        &self,
        request: Request<proto::AdminApiKeyServiceListRequest>,
    ) -> Result<Response<proto::AdminApiKeyServiceListResponse>, Status> {
        let context = RequestContext::from_request(&request)?.0;
        let request = request.into_inner();
        let page = common::page(request.page.as_ref());
        let result = self
            .manage_api_key
            .list_api_keys(
                &context,
                ListApiKeys {
                    name_contains: request
                        .name_contains
                        .map(|value| value.trim().to_owned())
                        .filter(|value| !value.is_empty()),
                    page,
                },
            )
            .await
            .map_err(list_error)?;
        Ok(Response::new(proto::AdminApiKeyServiceListResponse {
            data: result.items.into_iter().map(models::api_key).collect(),
            page: Some(common::page_response(page, result.total)),
        }))
    }

    async fn list_by_user(
        &self,
        request: Request<proto::AdminApiKeyServiceListByUserRequest>,
    ) -> Result<Response<proto::AdminApiKeyServiceListByUserResponse>, Status> {
        let context = RequestContext::from_request(&request)?.0;
        let request = request.into_inner();
        let page = common::page(request.page.as_ref());
        let result = self
            .manage_api_key
            .list_user_api_keys(
                &context,
                ListUserApiKeys {
                    user_id: request.user_id,
                    page,
                },
            )
            .await
            .map_err(list_user_error)?;
        Ok(Response::new(proto::AdminApiKeyServiceListByUserResponse {
            data: result.items.into_iter().map(models::api_key).collect(),
            page: Some(common::page_response(page, result.total)),
        }))
    }

    async fn create(
        &self,
        request: Request<proto::AdminApiKeyServiceCreateRequest>,
    ) -> Result<Response<proto::AdminApiKeyServiceCreateResponse>, Status> {
        let context = RequestContext::from_request(&request)?.0;
        let request = request.into_inner();
        let issued = self
            .manage_api_key
            .create_api_key(
                &context,
                CreateApiKey {
                    user_id: request.user_id,
                    name: request.name,
                    description: request.description,
                },
            )
            .await
            .map_err(create_error)?;
        Ok(Response::new(proto::AdminApiKeyServiceCreateResponse {
            issued: Some(models::issued_api_key(issued)),
        }))
    }

    async fn rotate(
        &self,
        request: Request<proto::AdminApiKeyServiceRotateRequest>,
    ) -> Result<Response<proto::AdminApiKeyServiceRotateResponse>, Status> {
        let context = RequestContext::from_request(&request)?.0;
        let request = request.into_inner();
        let issued = self
            .manage_api_key
            .rotate_api_key(&context, request.id)
            .await
            .map_err(rotate_error)?;
        Ok(Response::new(proto::AdminApiKeyServiceRotateResponse {
            issued: Some(models::issued_api_key(issued)),
        }))
    }

    async fn set_active(
        &self,
        request: Request<proto::AdminApiKeyServiceSetActiveRequest>,
    ) -> Result<Response<proto::AdminApiKeyServiceSetActiveResponse>, Status> {
        let context = RequestContext::from_request(&request)?.0;
        let request = request.into_inner();
        let key = self
            .manage_api_key
            .set_api_key_active(
                &context,
                SetApiKeyActive {
                    id: request.id,
                    is_active: request.is_active,
                },
            )
            .await
            .map_err(set_active_error)?;
        Ok(Response::new(proto::AdminApiKeyServiceSetActiveResponse {
            api_key: Some(models::api_key(key)),
        }))
    }

    async fn delete(
        &self,
        request: Request<proto::AdminApiKeyServiceDeleteRequest>,
    ) -> Result<Response<proto::AdminApiKeyServiceDeleteResponse>, Status> {
        let context = RequestContext::from_request(&request)?.0;
        let request = request.into_inner();
        self.manage_api_key
            .delete_api_key(&context, request.id)
            .await
            .map_err(delete_error)?;
        Ok(Response::new(proto::AdminApiKeyServiceDeleteResponse {}))
    }
}
