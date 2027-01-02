use std::sync::Arc;

use mayotee_proto::mayotee::v1 as proto;
use tonic::{Request, Response, Status};

use crate::{
    domain::usecases::admin::role_permission::{GrantPermission, ManageRolePermission},
    presentation::{
        Dependencies,
        grpc::{
            handler::admin::role_permission_err::{
                get_role_permissions_error, grant_permission_error, revoke_permission_error,
            },
            middleware::context::RequestContext,
        },
    },
};

pub(crate) struct RolePermissionHandler {
    manage_role_permission: Arc<dyn ManageRolePermission>,
}

impl RolePermissionHandler {
    pub(crate) fn new(dependencies: &Dependencies) -> Self {
        Self {
            manage_role_permission: Arc::clone(&dependencies.manage_role_permission),
        }
    }
}

#[tonic::async_trait]
impl proto::admin_role_permission_service_server::AdminRolePermissionService
    for RolePermissionHandler
{
    async fn get(
        &self,
        request: Request<proto::AdminRolePermissionServiceGetRequest>,
    ) -> Result<Response<proto::AdminRolePermissionServiceGetResponse>, Status> {
        let context = RequestContext::from_request(&request)?.0;
        let request = request.into_inner();
        let permissions = self
            .manage_role_permission
            .get_role_permissions(&context, request.role_id)
            .await
            .map_err(get_role_permissions_error)?;
        Ok(Response::new(
            proto::AdminRolePermissionServiceGetResponse { permissions },
        ))
    }

    async fn grant(
        &self,
        request: Request<proto::AdminRolePermissionServiceGrantRequest>,
    ) -> Result<Response<proto::AdminRolePermissionServiceGrantResponse>, Status> {
        let context = RequestContext::from_request(&request)?.0;
        let request = request.into_inner();
        self.manage_role_permission
            .grant_permission(
                &context,
                GrantPermission {
                    role_id: request.role_id,
                    permission_id: request.permission_id,
                },
            )
            .await
            .map_err(grant_permission_error)?;
        Ok(Response::new(
            proto::AdminRolePermissionServiceGrantResponse {},
        ))
    }

    async fn revoke(
        &self,
        request: Request<proto::AdminRolePermissionServiceRevokeRequest>,
    ) -> Result<Response<proto::AdminRolePermissionServiceRevokeResponse>, Status> {
        let context = RequestContext::from_request(&request)?.0;
        let request = request.into_inner();
        self.manage_role_permission
            .revoke_permission(
                &context,
                GrantPermission {
                    role_id: request.role_id,
                    permission_id: request.permission_id,
                },
            )
            .await
            .map_err(revoke_permission_error)?;
        Ok(Response::new(
            proto::AdminRolePermissionServiceRevokeResponse {},
        ))
    }
}
