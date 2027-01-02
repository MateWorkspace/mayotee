use std::sync::Arc;

use mayotee_proto::mayotee::v1 as proto;
use tonic::{Request, Response, Status};

use crate::{
    domain::usecases::admin::permission::{ListPermissions, ManagePermission},
    presentation::{
        Dependencies,
        grpc::{
            handler::admin::permission_err::{
                list_grouped_permissions_error, list_permissions_error,
            },
            mapper::{common, models},
            middleware::context::RequestContext,
        },
    },
};

pub(crate) struct PermissionHandler {
    manage_permission: Arc<dyn ManagePermission>,
}

impl PermissionHandler {
    pub(crate) fn new(dependencies: &Dependencies) -> Self {
        Self {
            manage_permission: Arc::clone(&dependencies.manage_permission),
        }
    }
}

#[tonic::async_trait]
impl proto::admin_permission_service_server::AdminPermissionService for PermissionHandler {
    async fn list(
        &self,
        request: Request<proto::AdminPermissionServiceListRequest>,
    ) -> Result<Response<proto::AdminPermissionServiceListResponse>, Status> {
        let context = RequestContext::from_request(&request)?.0;
        let request = request.into_inner();
        let page = common::page(request.page.as_ref());
        let result = self
            .manage_permission
            .list_permissions(
                &context,
                ListPermissions {
                    name_contains: request.name_contains,
                    page,
                },
            )
            .await
            .map_err(list_permissions_error)?;
        Ok(Response::new(proto::AdminPermissionServiceListResponse {
            data: result.items.into_iter().map(models::permission).collect(),
            page: Some(common::page_response(page, result.total)),
        }))
    }

    async fn list_grouped(
        &self,
        request: Request<proto::AdminPermissionServiceListGroupedRequest>,
    ) -> Result<Response<proto::AdminPermissionServiceListGroupedResponse>, Status> {
        let context = RequestContext::from_request(&request)?.0;
        let groups = self
            .manage_permission
            .list_grouped_permissions(&context)
            .await
            .map_err(list_grouped_permissions_error)?;
        Ok(Response::new(
            proto::AdminPermissionServiceListGroupedResponse {
                data: groups.into_iter().map(models::permission_group).collect(),
            },
        ))
    }
}
