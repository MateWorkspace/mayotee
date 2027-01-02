use std::{error::Error, process::ExitCode, sync::Arc};

use crate::{
    composition::{application, driver, infrastructure, lifecycle, presentation, startup_context},
    config,
    domain::{
        contracts::utility::Logger,
        models::{AppContext, logger::Meta},
    },
};

/// Start the service and turn the outcome into an exit code.
pub async fn launch() -> ExitCode {
    let env = match config::env::load() {
        Ok(env) => env,
        Err(error) => {
            // No logger yet: the failure is that we could not build one.
            eprintln!("[ERROR] load configuration: {error}");
            return ExitCode::FAILURE;
        }
    };

    let logger = driver::logger(&env);

    let result = async {
        let drivers = lifecycle::start_drivers(&env, logger.clone()).await?;
        let infrastructure = infrastructure::build(&drivers, &env);
        let application = application::build(infrastructure, logger.clone(), &env);
        let presentation = presentation::build(&application, config::app::load(), &env);

        let serving = async {
            lifecycle::apply_migrations(drivers.postgres.pool()).await?;
            lifecycle::server::serve(
                env.http_addr,
                env.grpc_addr,
                env.shutdown_timeout,
                logger.clone(),
                presentation.http,
                presentation.grpc,
                lifecycle::shutdown_signal(),
            )
            .await
        };

        let result = serving.await;
        lifecycle::stop_drivers(&drivers, env.shutdown_timeout, result, &logger).await
    }
    .await;

    report(&logger, &startup_context(), result)
}

fn report(
    logger: &Arc<dyn Logger>,
    context: &AppContext,
    result: Result<(), lifecycle::LaunchError>,
) -> ExitCode {
    match result {
        Ok(()) => {
            logger.info(context, "composition/launch", "service stopped", None);
            ExitCode::SUCCESS
        }
        Err(error) => {
            logger.error(
                context,
                "composition/launch",
                "service failed",
                Some(&Meta::from([("reason".into(), chain(&error).into())])),
            );
            ExitCode::FAILURE
        }
    }
}

/// Render an error and every source beneath it as one readable line.
fn chain(error: &(dyn Error + 'static)) -> String {
    let mut parts: Vec<String> = Vec::new();
    let mut current: Option<&(dyn Error + 'static)> = Some(error);

    while let Some(error) = current {
        let message = error.to_string();
        let repeated = parts
            .last()
            .is_some_and(|previous| previous.contains(&message));
        if !repeated {
            parts.push(message);
        }
        current = error.source();
    }

    parts.join(": ")
}

#[cfg(test)]
mod tests {
    use std::{error::Error, fmt, io};

    use super::chain;

    #[derive(Debug)]
    struct Stage(&'static str);

    impl fmt::Display for Stage {
        fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
            formatter.write_str(self.0)
        }
    }

    impl Error for Stage {}

    #[derive(Debug)]
    struct Wrapped {
        message: &'static str,
        source: Box<dyn Error>,
    }

    impl fmt::Display for Wrapped {
        fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
            formatter.write_str(self.message)
        }
    }

    impl Error for Wrapped {
        fn source(&self) -> Option<&(dyn Error + 'static)> {
            Some(self.source.as_ref())
        }
    }

    #[test]
    fn a_chain_names_every_cause() {
        let error = Wrapped {
            message: "could not initialize infrastructure",
            source: Box::new(Wrapped {
                message: "could not connect to the configured PostgreSQL database",
                source: Box::new(io::Error::other("connection refused")),
            }),
        };

        assert_eq!(
            chain(&error),
            "could not initialize infrastructure: could not connect to the configured PostgreSQL \
             database: connection refused"
        );
    }

    #[test]
    fn a_source_already_spelled_out_is_collapsed() {
        let error = Wrapped {
            message: "error returned from database: database \"mayotee\" does not exist",
            source: Box::new(Stage("database \"mayotee\" does not exist")),
        };

        assert_eq!(
            chain(&error),
            "error returned from database: database \"mayotee\" does not exist"
        );
    }

    #[test]
    fn distinct_causes_are_all_kept() {
        let error = Wrapped {
            message: "outer",
            source: Box::new(Stage("inner")),
        };

        assert_eq!(chain(&error), "outer: inner");
    }
}
