use mayotee_proto::mayotee::v1 as proto;

use crate::domain::{
    contracts::repository::user::UserView,
    models::entity::{ApiKey, BaseAuth, Permission, Role, User},
    usecases::{
        admin::permission::PermissionGroup,
        auth::{
            api_key::IssuedApiKey,
            password_reset::PasswordResetChallenge,
            session::{SessionSnapshot, SessionTokens, SessionUser},
        },
        profile::{account::AccountDetail, email_verify::EmailVerificationChallenge},
    },
};

use super::common::{audit, optional_timestamp, timestamp};

pub(crate) fn user(value: User) -> proto::User {
    proto::User {
        id: value.id,
        role_id: value.role_id,
        name: value.name,
        bio: value.bio,
        avatar_path: value.avatar_path,
        is_active: value.is_active,
        suspended_until: optional_timestamp(value.suspended_until),
        audit: audit(value.created_at, value.updated_at),
    }
}

pub(crate) fn user_view(value: UserView) -> proto::UserView {
    proto::UserView {
        user: Some(user(value.user)),
        username: value.username,
        email: value.email,
    }
}

pub(crate) fn credentials(value: BaseAuth) -> proto::UserCredentials {
    proto::UserCredentials {
        username: value.username,
        email: value.email,
        is_email_verified: value.is_email_verified,
    }
}

pub(crate) fn account(value: AccountDetail) -> proto::Account {
    proto::Account {
        user: Some(user(value.user)),
        credentials: value.credentials.map(credentials),
        avatar_url: value.avatar_url,
    }
}

pub(crate) fn role(value: Role) -> proto::Role {
    proto::Role {
        id: value.id,
        slug: value.slug,
        name: value.name,
        description: value.description,
        is_default: value.is_default,
        audit: audit(value.created_at, value.updated_at),
    }
}

pub(crate) fn permission(value: Permission) -> proto::Permission {
    proto::Permission {
        id: value.id,
        slug: value.slug,
        name: value.name,
        description: value.description,
        created_at: Some(timestamp(value.created_at)),
    }
}

pub(crate) fn permission_group(value: PermissionGroup) -> proto::PermissionGroup {
    proto::PermissionGroup {
        resource: value.resource,
        label: value.label,
        permissions: value
            .permissions
            .into_iter()
            .map(|entry| proto::GroupedPermission {
                permission: Some(permission(entry.permission)),
                action: entry.action,
            })
            .collect(),
    }
}

pub(crate) fn api_key(value: ApiKey) -> proto::ApiKey {
    proto::ApiKey {
        id: value.id,
        user_id: value.user_id,
        user_name: value.user_name,
        name: value.name,
        description: value.description,
        redacted: value.redacted,
        is_active: value.is_active,
        audit: audit(value.created_at, value.updated_at),
    }
}

pub(crate) fn issued_api_key(value: IssuedApiKey) -> proto::IssuedApiKey {
    proto::IssuedApiKey {
        key: value.raw,
        api_key: Some(api_key(value.key)),
    }
}

pub(crate) fn session_user(value: SessionUser) -> proto::SessionUser {
    proto::SessionUser {
        id: value.id,
        name: value.name,
        role_id: value.role_id,
        role_name: value.role_name,
        username: value.username,
        email: value.email,
    }
}

pub(crate) fn session_tokens(value: SessionTokens) -> proto::SessionTokens {
    let SessionTokens {
        access_token,
        refresh_token,
        snapshot,
    } = value;
    let SessionSnapshot { user, permissions } = snapshot;
    proto::SessionTokens {
        access_token,
        refresh_token,
        user: Some(session_user(user)),
        permissions: permissions
            .into_iter()
            .map(|permission| permission.slug)
            .collect(),
    }
}

pub(crate) fn session_snapshot(value: SessionSnapshot) -> proto::SessionSnapshot {
    let SessionSnapshot { user, permissions } = value;
    proto::SessionSnapshot {
        user: Some(session_user(user)),
        permissions: permissions
            .into_iter()
            .map(|permission| permission.slug)
            .collect(),
    }
}

pub(crate) fn email_verification_challenge(
    value: EmailVerificationChallenge,
) -> proto::EmailVerificationChallenge {
    proto::EmailVerificationChallenge {
        email: value.email,
        session_id: value.session_id,
        expires_at: Some(timestamp(value.expires_at)),
        expires_in_seconds: value.expires_in_seconds,
        resend_after_seconds: value.resend_after_seconds,
    }
}

pub(crate) fn password_reset_challenge(
    value: PasswordResetChallenge,
) -> proto::PasswordResetChallenge {
    proto::PasswordResetChallenge {
        email_hint: value.email_hint,
        session_id: value.session_id,
        expires_at: Some(timestamp(value.expires_at)),
        expires_in_seconds: value.expires_in_seconds,
        resend_after_seconds: value.resend_after_seconds,
    }
}
