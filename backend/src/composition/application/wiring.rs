use std::sync::Arc;

use crate::{
    application::{
        admin::{
            ApiKeyManagement, PermissionManagement, RoleManagement, RolePermissionManagement,
            UserManagement,
        },
        auth::{ApiKeyAuthentication, PasswordResetManagement, SessionUsecase},
        misc::AppContextCreator,
        profile::{
            AccountManagement, AvatarManagement, EmailVerificationManagement, OwnApiKeyManagement,
            PasswordChange,
        },
    },
    domain::{
        contracts::utility::{
            ApiKey as ApiKeyGenerator, Logger, Password, Token, permission_guard::PermissionGuard,
        },
        models::AppEnv,
        usecases::{
            admin::{ManageApiKey, ManagePermission, ManageRole, ManageRolePermission, ManageUser},
            auth::{ApiKeyAuth, PasswordReset, Session},
            misc::CreateAppContext,
            profile::{
                ChangePassword, ManageAccount, ManageAvatar, ManageEmailVerification,
                ManageOwnApiKey,
            },
        },
    },
    infrastructure::utility::{
        BcryptPassword, ContextPermission, JwtToken, PgTransactor, Sha256ApiKey, UuidContextFactory,
    },
};

use crate::composition::infrastructure::Infrastructure;

/// Every usecase instance presentation depends on.
pub struct Application {
    pub create_app_context: Arc<dyn CreateAppContext>,
    pub session: Arc<dyn Session>,
    pub password_reset: Arc<dyn PasswordReset>,
    pub validate_api_key: Arc<dyn ApiKeyAuth>,

    pub manage_role: Arc<dyn ManageRole>,
    pub manage_role_permission: Arc<dyn ManageRolePermission>,
    pub manage_permission: Arc<dyn ManagePermission>,
    pub manage_user: Arc<dyn ManageUser>,
    pub manage_api_key: Arc<dyn ManageApiKey>,

    pub manage_account: Arc<dyn ManageAccount>,
    pub change_password: Arc<dyn ChangePassword>,
    pub manage_avatar: Arc<dyn ManageAvatar>,
    pub manage_own_api_key: Arc<dyn ManageOwnApiKey>,
    pub manage_email_verification: Arc<dyn ManageEmailVerification>,
}

pub fn build(infrastructure: Infrastructure, logger: Arc<dyn Logger>, env: &AppEnv) -> Application {
    let transactor = Arc::new(PgTransactor::new(infrastructure.pool.clone()));
    let password: Arc<dyn Password> = Arc::new(BcryptPassword::new(env.auth_bcrypt_cost));
    let token: Arc<dyn Token> = Arc::new(JwtToken::new(
        env.auth_access_secret.clone(),
        env.auth_access_ttl,
        env.auth_refresh_ttl,
    ));
    let api_key_generator: Arc<dyn ApiKeyGenerator> = Arc::new(Sha256ApiKey::new());
    let permission_guard: Arc<dyn PermissionGuard> = Arc::new(ContextPermission::new());

    let create_app_context: Arc<dyn CreateAppContext> =
        Arc::new(AppContextCreator::new(Arc::new(UuidContextFactory::new())));

    let session: Arc<dyn Session> = Arc::new(SessionUsecase::new(
        infrastructure.users.clone(),
        infrastructure.base_auths.clone(),
        infrastructure.roles.clone(),
        infrastructure.role_permissions.clone(),
        infrastructure.permissions.clone(),
        password.clone(),
        token,
        logger.clone(),
    ));

    let validate_api_key: Arc<dyn ApiKeyAuth> = Arc::new(ApiKeyAuthentication::new(
        infrastructure.api_keys.clone(),
        infrastructure.api_key_cache.clone(),
        api_key_generator.clone(),
        logger.clone(),
    ));

    let password_reset: Arc<dyn PasswordReset> = Arc::new(PasswordResetManagement::new(
        infrastructure.base_auths.clone(),
        infrastructure.password_resets.clone(),
        infrastructure.password_reset_cache.clone(),
        infrastructure.password_reset_mailer.clone(),
        infrastructure.otp.clone(),
        password.clone(),
        infrastructure.auth_validator.clone(),
        infrastructure.email_verification_validator.clone(),
        logger.clone(),
        env.password_reset_otp_expiry,
        env.password_reset_otp_resend_after,
    ));

    let manage_role: Arc<dyn ManageRole> = Arc::new(RoleManagement::new(
        infrastructure.roles.clone(),
        permission_guard.clone(),
        infrastructure.role_validator.clone(),
        logger.clone(),
    ));

    let manage_role_permission: Arc<dyn ManageRolePermission> =
        Arc::new(RolePermissionManagement::new(
            infrastructure.role_permissions.clone(),
            infrastructure.permissions.clone(),
            permission_guard.clone(),
            logger.clone(),
        ));

    let manage_permission: Arc<dyn ManagePermission> = Arc::new(PermissionManagement::new(
        infrastructure.permissions.clone(),
        permission_guard.clone(),
        logger.clone(),
    ));

    let manage_user: Arc<dyn ManageUser> = Arc::new(UserManagement::new(
        infrastructure.users.clone(),
        infrastructure.base_auths.clone(),
        infrastructure.api_keys.clone(),
        infrastructure.api_key_cache.clone(),
        transactor,
        permission_guard.clone(),
        infrastructure.auth_validator.clone(),
        infrastructure.user_validator.clone(),
        password.clone(),
        logger.clone(),
    ));

    let manage_api_key: Arc<dyn ManageApiKey> = Arc::new(ApiKeyManagement::new(
        infrastructure.api_keys.clone(),
        infrastructure.api_key_cache.clone(),
        api_key_generator.clone(),
        infrastructure.api_key_validator.clone(),
        permission_guard.clone(),
        logger.clone(),
    ));

    let manage_account: Arc<dyn ManageAccount> = Arc::new(AccountManagement::new(
        infrastructure.users.clone(),
        infrastructure.base_auths.clone(),
        infrastructure.api_keys.clone(),
        infrastructure.api_key_cache.clone(),
        infrastructure.email_verifications.clone(),
        infrastructure.email_verification_cache.clone(),
        infrastructure.password_resets.clone(),
        infrastructure.password_reset_cache.clone(),
        infrastructure.avatar_storage.clone(),
        infrastructure.user_validator.clone(),
        infrastructure.auth_validator.clone(),
        logger.clone(),
    ));

    let manage_avatar: Arc<dyn ManageAvatar> = Arc::new(AvatarManagement::new(
        infrastructure.users.clone(),
        infrastructure.avatar_storage.clone(),
        logger.clone(),
    ));

    let manage_email_verification: Arc<dyn ManageEmailVerification> =
        Arc::new(EmailVerificationManagement::new(
            infrastructure.base_auths.clone(),
            infrastructure.email_verifications.clone(),
            infrastructure.email_verification_mailer.clone(),
            infrastructure.otp.clone(),
            infrastructure.email_verification_cache.clone(),
            infrastructure.email_verification_validator.clone(),
            logger.clone(),
            env.email_verif_otp_expiry,
            env.email_verif_otp_resend_after,
        ));

    let change_password: Arc<dyn ChangePassword> = Arc::new(PasswordChange::new(
        infrastructure.base_auths.clone(),
        infrastructure.auth_validator.clone(),
        password,
        logger.clone(),
    ));

    let manage_own_api_key: Arc<dyn ManageOwnApiKey> = Arc::new(OwnApiKeyManagement::new(
        infrastructure.api_keys.clone(),
        infrastructure.api_key_cache.clone(),
        api_key_generator,
        infrastructure.api_key_validator.clone(),
        logger.clone(),
    ));

    Application {
        create_app_context,
        session,
        password_reset,
        validate_api_key,
        manage_role,
        manage_role_permission,
        manage_permission,
        manage_user,
        manage_api_key,
        manage_account,
        change_password,
        manage_avatar,
        manage_own_api_key,
        manage_email_verification,
    }
}
