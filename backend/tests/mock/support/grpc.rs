use std::sync::Arc;

use backend::{
    domain::{
        models::{AppInfo, Permission},
        usecases::auth::{SessionSnapshot, SessionTokens, SessionUser},
    },
    presentation::{
        Dependencies,
        grpc::{GrpcConfig, GrpcService, build},
    },
};
use mayotee_proto::mayotee::v1 as proto;
use prost::Message as _;
use tokio::sync::oneshot;
use tokio_stream::wrappers::TcpListenerStream;
use tonic::{
    Request, Response, Status,
    metadata::MetadataValue,
    transport::{Channel, Endpoint},
};

use crate::mock::application::{
    admin::{
        api_key::MockManageApiKey, permission::MockManagePermission, role::MockManageRole,
        role_permission::MockManageRolePermission, user::MockManageUser,
    },
    auth::{api_key::MockApiKeyAuth, password_reset::MockPasswordReset, session::MockSession},
    misc::app_context::MockCreateAppContext,
    profile::{
        account::MockManageAccount, api_key::MockManageOwnApiKey, avatar::MockManageAvatar,
        email_verify::MockManageEmailVerification, password::MockChangePassword,
    },
};

use super::fixtures::{all_permissions_context, claims};

#[derive(Clone)]
pub struct GrpcHarness {
    pub service: GrpcService,
    pub context: MockCreateAppContext,
    pub session: MockSession,
    pub api_key_auth: MockApiKeyAuth,
    pub manage_api_key: MockManageApiKey,
    pub manage_role: MockManageRole,
    pub manage_role_permission: MockManageRolePermission,
    pub manage_permission: MockManagePermission,
    pub manage_user: MockManageUser,
    pub manage_account: MockManageAccount,
    pub change_password: MockChangePassword,
    pub manage_avatar: MockManageAvatar,
    pub manage_own_api_key: MockManageOwnApiKey,
    pub manage_email_verification: MockManageEmailVerification,
    pub password_reset: MockPasswordReset,
}

impl GrpcHarness {
    pub fn new() -> Self {
        let context = MockCreateAppContext::new();
        let session = MockSession::new();
        let api_key_auth = MockApiKeyAuth::new();
        let manage_api_key = MockManageApiKey::new();
        let manage_role = MockManageRole::new();
        let manage_role_permission = MockManageRolePermission::new();
        let manage_permission = MockManagePermission::new();
        let manage_user = MockManageUser::new();
        let manage_account = MockManageAccount::new();
        let change_password = MockChangePassword::new();
        let manage_avatar = MockManageAvatar::new();
        let manage_own_api_key = MockManageOwnApiKey::new();
        let manage_email_verification = MockManageEmailVerification::new();
        let password_reset = MockPasswordReset::new();
        let service = build(
            Arc::new(Dependencies {
                app_info: AppInfo {
                    name: "backend",
                    version: "0.1.0",
                },
                create_app_context: Arc::new(context.clone()),
                session: Arc::new(session.clone()),
                password_reset: Arc::new(password_reset.clone()),
                validate_api_key: Arc::new(api_key_auth.clone()),
                manage_api_key: Arc::new(manage_api_key.clone()),
                manage_role: Arc::new(manage_role.clone()),
                manage_role_permission: Arc::new(manage_role_permission.clone()),
                manage_permission: Arc::new(manage_permission.clone()),
                manage_user: Arc::new(manage_user.clone()),
                manage_account: Arc::new(manage_account.clone()),
                change_password: Arc::new(change_password.clone()),
                manage_avatar: Arc::new(manage_avatar.clone()),
                manage_own_api_key: Arc::new(manage_own_api_key.clone()),
                manage_email_verification: Arc::new(manage_email_verification.clone()),
            }),
            GrpcConfig::default(),
        );
        Self {
            service,
            context,
            session,
            api_key_auth,
            manage_api_key,
            manage_role,
            manage_role_permission,
            manage_permission,
            manage_user,
            manage_account,
            change_password,
            manage_avatar,
            manage_own_api_key,
            manage_email_verification,
            password_reset,
        }
    }

    pub fn allow_bearer(&self, permissions: Vec<Permission>) {
        self.session.validate_access_result(Ok(claims(10, 20)));
        let snapshot = SessionSnapshot {
            user: SessionUser {
                id: 10,
                name: "Ada".into(),
                role_id: 20,
                role_name: "Administrator".into(),
                username: Some("ada".into()),
                email: Some("ada@example.test".into()),
            },
            permissions,
        };
        // Middleware hydrates permissions through whoami, and `/auth/me` then
        // resolves the caller snapshot again inside the handler.
        self.session.whoami_result(Ok(snapshot.clone()));
        self.session.whoami_result(Ok(snapshot));
    }

    pub fn allow_bearer_with_all_permissions(&self) {
        self.allow_bearer(all_permissions_context().permissions);
    }
}

impl Default for GrpcHarness {
    fn default() -> Self {
        Self::new()
    }
}

pub struct GrpcTestClient {
    pub version: proto::version_service_client::VersionServiceClient<Channel>,
    pub session: proto::auth_session_service_client::AuthSessionServiceClient<Channel>,
    _shutdown: Option<oneshot::Sender<()>>,
}

pub async fn serve(service: GrpcService) -> GrpcTestClient {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("could not bind unit gRPC listener");
    let addr = listener.local_addr().expect("no local gRPC address");
    let (shutdown, receiver) = oneshot::channel();
    tokio::spawn(async move {
        tonic::transport::Server::builder()
            .serve_with_incoming_shutdown(service, TcpListenerStream::new(listener), async move {
                let _ = receiver.await;
            })
            .await
            .expect("unit gRPC server failed");
    });
    let channel = Endpoint::from_shared(format!("http://{addr}"))
        .unwrap()
        .connect()
        .await
        .expect("could not connect to unit gRPC server");
    GrpcTestClient {
        version: proto::version_service_client::VersionServiceClient::new(channel.clone()),
        session: proto::auth_session_service_client::AuthSessionServiceClient::new(channel),
        _shutdown: Some(shutdown),
    }
}

pub fn bearer_request<T>(value: T, token: &str) -> Request<T> {
    let mut request = Request::new(value);
    request.metadata_mut().insert(
        "authorization",
        MetadataValue::try_from(format!("Bearer {token}")).unwrap(),
    );
    request
}

pub fn error_code(status: &Status) -> String {
    proto::Error::decode(status.details())
        .map(|error| error.code)
        .unwrap_or_default()
}
