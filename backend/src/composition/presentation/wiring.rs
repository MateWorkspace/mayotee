use std::sync::Arc;

use axum::Router;

use crate::{
    domain::models::{AppEnv, AppInfo},
    presentation::{
        Dependencies,
        grpc::{self, GrpcConfig, GrpcService},
        http::{self, HttpConfig},
    },
};

use crate::composition::application::Application;

/// The assembled transport surfaces.
pub struct Presentation {
    pub http: Router,
    pub grpc: GrpcService,
}

pub fn build(application: &Application, app_info: AppInfo, env: &AppEnv) -> Presentation {
    let dependencies = Dependencies {
        app_info,
        create_app_context: application.create_app_context.clone(),
        session: application.session.clone(),
        password_reset: application.password_reset.clone(),
        validate_api_key: application.validate_api_key.clone(),
        manage_role: application.manage_role.clone(),
        manage_role_permission: application.manage_role_permission.clone(),
        manage_permission: application.manage_permission.clone(),
        manage_user: application.manage_user.clone(),
        manage_api_key: application.manage_api_key.clone(),
        manage_account: application.manage_account.clone(),
        change_password: application.change_password.clone(),
        manage_avatar: application.manage_avatar.clone(),
        manage_own_api_key: application.manage_own_api_key.clone(),
        manage_email_verification: application.manage_email_verification.clone(),
    };
    Presentation {
        http: http::router(
            dependencies.clone(),
            HttpConfig {
                public_api_base_url: env.public_api_base_url.clone(),
                cors_origins: env.http_cors_origins.clone(),
            },
        ),
        grpc: grpc::build(Arc::new(dependencies), GrpcConfig::default()),
    }
}
