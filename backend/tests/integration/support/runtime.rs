use std::sync::Arc;

use axum::Router;
use backend::{
    composition::{
        application::{Application, build as build_application},
        driver::Drivers,
        infrastructure::build as build_infrastructure,
        lifecycle::apply_migrations,
        presentation::build as build_presentation,
    },
    config,
    domain::{
        contracts::utility::Logger,
        models::{
            AppContext, AppEnv,
            logger::{Level, Meta},
        },
    },
    presentation::grpc::GrpcService,
};
use redis::aio::ConnectionManager;
use sqlx::PgPool;
use tokio::sync::{Mutex, MutexGuard};

use super::{
    capture::{CaptureAvatar, CaptureEmails},
    config as test_config, database,
};

struct NoopLogger;

impl Logger for NoopLogger {
    fn log(
        &self,
        _context: &AppContext,
        _level: Level,
        _tag: &str,
        _message: &str,
        _meta: Option<&Meta>,
    ) {
    }
}

pub struct TestContext {
    env: AppEnv,
    pub pool: PgPool,
    pub logger: Arc<dyn Logger>,
    pub application: Application,
    pub router: Router,
    pub grpc: GrpcService,
    pub mail: Arc<CaptureEmails>,
    pub avatar: Arc<CaptureAvatar>,
    redis: ConnectionManager,
    // Keep the lock last so connections are dropped before the next test resets
    // the shared integration database.
    _lock: MutexGuard<'static, ()>,
}

static TEST_LOCK: Mutex<()> = Mutex::const_new(());

impl TestContext {
    pub fn env(&self) -> &AppEnv {
        &self.env
    }

    pub fn redis(&self) -> ConnectionManager {
        self.redis.clone()
    }
}

pub async fn begin() -> TestContext {
    let lock = TEST_LOCK.lock().await;
    let env = test_config::load();
    assert!(
        !env.postgres_database.is_empty() && env.postgres_database.ends_with("_test"),
        "integration database must end with _test"
    );
    let logger: Arc<dyn Logger> = Arc::new(NoopLogger);
    let drivers = Drivers::connect(&env, logger.clone())
        .await
        .unwrap_or_else(|error| panic!("could not connect integration drivers: {error}"));
    apply_migrations(drivers.postgres.pool())
        .await
        .unwrap_or_else(|error| panic!("could not migrate integration database: {error}"));

    let pool = drivers.postgres.pool().clone();
    let redis = database::connect_redis(&env).await;
    database::reset(&pool, &redis, &env).await;

    let mail = Arc::new(CaptureEmails::new());
    let avatar = Arc::new(CaptureAvatar::new());

    let mut infrastructure = build_infrastructure(&drivers, &env);
    infrastructure.email_verification_mailer = mail.clone();
    infrastructure.password_reset_mailer = mail.clone();
    infrastructure.avatar_storage = avatar.clone();

    let application = build_application(infrastructure, logger.clone(), &env);
    let presentation = build_presentation(&application, config::app::load(), &env);

    TestContext {
        env,
        pool,
        logger,
        application,
        router: presentation.http,
        grpc: presentation.grpc,
        mail,
        avatar,
        redis,
        _lock: lock,
    }
}
