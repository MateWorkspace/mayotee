use std::sync::Arc;

use crate::{
    application::shared::logging::{log_password_error, log_repository_error, log_token_error},
    domain::{
        contracts::{
            repository::{
                base_auth::BaseAuthRepository, permission::PermissionRepository,
                role::RoleRepository, role_permission::RolePermissionRepository,
                user::UserRepository,
            },
            utility::{Logger, Password, Token},
        },
        models::{
            AccessClaims, AppContext, PasswordError, RefreshClaims, UsecaseError, entity::User,
            logger::Meta,
        },
        usecases::{
            UsecaseFuture,
            auth::session::{
                RefreshInput, Session, SessionSnapshot, SessionTokens, SessionUser, SignInInput,
            },
        },
    },
};

pub struct SessionUsecase {
    users: Arc<dyn UserRepository>,
    base_auths: Arc<dyn BaseAuthRepository>,
    roles: Arc<dyn RoleRepository>,
    role_permissions: Arc<dyn RolePermissionRepository>,
    permissions: Arc<dyn PermissionRepository>,
    password: Arc<dyn Password>,
    token: Arc<dyn Token>,
    logger: Arc<dyn Logger>,
}

impl SessionUsecase {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        users: Arc<dyn UserRepository>,
        base_auths: Arc<dyn BaseAuthRepository>,
        roles: Arc<dyn RoleRepository>,
        role_permissions: Arc<dyn RolePermissionRepository>,
        permissions: Arc<dyn PermissionRepository>,
        password: Arc<dyn Password>,
        token: Arc<dyn Token>,
        logger: Arc<dyn Logger>,
    ) -> Self {
        Self {
            users,
            base_auths,
            roles,
            role_permissions,
            permissions,
            password,
            token,
            logger,
        }
    }

    async fn snapshot_for(
        &self,
        context: &AppContext,
        user_id: i64,
        tag: &str,
    ) -> Result<SessionSnapshot, UsecaseError> {
        let view = match self.users.find_by_id(context, None, user_id).await {
            Ok(Some(user)) => user,
            Ok(None) => {
                self.logger.error(
                    context,
                    tag,
                    "the authenticated user no longer exists",
                    Some(&Meta::from([("user_id".into(), user_id.into())])),
                );
                return Err(UsecaseError::Unauthorized);
            }
            Err(error) => {
                log_repository_error(self.logger.as_ref(), context, tag, &error);
                return Err(UsecaseError::Repository(error));
            }
        };

        self.ensure_active(context, &view.user, tag)?;
        let role = match self
            .roles
            .find_by_id(context, None, view.user.role_id)
            .await
        {
            Ok(Some(role)) => role,
            Ok(None) => {
                self.logger.error(
                    context,
                    tag,
                    "the user's role no longer exists",
                    Some(&Meta::from([("role_id".into(), view.user.role_id.into())])),
                );
                return Err(UsecaseError::Unauthorized);
            }
            Err(error) => {
                log_repository_error(self.logger.as_ref(), context, tag, &error);
                return Err(UsecaseError::Repository(error));
            }
        };

        let session_user = SessionUser {
            id: view.user.id,
            name: view.user.name.clone(),
            role_id: role.id,
            role_name: role.name.clone(),
            username: view.username.clone(),
            email: view.email.clone(),
        };
        let slugs = self
            .role_permissions
            .find_by_role_slug(context, None, &role.slug)
            .await
            .map_err(|error| {
                log_repository_error(self.logger.as_ref(), context, tag, &error);
                UsecaseError::Repository(error)
            })?;
        let permissions = self
            .permissions
            .list_by_slugs(context, None, slugs)
            .await
            .map_err(|error| {
                log_repository_error(self.logger.as_ref(), context, tag, &error);
                UsecaseError::Repository(error)
            })?;

        Ok(SessionSnapshot {
            user: session_user,
            permissions,
        })
    }

    fn ensure_active(
        &self,
        context: &AppContext,
        user: &User,
        tag: &str,
    ) -> Result<(), UsecaseError> {
        if !user.is_active {
            self.logger.warn(
                context,
                tag,
                "rejected a session for an inactive user",
                Some(&Meta::from([("user_id".into(), user.id.into())])),
            );
            return Err(UsecaseError::Unauthorized);
        }

        if let Some(until) = user.suspended_until
            && until > chrono::Utc::now()
        {
            self.logger.warn(
                context,
                tag,
                "rejected a session for a suspended user",
                Some(&Meta::from([("user_id".into(), user.id.into())])),
            );
            return Err(UsecaseError::Unauthorized);
        }

        Ok(())
    }

    fn issue(
        &self,
        context: &AppContext,
        snapshot: &SessionSnapshot,
    ) -> Result<SessionTokens, UsecaseError> {
        const TAG: &str = "application/auth/session/issue";
        let claims = snapshot.user.claims();
        let refresh_claims = RefreshClaims {
            user_id: claims.user_id,
            role_id: claims.role_id,
        };
        let access_token = match self.token.generate_access(&claims) {
            Ok(token) => token,
            Err(error) => {
                log_token_error(self.logger.as_ref(), context, TAG, &error);
                return Err(UsecaseError::Token(error));
            }
        };
        let refresh_token = match self.token.generate_refresh(&refresh_claims) {
            Ok(token) => token,
            Err(error) => {
                log_token_error(self.logger.as_ref(), context, TAG, &error);
                return Err(UsecaseError::Token(error));
            }
        };

        Ok(SessionTokens {
            access_token,
            refresh_token,
            snapshot: snapshot.clone(),
        })
    }
}

impl Session for SessionUsecase {
    fn sign_in<'a>(
        &'a self,
        context: &'a AppContext,
        input: SignInInput,
    ) -> UsecaseFuture<'a, SessionTokens> {
        Box::pin(async move {
            const TAG: &str = "application/auth/session/sign_in";
            let auth = match self
                .base_auths
                .find_by_login(context, None, &input.username)
                .await
            {
                Ok(Some(auth)) => auth,
                Ok(None) => {
                    self.logger.warn(
                        context,
                        TAG,
                        "sign-in failed because the login identifier is unknown",
                        None,
                    );
                    return Err(UsecaseError::Password(PasswordError::Mismatch));
                }
                Err(error) => {
                    log_repository_error(self.logger.as_ref(), context, TAG, &error);
                    return Err(UsecaseError::Repository(error));
                }
            };

            if let Err(error) = self.password.compare(&auth.password_hash, &input.password) {
                log_password_error(self.logger.as_ref(), context, TAG, &error);
                return Err(UsecaseError::Password(error));
            }

            let snapshot = self.snapshot_for(context, auth.user_id, TAG).await?;
            let tokens = self.issue(context, &snapshot)?;
            let meta = Meta::from([("user_id".into(), snapshot.user.id.into())]);
            self.logger
                .info(context, TAG, "user signed in", Some(&meta));
            Ok(tokens)
        })
    }

    fn validate_access<'a>(
        &'a self,
        context: &'a AppContext,
        access_token: &'a str,
    ) -> UsecaseFuture<'a, AccessClaims> {
        Box::pin(async move {
            let tag = "application/auth/session/validate_access";
            match self.token.validate_access(access_token) {
                Ok(claims) => Ok(claims),
                Err(error) => {
                    log_token_error(self.logger.as_ref(), context, tag, &error);
                    Err(UsecaseError::Token(error))
                }
            }
        })
    }

    fn refresh<'a>(
        &'a self,
        context: &'a AppContext,
        input: RefreshInput,
    ) -> UsecaseFuture<'a, SessionTokens> {
        Box::pin(async move {
            const TAG: &str = "application/auth/session/refresh";
            let refresh_claims = match self.token.validate_refresh(&input.refresh_token) {
                Ok(claims) => claims,
                Err(error) => {
                    log_token_error(self.logger.as_ref(), context, TAG, &error);
                    return Err(UsecaseError::Token(error));
                }
            };

            let snapshot = self
                .snapshot_for(context, refresh_claims.user_id, TAG)
                .await?;
            let tokens = self.issue(context, &snapshot)?;
            let meta = Meta::from([("user_id".into(), snapshot.user.id.into())]);
            self.logger
                .info(context, TAG, "session refreshed", Some(&meta));
            Ok(tokens)
        })
    }

    fn whoami<'a>(&'a self, context: &'a AppContext) -> UsecaseFuture<'a, SessionSnapshot> {
        Box::pin(async move {
            const TAG: &str = "application/auth/session/whoami";
            let Some(user_id) = context.actor_id() else {
                self.logger.error(
                    context,
                    TAG,
                    "whoami was requested without an authenticated context",
                    None,
                );
                return Err(UsecaseError::Unauthorized);
            };

            self.snapshot_for(context, user_id, TAG).await
        })
    }
}
