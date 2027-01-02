use std::sync::Arc;

use mayotee_proto::mayotee::v1 as proto;
use tonic::{Request, Response, Status};

use crate::{
    domain::usecases::admin::role::{CreateRole, ListRoles, ManageRole, UpdateRole},
    presentation::{
        Dependencies,
        grpc::{
            handler::admin::role_err::{
                create_role_error, delete_role_error, list_roles_error, update_role_error,
            },
            mapper::{common, models},
            middleware::context::RequestContext,
        },
    },
};

pub(crate) struct RoleHandler {
    manage_role: Arc<dyn ManageRole>,
}

impl RoleHandler {
    pub(crate) fn new(dependencies: &Dependencies) -> Self {
        Self {
            manage_role: Arc::clone(&dependencies.manage_role),
        }
    }
}

#[tonic::async_trait]
impl proto::admin_role_service_server::AdminRoleService for RoleHandler {
    async fn create(
        &self,
        request: Request<proto::AdminRoleServiceCreateRequest>,
    ) -> Result<Response<proto::AdminRoleServiceCreateResponse>, Status> {
        let context = RequestContext::from_request(&request)?.0;
        let request = request.into_inner();
        let role = self
            .manage_role
            .create_role(
                &context,
                CreateRole {
                    slug: request.slug,
                    name: request.name,
                    description: request.description,
                    is_default: request.is_default,
                },
            )
            .await
            .map_err(create_role_error)?;
        Ok(Response::new(proto::AdminRoleServiceCreateResponse {
            role: Some(models::role(role)),
        }))
    }

    async fn update(
        &self,
        request: Request<proto::AdminRoleServiceUpdateRequest>,
    ) -> Result<Response<proto::AdminRoleServiceUpdateResponse>, Status> {
        let context = RequestContext::from_request(&request)?.0;
        let request = request.into_inner();
        let role = self
            .manage_role
            .update_role(
                &context,
                UpdateRole {
                    id: request.id,
                    name: request.name,
                    description: request.description,
                    is_default: request.is_default,
                },
            )
            .await
            .map_err(update_role_error)?;
        Ok(Response::new(proto::AdminRoleServiceUpdateResponse {
            role: Some(models::role(role)),
        }))
    }

    async fn delete(
        &self,
        request: Request<proto::AdminRoleServiceDeleteRequest>,
    ) -> Result<Response<proto::AdminRoleServiceDeleteResponse>, Status> {
        let context = RequestContext::from_request(&request)?.0;
        let request = request.into_inner();
        self.manage_role
            .delete_role(&context, request.id)
            .await
            .map_err(delete_role_error)?;
        Ok(Response::new(proto::AdminRoleServiceDeleteResponse {}))
    }

    async fn list(
        &self,
        request: Request<proto::AdminRoleServiceListRequest>,
    ) -> Result<Response<proto::AdminRoleServiceListResponse>, Status> {
        let context = RequestContext::from_request(&request)?.0;
        let request = request.into_inner();
        let page = common::page(request.page.as_ref());
        let result = self
            .manage_role
            .list_roles(
                &context,
                ListRoles {
                    is_default: request.is_default,
                    name_contains: request.name_contains,
                    page,
                },
            )
            .await
            .map_err(list_roles_error)?;
        Ok(Response::new(proto::AdminRoleServiceListResponse {
            data: result.items.into_iter().map(models::role).collect(),
            page: Some(common::page_response(page, result.total)),
        }))
    }
}
