use mayotee_proto::mayotee::v1 as proto;
use tonic::{Code, Request};

use crate::support::{fixtures, grpc, http, runtime};

#[tokio::test]
async fn grpc_public_and_protected_auth_flow_matches_http_semantics() {
    let context = runtime::begin().await;
    let admin = fixtures::seed_admin(&context.pool).await;
    let mut client = grpc::start(context.grpc.clone()).await;

    let version = client
        .version
        .get(Request::new(proto::VersionServiceGetRequest {}))
        .await
        .unwrap()
        .into_inner();
    assert_eq!(version.name, "backend");
    assert!(!version.version.is_empty());

    let signed_in = client
        .session
        .sign_in(Request::new(proto::AuthSessionServiceSignInRequest {
            username: admin.username.clone(),
            password: admin.password.clone(),
        }))
        .await
        .unwrap()
        .into_inner()
        .tokens
        .expect("sign-in should return tokens");
    assert_eq!(signed_in.user.as_ref().unwrap().id, admin.user_id);
    assert!(signed_in.permissions.iter().any(|slug| slug == "user:list"));

    let me = client
        .session
        .who_am_i(grpc::bearer_request(
            proto::AuthSessionServiceWhoAmIRequest {},
            &signed_in.access_token,
        ))
        .await
        .unwrap()
        .into_inner()
        .snapshot
        .unwrap();
    assert_eq!(me.user.unwrap().id, admin.user_id);
    assert!(me.permissions.iter().any(|slug| slug == "user:list"));

    let refreshed = client
        .session
        .refresh(Request::new(proto::AuthSessionServiceRefreshRequest {
            refresh_token: signed_in.refresh_token.clone(),
        }))
        .await
        .unwrap()
        .into_inner()
        .tokens
        .unwrap();
    assert_eq!(refreshed.user.unwrap().id, admin.user_id);

    let missing = client
        .session
        .who_am_i(Request::new(proto::AuthSessionServiceWhoAmIRequest {}))
        .await
        .unwrap_err();
    grpc::assert_status(&missing, Code::Unauthenticated, "AUTHORIZATION_REQUIRED");

    let mut invalid_request = Request::new(proto::AuthSessionServiceWhoAmIRequest {});
    grpc::change_metadata(&mut invalid_request, "authorization", "Token abc");
    let invalid_scheme = client.session.who_am_i(invalid_request).await.unwrap_err();
    grpc::assert_status(
        &invalid_scheme,
        Code::Unauthenticated,
        "AUTHORIZATION_INVALID",
    );

    let mut bad_request_id = grpc::bearer_request(
        proto::AuthSessionServiceWhoAmIRequest {},
        &signed_in.access_token,
    );
    grpc::change_metadata(&mut bad_request_id, "x-request-id", "not-a-uuid");
    let bad_id = client.session.who_am_i(bad_request_id).await.unwrap_err();
    grpc::assert_status(&bad_id, Code::InvalidArgument, "REQUEST_ID_INVALID");

    let mut duplicate = grpc::bearer_request(
        proto::AuthSessionServiceWhoAmIRequest {},
        &signed_in.access_token,
    );
    duplicate.metadata_mut().append(
        "authorization",
        tonic::metadata::MetadataValue::try_from(format!("Bearer {}", signed_in.access_token))
            .unwrap(),
    );
    let duplicated = client.session.who_am_i(duplicate).await.unwrap_err();
    grpc::assert_status(
        &duplicated,
        Code::InvalidArgument,
        "REQUEST_HEADER_DUPLICATED",
    );

    let mut precedence = grpc::bearer_request(
        proto::AuthSessionServiceWhoAmIRequest {},
        &signed_in.access_token,
    );
    precedence
        .metadata_mut()
        .insert("x-api-key", "may-invalid-key".parse().unwrap());
    let snapshot = client
        .session
        .who_am_i(precedence)
        .await
        .unwrap()
        .into_inner()
        .snapshot
        .unwrap();
    assert_eq!(snapshot.user.unwrap().id, admin.user_id);
}

#[tokio::test]
async fn grpc_profile_admin_and_avatar_flows_match_http_contracts() {
    let context = runtime::begin().await;
    let admin = fixtures::seed_admin(&context.pool).await;
    let _member = fixtures::seed_member(&context.pool).await;
    let mut client = grpc::start(context.grpc.clone()).await;

    let tokens = client
        .session
        .sign_in(Request::new(proto::AuthSessionServiceSignInRequest {
            username: admin.username.clone(),
            password: admin.password.clone(),
        }))
        .await
        .unwrap()
        .into_inner()
        .tokens
        .unwrap();
    let token = tokens.access_token;

    let account = client
        .account
        .get(grpc::bearer_request(
            proto::ProfileAccountServiceGetRequest {},
            &token,
        ))
        .await
        .unwrap()
        .into_inner()
        .account
        .unwrap();
    assert_eq!(account.user.as_ref().unwrap().id, admin.user_id);
    assert_eq!(
        account.credentials.as_ref().unwrap().username,
        admin.username
    );

    let updated = client
        .account
        .update(grpc::bearer_request(
            proto::ProfileAccountServiceUpdateRequest {
                name: Some("Updated Admin".into()),
                bio: Some("grpc bio".into()),
                username: None,
                email: None,
                clear_email: false,
            },
            &token,
        ))
        .await
        .unwrap()
        .into_inner()
        .account
        .unwrap();
    assert_eq!(updated.user.as_ref().unwrap().name, "Updated Admin");
    assert_eq!(updated.user.as_ref().unwrap().bio, "grpc bio");

    let issued = client
        .own_api_key
        .create(grpc::bearer_request(
            proto::ProfileApiKeyServiceCreateRequest {
                name: "grpc-key".into(),
                description: "created over gRPC".into(),
            },
            &token,
        ))
        .await
        .unwrap()
        .into_inner()
        .issued
        .unwrap();
    let raw_key = issued.key.clone();
    let snapshot = client
        .session
        .who_am_i(grpc::api_key_request(
            proto::AuthSessionServiceWhoAmIRequest {},
            &raw_key,
        ))
        .await
        .unwrap()
        .into_inner()
        .snapshot
        .unwrap();
    assert_eq!(snapshot.user.unwrap().id, admin.user_id);

    client
        .own_api_key
        .set_active(grpc::bearer_request(
            proto::ProfileApiKeyServiceSetActiveRequest {
                id: issued.api_key.as_ref().unwrap().id,
                is_active: false,
            },
            &token,
        ))
        .await
        .unwrap();
    let disabled = client
        .session
        .who_am_i(grpc::api_key_request(
            proto::AuthSessionServiceWhoAmIRequest {},
            &raw_key,
        ))
        .await
        .unwrap_err();
    grpc::assert_status(&disabled, Code::Unauthenticated, "API_KEY_INVALID");

    let image = image::DynamicImage::new_rgb8(2, 2);
    let mut cursor = std::io::Cursor::new(Vec::new());
    image
        .write_to(&mut cursor, image::ImageFormat::Png)
        .unwrap();
    let uploaded = client
        .avatar
        .upload(grpc::bearer_request(
            proto::ProfileAvatarServiceUploadRequest {
                content: cursor.into_inner(),
                content_type: "image/png".into(),
            },
            &token,
        ))
        .await
        .unwrap()
        .into_inner();
    assert!(uploaded.url.starts_with("https://capture.test/"));
    assert_eq!(context.avatar.objects().len(), 1);
    client
        .avatar
        .remove(grpc::bearer_request(
            proto::ProfileAvatarServiceRemoveRequest {},
            &token,
        ))
        .await
        .unwrap();
    assert!(context.avatar.objects().is_empty());

    let created_role = client
        .admin_role
        .create(grpc::bearer_request(
            proto::AdminRoleServiceCreateRequest {
                slug: "grpc-auditor".into(),
                name: "gRPC Auditor".into(),
                description: "created over gRPC".into(),
                is_default: false,
            },
            &token,
        ))
        .await
        .unwrap()
        .into_inner()
        .role
        .unwrap();
    assert_eq!(created_role.slug, "grpc-auditor");

    let duplicate = client
        .admin_role
        .create(grpc::bearer_request(
            proto::AdminRoleServiceCreateRequest {
                slug: "grpc-auditor".into(),
                name: "Duplicate".into(),
                description: String::new(),
                is_default: false,
            },
            &token,
        ))
        .await
        .unwrap_err();
    grpc::assert_status(&duplicate, Code::AlreadyExists, "ROLE_SLUG_TAKEN");

    let grouped = client
        .admin_permission
        .list_grouped(grpc::bearer_request(
            proto::AdminPermissionServiceListGroupedRequest {},
            &token,
        ))
        .await
        .unwrap()
        .into_inner();
    assert!(!grouped.data.is_empty());

    let permission_id: i64 =
        sqlx::query_scalar("SELECT id FROM permissions WHERE slug = 'user:list'")
            .fetch_one(&context.pool)
            .await
            .unwrap();
    client
        .admin_role_permission
        .grant(grpc::bearer_request(
            proto::AdminRolePermissionServiceGrantRequest {
                role_id: created_role.id,
                permission_id,
            },
            &token,
        ))
        .await
        .unwrap();
    let permissions = client
        .admin_role_permission
        .get(grpc::bearer_request(
            proto::AdminRolePermissionServiceGetRequest {
                role_id: created_role.id,
            },
            &token,
        ))
        .await
        .unwrap()
        .into_inner()
        .permissions;
    assert_eq!(permissions, vec!["user:list"]);

    let created_user = client
        .admin_user
        .create(grpc::bearer_request(
            proto::AdminUserServiceCreateRequest {
                role_id: created_role.id,
                name: "Created User".into(),
                bio: "gRPC contract".into(),
                avatar_path: None,
                is_active: None,
                username: "grpc_user".into(),
                password: "GrpcUserPass1!".into(),
                email: Some("grpc_user@example.test".into()),
            },
            &token,
        ))
        .await
        .unwrap()
        .into_inner()
        .user
        .unwrap();
    assert!(created_user.id > 0);

    let listed = client
        .admin_user
        .list(grpc::bearer_request(
            proto::AdminUserServiceListRequest {
                role_id: None,
                is_active: None,
                search: Some("grpc_user".into()),
                page: Some(proto::PageRequest {
                    limit: 10,
                    offset: 0,
                }),
            },
            &token,
        ))
        .await
        .unwrap()
        .into_inner();
    assert_eq!(listed.data.len(), 1);
    assert_eq!(listed.page.unwrap().total, 1);

    let fetched = client
        .admin_user
        .get(grpc::bearer_request(
            proto::AdminUserServiceGetRequest {
                id: created_user.id,
            },
            &token,
        ))
        .await
        .unwrap()
        .into_inner()
        .user
        .unwrap();
    assert_eq!(fetched.username.as_deref(), Some("grpc_user"));

    let reset = client
        .admin_user
        .reset_password(grpc::bearer_request(
            proto::AdminUserServiceResetPasswordRequest {
                id: created_user.id,
                new_password: "GrpcResetPass1!".into(),
            },
            &token,
        ))
        .await
        .unwrap();
    assert_eq!(
        reset.into_inner(),
        proto::AdminUserServiceResetPasswordResponse {}
    );

    let admin_key = client
        .admin_api_key
        .create(grpc::bearer_request(
            proto::AdminApiKeyServiceCreateRequest {
                user_id: created_user.id,
                name: "admin-grpc-key".into(),
                description: String::new(),
            },
            &token,
        ))
        .await
        .unwrap()
        .into_inner()
        .issued
        .unwrap();
    let keys = client
        .admin_api_key
        .list_by_user(grpc::bearer_request(
            proto::AdminApiKeyServiceListByUserRequest {
                user_id: created_user.id,
                page: None,
            },
            &token,
        ))
        .await
        .unwrap()
        .into_inner();
    assert_eq!(keys.data.len(), 1);
    assert_eq!(keys.data[0].id, admin_key.api_key.unwrap().id);

    let roles = client
        .admin_role
        .list(grpc::bearer_request(
            proto::AdminRoleServiceListRequest {
                is_default: None,
                name_contains: Some("Auditor".into()),
                page: None,
            },
            &token,
        ))
        .await
        .unwrap()
        .into_inner();
    assert_eq!(roles.data.len(), 1);
}

#[tokio::test]
async fn grpc_email_verification_and_password_reset_use_captured_codes() {
    let context = runtime::begin().await;
    let admin = fixtures::seed_admin(&context.pool).await;
    let member = fixtures::seed_member(&context.pool).await;
    let mut client = grpc::start(context.grpc.clone()).await;

    let member_tokens = client
        .session
        .sign_in(Request::new(proto::AuthSessionServiceSignInRequest {
            username: member.username.clone(),
            password: member.password.clone(),
        }))
        .await
        .unwrap()
        .into_inner()
        .tokens
        .unwrap();
    let member_token = member_tokens.access_token;

    sqlx::query("UPDATE base_auths SET is_email_verified = FALSE WHERE user_id = $1")
        .bind(member.user_id)
        .execute(&context.pool)
        .await
        .unwrap();
    let challenge = client
        .email_verify
        .send(grpc::bearer_request(
            proto::ProfileEmailVerificationServiceSendRequest {},
            &member_token,
        ))
        .await
        .unwrap()
        .into_inner()
        .challenge
        .unwrap();
    let code = context.mail.last_verification_code().code;
    client
        .email_verify
        .verify(grpc::bearer_request(
            proto::ProfileEmailVerificationServiceVerifyRequest {
                session_id: challenge.session_id,
                otp: code,
            },
            &member_token,
        ))
        .await
        .unwrap();
    let verified: bool =
        sqlx::query_scalar("SELECT is_email_verified FROM base_auths WHERE user_id = $1")
            .bind(member.user_id)
            .fetch_one(&context.pool)
            .await
            .unwrap();
    assert!(verified);

    let reset_challenge = client
        .password_reset
        .request(Request::new(
            proto::AuthPasswordResetServiceRequestRequest {
                identifier: member.email.clone(),
            },
        ))
        .await
        .unwrap()
        .into_inner()
        .challenge
        .unwrap();
    let reset_code = context.mail.last_reset_code().code;
    client
        .password_reset
        .verify(Request::new(proto::AuthPasswordResetServiceVerifyRequest {
            session_id: reset_challenge.session_id.clone(),
            otp: reset_code,
        }))
        .await
        .unwrap();
    client
        .password_reset
        .complete(Request::new(
            proto::AuthPasswordResetServiceCompleteRequest {
                session_id: reset_challenge.session_id,
                new_password: "MemberGrpcPass1!".into(),
            },
        ))
        .await
        .unwrap();
    client
        .session
        .sign_in(Request::new(proto::AuthSessionServiceSignInRequest {
            username: member.username.clone(),
            password: "MemberGrpcPass1!".into(),
        }))
        .await
        .unwrap();

    let admin_tokens = client
        .session
        .sign_in(Request::new(proto::AuthSessionServiceSignInRequest {
            username: admin.username.clone(),
            password: admin.password.clone(),
        }))
        .await
        .unwrap()
        .into_inner()
        .tokens
        .unwrap();
    let forgot = client
        .admin_user
        .delete(grpc::bearer_request(
            proto::AdminUserServiceDeleteRequest { id: 999_999 },
            &admin_tokens.access_token,
        ))
        .await
        .unwrap_err();
    grpc::assert_status(&forgot, Code::NotFound, "USER_NOT_FOUND");

    let missing_avatar = client
        .avatar
        .upload(grpc::bearer_request(
            proto::ProfileAvatarServiceUploadRequest {
                content: Vec::new(),
                content_type: "image/png".into(),
            },
            &admin_tokens.access_token,
        ))
        .await
        .unwrap_err();
    grpc::assert_status(&missing_avatar, Code::InvalidArgument, "AVATAR_INVALID");

    // HTTP and gRPC share the same live data after the gRPC password reset.
    let http_session = http::sign_in(&context.router, &member.username, "MemberGrpcPass1!").await;
    assert_eq!(http_session.user_id, member.user_id);
}
