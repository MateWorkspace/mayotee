use std::sync::Arc;

use sqlx::PgPool;

use crate::{
    composition::driver::Drivers,
    domain::{
        contracts::{
            caching::{
                ApiKeyClaimsCache, EmailVerificationCache, PasswordResetCache, PermissionListCache,
            },
            messaging::{EmailVerificationMailer, PasswordResetMailer},
            repository::{
                ApiKeyRepository, BaseAuthRepository, EmailVerificationRepository,
                PasswordResetRepository, PermissionRepository, RolePermissionRepository,
                RoleRepository, UserRepository,
            },
            storage::AvatarStorage,
            utility::Otp,
            validator::{
                ApiKeyValidator, AuthValidator, EmailVerificationValidator, RoleValidator,
                UserValidator,
            },
        },
        models::AppEnv,
    },
    infrastructure::{
        caching::{
            CachedApiKeyClaims, CachedEmailVerification, CachedPasswordReset, CachedPermissionList,
        },
        repository::{
            CachedRolePermission, PostgresApiKey, PostgresBaseAuth, PostgresEmailVerification,
            PostgresPasswordReset, PostgresPermission, PostgresRole, PostgresRolePermission,
            PostgresUser,
        },
        storage::{DisabledAvatarStorage, S3AvatarStorage, S3StorageConfig},
        utility::HmacSha256Otp,
        validator::{
            RegexApiKeyValidator, RegexAuthValidator, RegexEmailVerificationValidator,
            RegexRoleValidator, RegexUserValidator,
        },
    },
};

/// Every concrete dependency the application wiring consumes.
pub struct Infrastructure {
    pub pool: PgPool,

    pub roles: Arc<dyn RoleRepository>,
    pub permissions: Arc<dyn PermissionRepository>,
    pub role_permissions: Arc<dyn RolePermissionRepository>,
    pub users: Arc<dyn UserRepository>,
    pub base_auths: Arc<dyn BaseAuthRepository>,
    pub api_keys: Arc<dyn ApiKeyRepository>,
    pub email_verifications: Arc<dyn EmailVerificationRepository>,
    pub password_resets: Arc<dyn PasswordResetRepository>,

    pub api_key_cache: Arc<dyn ApiKeyClaimsCache>,
    pub email_verification_cache: Arc<dyn EmailVerificationCache>,
    pub password_reset_cache: Arc<dyn PasswordResetCache>,

    pub avatar_storage: Arc<dyn AvatarStorage>,
    pub email_verification_mailer: Arc<dyn EmailVerificationMailer>,
    pub password_reset_mailer: Arc<dyn PasswordResetMailer>,
    pub otp: Arc<dyn Otp>,

    pub api_key_validator: Arc<dyn ApiKeyValidator>,
    pub auth_validator: Arc<dyn AuthValidator>,
    pub email_verification_validator: Arc<dyn EmailVerificationValidator>,
    pub role_validator: Arc<dyn RoleValidator>,
    pub user_validator: Arc<dyn UserValidator>,
}

/// Compose every adapter over the driver's connections.
pub fn build(drivers: &Drivers, env: &AppEnv) -> Infrastructure {
    let logger = drivers.logger.clone();
    let pool = drivers.postgres.pool().clone();
    let cache = drivers.cache.clone();

    let roles: Arc<dyn RoleRepository> = Arc::new(PostgresRole::new(pool.clone(), logger.clone()));
    let permissions: Arc<dyn PermissionRepository> =
        Arc::new(PostgresPermission::new(pool.clone(), logger.clone()));
    let users: Arc<dyn UserRepository> = Arc::new(PostgresUser::new(pool.clone(), logger.clone()));
    let base_auths: Arc<dyn BaseAuthRepository> =
        Arc::new(PostgresBaseAuth::new(pool.clone(), logger.clone()));
    let email_verifications: Arc<dyn EmailVerificationRepository> =
        Arc::new(PostgresEmailVerification::new(pool.clone(), logger.clone()));
    let password_resets: Arc<dyn PasswordResetRepository> =
        Arc::new(PostgresPasswordReset::new(pool.clone(), logger.clone()));
    let api_keys: Arc<dyn ApiKeyRepository> =
        Arc::new(PostgresApiKey::new(pool.clone(), logger.clone()));

    let permission_list: Arc<dyn PermissionListCache> = Arc::new(CachedPermissionList::new(
        cache.clone(),
        logger.clone(),
        env.cache_list_ttl,
        env.cache_namespace.clone(),
    ));
    let role_permissions: Arc<dyn RolePermissionRepository> = Arc::new(CachedRolePermission::new(
        Arc::new(PostgresRolePermission::new(pool.clone(), logger.clone())),
        permission_list,
    ));

    let api_key_cache: Arc<dyn ApiKeyClaimsCache> = Arc::new(CachedApiKeyClaims::new(
        cache.clone(),
        logger.clone(),
        env.auth_api_key_cache_ttl,
        env.cache_namespace.clone(),
    ));
    let email_verification_cache: Arc<dyn EmailVerificationCache> =
        Arc::new(CachedEmailVerification::new(
            cache.clone(),
            logger.clone(),
            env.email_verif_otp_expiry,
            env.cache_namespace.clone(),
        ));
    let password_reset_cache: Arc<dyn PasswordResetCache> = Arc::new(CachedPasswordReset::new(
        cache,
        logger.clone(),
        env.password_reset_otp_expiry,
        env.cache_namespace.clone(),
    ));

    let avatar_storage: Arc<dyn AvatarStorage> = match &drivers.object_storage {
        Some(driver) => Arc::new(S3AvatarStorage::new(
            driver.client.clone(),
            driver.signer.clone(),
            S3StorageConfig {
                bucket: env.s3_bucket.clone(),
                base_prefix: env.s3_base_prefix.clone(),
                avatar_prefix: env.s3_avatar_prefix.clone(),
                presign_ttl: env.s3_presign_ttl,
            },
            logger.clone(),
        )),
        None => Arc::new(DisabledAvatarStorage::new()),
    };

    let otp: Arc<dyn Otp> = Arc::new(HmacSha256Otp::new(env.email_verif_otp_secret.clone()));

    Infrastructure {
        pool,
        roles,
        permissions,
        role_permissions,
        users,
        base_auths,
        api_keys,
        email_verifications,
        password_resets,
        api_key_cache,
        email_verification_cache,
        password_reset_cache,
        avatar_storage,
        email_verification_mailer: drivers.email_verification_mailer.clone(),
        password_reset_mailer: drivers.password_reset_mailer.clone(),
        otp,
        api_key_validator: Arc::new(RegexApiKeyValidator::new(logger.clone())),
        auth_validator: Arc::new(RegexAuthValidator::new(logger.clone())),
        email_verification_validator: Arc::new(RegexEmailVerificationValidator::new(
            logger.clone(),
        )),
        role_validator: Arc::new(RegexRoleValidator::new(logger.clone())),
        user_validator: Arc::new(RegexUserValidator::new(logger)),
    }
}
