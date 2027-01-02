use mayotee_proto::mayotee::v1 as proto;
use prost::Message;
use tokio::sync::oneshot;
use tokio_stream::wrappers::TcpListenerStream;
use tonic::{
    Code, Request, Status,
    metadata::MetadataValue,
    transport::{Channel, Endpoint},
};

use backend::presentation::grpc::GrpcService;

pub struct GrpcClient {
    pub version: proto::version_service_client::VersionServiceClient<Channel>,
    pub session: proto::auth_session_service_client::AuthSessionServiceClient<Channel>,
    pub password_reset:
        proto::auth_password_reset_service_client::AuthPasswordResetServiceClient<Channel>,
    pub account: proto::profile_account_service_client::ProfileAccountServiceClient<Channel>,
    pub password: proto::profile_password_service_client::ProfilePasswordServiceClient<Channel>,
    pub own_api_key: proto::profile_api_key_service_client::ProfileApiKeyServiceClient<Channel>,
    pub avatar: proto::profile_avatar_service_client::ProfileAvatarServiceClient<Channel>,
    pub email_verify:
        proto::profile_email_verification_service_client::ProfileEmailVerificationServiceClient<
            Channel,
        >,
    pub admin_user: proto::admin_user_service_client::AdminUserServiceClient<Channel>,
    pub admin_role: proto::admin_role_service_client::AdminRoleServiceClient<Channel>,
    pub admin_role_permission:
        proto::admin_role_permission_service_client::AdminRolePermissionServiceClient<Channel>,
    pub admin_permission:
        proto::admin_permission_service_client::AdminPermissionServiceClient<Channel>,
    pub admin_api_key: proto::admin_api_key_service_client::AdminApiKeyServiceClient<Channel>,
    _shutdown: Option<oneshot::Sender<()>>,
}

pub async fn start(service: GrpcService) -> GrpcClient {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("could not bind integration gRPC listener");
    let addr = listener.local_addr().expect("no gRPC local address");
    let (shutdown, receiver) = oneshot::channel();
    tokio::spawn(async move {
        tonic::transport::Server::builder()
            .serve_with_incoming_shutdown(service, TcpListenerStream::new(listener), async move {
                let _ = receiver.await;
            })
            .await
            .expect("integration gRPC server failed");
    });

    let channel = Endpoint::from_shared(format!("http://{addr}"))
        .unwrap()
        .connect()
        .await
        .expect("could not connect to integration gRPC server");

    GrpcClient {
        version: proto::version_service_client::VersionServiceClient::new(channel.clone()),
        session: proto::auth_session_service_client::AuthSessionServiceClient::new(
            channel.clone(),
        ),
        password_reset:
            proto::auth_password_reset_service_client::AuthPasswordResetServiceClient::new(
                channel.clone(),
            ),
        account: proto::profile_account_service_client::ProfileAccountServiceClient::new(
            channel.clone(),
        ),
        password: proto::profile_password_service_client::ProfilePasswordServiceClient::new(
            channel.clone(),
        ),
        own_api_key: proto::profile_api_key_service_client::ProfileApiKeyServiceClient::new(
            channel.clone(),
        ),
        avatar: proto::profile_avatar_service_client::ProfileAvatarServiceClient::new(
            channel.clone(),
        ),
        email_verify: proto::profile_email_verification_service_client::ProfileEmailVerificationServiceClient::new(
            channel.clone(),
        ),
        admin_user: proto::admin_user_service_client::AdminUserServiceClient::new(
            channel.clone(),
        ),
        admin_role: proto::admin_role_service_client::AdminRoleServiceClient::new(
            channel.clone(),
        ),
        admin_role_permission:
            proto::admin_role_permission_service_client::AdminRolePermissionServiceClient::new(
                channel.clone(),
            ),
        admin_permission:
            proto::admin_permission_service_client::AdminPermissionServiceClient::new(
                channel.clone(),
            ),
        admin_api_key: proto::admin_api_key_service_client::AdminApiKeyServiceClient::new(
            channel,
        ),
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

pub fn api_key_request<T>(value: T, key: &str) -> Request<T> {
    let mut request = Request::new(value);
    request
        .metadata_mut()
        .insert("x-api-key", MetadataValue::try_from(key).unwrap());
    request
}

pub fn change_metadata<T>(request: &mut Request<T>, key: &'static str, value: &str) {
    request.metadata_mut().insert(
        key,
        MetadataValue::try_from(value).expect("metadata value is ASCII"),
    );
}

pub fn error_detail(status: &Status) -> proto::Error {
    proto::Error::decode(status.details()).unwrap_or_default()
}

pub fn assert_status(status: &Status, code: Code, error_code: &str) {
    assert_eq!(status.code(), code, "unexpected status: {status:?}");
    assert_eq!(error_detail(status).code, error_code);
}
