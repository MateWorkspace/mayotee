use std::sync::Arc;

use mayotee_proto::mayotee::v1 as proto;
use tonic::{Request, Response, Status};

use crate::{
    domain::usecases::admin::user::{CreateUser, ListUsers, ManageUser, UpdateUser},
    presentation::{
        Dependencies,
        grpc::{
            handler::admin::user_err::{
                create_user_error, delete_user_error, get_user_error, list_users_error,
                reset_password_error, update_user_error,
            },
            mapper::{common, error, models},
            middleware::context::RequestContext,
        },
    },
};

pub(crate) struct UserHandler {
    manage_user: Arc<dyn ManageUser>,
}

impl UserHandler {
    pub(crate) fn new(dependencies: &Dependencies) -> Self {
        Self {
            manage_user: Arc::clone(&dependencies.manage_user),
        }
    }
}

#[tonic::async_trait]
impl proto::admin_user_service_server::AdminUserService for UserHandler {
    async fn create(
        &self,
        request: Request<proto::AdminUserServiceCreateRequest>,
    ) -> Result<Response<proto::AdminUserServiceCreateResponse>, Status> {
        let context = RequestContext::from_request(&request)?.0;
        let request = request.into_inner();
        let user = self
            .manage_user
            .create_user(
                &context,
                CreateUser {
                    role_id: request.role_id,
                    name: request.name,
                    bio: request.bio,
                    avatar_path: request.avatar_path,
                    is_active: request.is_active.unwrap_or(true),
                    username: request.username,
                    password: request.password,
                    email: request.email,
                },
            )
            .await
            .map_err(create_user_error)?;
        Ok(Response::new(proto::AdminUserServiceCreateResponse {
            user: Some(models::user(user)),
        }))
    }

    async fn update(
        &self,
        request: Request<proto::AdminUserServiceUpdateRequest>,
    ) -> Result<Response<proto::AdminUserServiceUpdateResponse>, Status> {
        let context = RequestContext::from_request(&request)?.0;
        let request = request.into_inner();
        let suspended_until =
            common::parse_timestamp(request.suspended_until.as_ref()).map_err(|_| {
                error::bad_request(
                    "SUSPENDED_UNTIL_INVALID",
                    "The suspended_until must be an RFC 3339 timestamp.",
                )
            })?;
        let user = self
            .manage_user
            .update_user(
                &context,
                UpdateUser {
                    id: request.id,
                    role_id: request.role_id,
                    name: request.name,
                    bio: request.bio,
                    avatar_path: request.avatar_path,
                    clear_avatar_path: request.clear_avatar_path,
                    is_active: request.is_active,
                    suspended_until,
                    clear_suspended_until: request.clear_suspended_until,
                },
            )
            .await
            .map_err(update_user_error)?;
        Ok(Response::new(proto::AdminUserServiceUpdateResponse {
            user: Some(models::user(user)),
        }))
    }

    async fn delete(
        &self,
        request: Request<proto::AdminUserServiceDeleteRequest>,
    ) -> Result<Response<proto::AdminUserServiceDeleteResponse>, Status> {
        let context = RequestContext::from_request(&request)?.0;
        let request = request.into_inner();
        self.manage_user
            .delete_user(&context, request.id)
            .await
            .map_err(delete_user_error)?;
        Ok(Response::new(proto::AdminUserServiceDeleteResponse {}))
    }

    async fn reset_password(
        &self,
        request: Request<proto::AdminUserServiceResetPasswordRequest>,
    ) -> Result<Response<proto::AdminUserServiceResetPasswordResponse>, Status> {
        let context = RequestContext::from_request(&request)?.0;
        let request = request.into_inner();
        self.manage_user
            .reset_password(&context, request.id, request.new_password)
            .await
            .map_err(reset_password_error)?;
        Ok(Response::new(
            proto::AdminUserServiceResetPasswordResponse {},
        ))
    }

    async fn list(
        &self,
        request: Request<proto::AdminUserServiceListRequest>,
    ) -> Result<Response<proto::AdminUserServiceListResponse>, Status> {
        let context = RequestContext::from_request(&request)?.0;
        let request = request.into_inner();
        let page = common::page(request.page.as_ref());
        let result = self
            .manage_user
            .list_users(
                &context,
                ListUsers {
                    role_id: request.role_id,
                    is_active: request.is_active,
                    search: request
                        .search
                        .map(|value| value.trim().to_owned())
                        .filter(|value| !value.is_empty()),
                    page,
                },
            )
            .await
            .map_err(list_users_error)?;
        Ok(Response::new(proto::AdminUserServiceListResponse {
            data: result.items.into_iter().map(models::user_view).collect(),
            page: Some(common::page_response(page, result.total)),
        }))
    }

    async fn get(
        &self,
        request: Request<proto::AdminUserServiceGetRequest>,
    ) -> Result<Response<proto::AdminUserServiceGetResponse>, Status> {
        let context = RequestContext::from_request(&request)?.0;
        let request = request.into_inner();
        let user = self
            .manage_user
            .get_user(&context, request.id)
            .await
            .map_err(get_user_error)?;
        Ok(Response::new(proto::AdminUserServiceGetResponse {
            user: Some(models::user_view(user)),
        }))
    }
}
