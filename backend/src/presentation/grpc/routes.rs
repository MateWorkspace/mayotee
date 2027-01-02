use std::{
    convert::Infallible,
    future::Future,
    pin::Pin,
    sync::Arc,
    task::{Context, Poll},
};

use mayotee_proto::mayotee::v1 as proto;
use tonic::{
    body::Body,
    codegen::http::{Request, Response},
    service::Routes,
};
use tower::Service;

use crate::presentation::{Dependencies, grpc::middleware::context};

use super::handler::{
    admin::{
        AdminApiKeyHandler, PermissionHandler, RoleHandler, RolePermissionHandler, UserHandler,
    },
    auth::{PasswordResetHandler, SessionHandler},
    profile::{
        AccountHandler, AvatarHandler, EmailVerificationHandler, OwnApiKeyHandler, PasswordHandler,
    },
    version::VersionHandler,
};

/// Maximum decoded message size. Avatar uploads need the same 6 MiB ceiling as
/// the HTTP multipart body limit.
pub const MAX_MESSAGE_SIZE: usize = 6 * 1024 * 1024;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct GrpcConfig {
    pub max_decoding_message_size: usize,
}

impl Default for GrpcConfig {
    fn default() -> Self {
        Self {
            max_decoding_message_size: MAX_MESSAGE_SIZE,
        }
    }
}

/// The assembled gRPC surface, including authentication and request contexts.
#[derive(Clone)]
pub struct GrpcService {
    routes: Routes,
    dependencies: Arc<Dependencies>,
}

impl GrpcService {
    fn new(routes: Routes, dependencies: Arc<Dependencies>) -> Self {
        Self {
            routes,
            dependencies,
        }
    }
}

pub fn build(dependencies: Arc<Dependencies>, config: GrpcConfig) -> GrpcService {
    let max = config.max_decoding_message_size;
    let mut services = Routes::builder();

    services.add_service(
        proto::version_service_server::VersionServiceServer::new(VersionHandler::new(
            &dependencies,
        ))
        .max_decoding_message_size(max),
    );
    services.add_service(
        proto::auth_session_service_server::AuthSessionServiceServer::new(SessionHandler::new(
            &dependencies,
        ))
        .max_decoding_message_size(max),
    );
    services.add_service(
        proto::auth_password_reset_service_server::AuthPasswordResetServiceServer::new(
            PasswordResetHandler::new(&dependencies),
        )
        .max_decoding_message_size(max),
    );
    services.add_service(
        proto::profile_account_service_server::ProfileAccountServiceServer::new(
            AccountHandler::new(&dependencies),
        )
        .max_decoding_message_size(max),
    );
    services.add_service(
        proto::profile_password_service_server::ProfilePasswordServiceServer::new(
            PasswordHandler::new(&dependencies),
        )
        .max_decoding_message_size(max),
    );
    services.add_service(
        proto::profile_api_key_service_server::ProfileApiKeyServiceServer::new(
            OwnApiKeyHandler::new(&dependencies),
        )
        .max_decoding_message_size(max),
    );
    services.add_service(
        proto::profile_avatar_service_server::ProfileAvatarServiceServer::new(AvatarHandler::new(
            &dependencies,
        ))
        .max_decoding_message_size(max),
    );
    services.add_service(
        proto::profile_email_verification_service_server::ProfileEmailVerificationServiceServer::new(
            EmailVerificationHandler::new(&dependencies),
        )
        .max_decoding_message_size(max),
    );
    services.add_service(
        proto::admin_user_service_server::AdminUserServiceServer::new(UserHandler::new(
            &dependencies,
        ))
        .max_decoding_message_size(max),
    );
    services.add_service(
        proto::admin_role_service_server::AdminRoleServiceServer::new(RoleHandler::new(
            &dependencies,
        ))
        .max_decoding_message_size(max),
    );
    services.add_service(
        proto::admin_role_permission_service_server::AdminRolePermissionServiceServer::new(
            RolePermissionHandler::new(&dependencies),
        )
        .max_decoding_message_size(max),
    );
    services.add_service(
        proto::admin_permission_service_server::AdminPermissionServiceServer::new(
            PermissionHandler::new(&dependencies),
        )
        .max_decoding_message_size(max),
    );
    services.add_service(
        proto::admin_api_key_service_server::AdminApiKeyServiceServer::new(
            AdminApiKeyHandler::new(&dependencies),
        )
        .max_decoding_message_size(max),
    );

    GrpcService::new(services.routes().prepare(), dependencies)
}

impl Service<Request<Body>> for GrpcService {
    type Response = Response<Body>;
    type Error = Infallible;
    type Future = Pin<Box<dyn Future<Output = Result<Self::Response, Self::Error>> + Send>>;

    fn poll_ready(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        Service::<Request<Body>>::poll_ready(&mut self.routes, cx)
    }

    fn call(&mut self, mut request: Request<Body>) -> Self::Future {
        let mut routes = self.routes.clone();
        let dependencies = Arc::clone(&self.dependencies);
        Box::pin(async move {
            match context::authenticate(&dependencies, &mut request).await {
                Ok(()) => {
                    let response = Service::<Request<Body>>::call(&mut routes, request)
                        .await
                        .unwrap_or_else(|error| match error {});
                    Ok(response)
                }
                Err(status) => Ok(status.into_http::<Body>()),
            }
        })
    }
}
