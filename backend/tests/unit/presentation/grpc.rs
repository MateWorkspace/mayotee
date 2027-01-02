use mayotee_proto::mayotee::v1 as proto;
use tonic::{Code, Request};

use crate::mock::support::grpc::{GrpcHarness, bearer_request, error_code, serve};
use backend::presentation::grpc::{GrpcConfig, MAX_MESSAGE_SIZE};

#[test]
fn grpc_config_uses_the_http_body_limit_for_decoded_messages() {
    let config = GrpcConfig::default();
    assert_eq!(config.max_decoding_message_size, MAX_MESSAGE_SIZE);
    assert_eq!(MAX_MESSAGE_SIZE, 6 * 1024 * 1024);
}

#[tokio::test]
async fn grpc_protected_routes_require_and_hydrate_a_credential() {
    let harness = GrpcHarness::new();
    let mut client = serve(harness.service.clone()).await;

    let version = client
        .version
        .get(Request::new(proto::VersionServiceGetRequest {}))
        .await
        .unwrap()
        .into_inner();
    assert_eq!(version.name, "backend");

    let missing = client
        .session
        .who_am_i(Request::new(proto::AuthSessionServiceWhoAmIRequest {}))
        .await
        .unwrap_err();
    assert_eq!(missing.code(), Code::Unauthenticated);
    assert_eq!(error_code(&missing), "AUTHORIZATION_REQUIRED");
    assert!(harness.session.calls().is_empty());

    harness.allow_bearer_with_all_permissions();
    let snapshot = client
        .session
        .who_am_i(bearer_request(
            proto::AuthSessionServiceWhoAmIRequest {},
            "admin-token",
        ))
        .await
        .unwrap()
        .into_inner()
        .snapshot
        .unwrap();
    assert_eq!(snapshot.user.unwrap().id, 10);
    assert!(
        snapshot
            .permissions
            .iter()
            .any(|permission| permission == "user:list")
    );
    assert_eq!(
        harness.session.calls(),
        vec!["validate_access:admin-token", "whoami", "whoami"]
    );
    assert_eq!(
        harness.context.calls(),
        vec!["open", "system", "authenticated:10", "authenticated:10"]
    );
}
