use std::{sync::Arc, time::Duration};

use crate::{
    composition::{
        driver::{DriverError, Drivers},
        startup_context,
    },
    domain::{
        contracts::utility::Logger,
        models::{AppEnv, logger::Meta},
    },
};

use super::LaunchError;

/// Build all configured drivers for the service lifecycle.
pub async fn start(env: &AppEnv, logger: Arc<dyn Logger>) -> Result<Drivers, LaunchError> {
    Drivers::connect(env, logger)
        .await
        .map_err(LaunchError::Driver)
}

/// Close drivers after serving, preserving whichever failure happened first.
pub async fn stop(
    drivers: &Drivers,
    deadline: Duration,
    result: Result<(), LaunchError>,
    logger: &Arc<dyn Logger>,
) -> Result<(), LaunchError> {
    let closed = drivers
        .shutdown(deadline)
        .await
        .map_err(|error| match error {
            DriverError::Shutdown(_) => LaunchError::ShutdownTimeout,
            other => LaunchError::Driver(other),
        });

    if result.is_ok()
        && let Err(error) = &closed
    {
        logger.warn(
            &startup_context(),
            "composition/lifecycle/driver",
            "the PostgreSQL connection pool did not close cleanly",
            Some(&Meta::from([("reason".into(), error.to_string().into())])),
        );
    }

    result.and(closed)
}
